use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit_mut::VisitMut;
use syn::{
    Attribute, Error, Expr, ExprLit, FnArg, Ident, ImplItem, Item, ItemImpl, Lit, Meta, Pat,
    ReceiverKind, Result, ReturnType, Signature, Token, Type, parse_quote,
};

#[proc_macro_attribute]
pub fn dodo_bindgen(
    attr: proc_macro::TokenStream,
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    expand(attr.into(), input.into())
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand(attr: TokenStream, input: TokenStream) -> Result<TokenStream> {
    let opts = Options::parse(attr)?;
    let type_level = opts.non_blocking || opts.skip;
    match syn::parse2::<Item>(input)? {
        Item::Fn(item) => {
            forbid(&item.sig.ident, "functions", opts.skip)?;
            expand_fn(&opts, item)
        },
        Item::Impl(item) => {
            forbid(&item.impl_token, "impl blocks", type_level)?;
            expand_impl(item)
        },
        Item::Struct(item) => {
            forbid(&item.ident, "types", type_level)?;
            expand_object(&item.attrs, &item.ident, &item.generics, quote!(#item))
        },
        Item::Enum(item) => {
            forbid(&item.ident, "types", type_level)?;
            expand_object(&item.attrs, &item.ident, &item.generics, quote!(#item))
        },
        item => Err(Error::new(
            item.span(),
            "`#[dodo_bindgen]` expects a function, struct, enum or impl block",
        )),
    }
}

#[derive(Default)]
struct Options {
    non_blocking: bool,
    skip: bool,
}

impl Options {
    fn parse(attr: TokenStream) -> Result<Self> {
        let mut opts = Options::default();
        let parser = Punctuated::<Ident, Token![,]>::parse_terminated;
        for ident in syn::parse::Parser::parse2(parser, attr)? {
            match ident.to_string().as_str() {
                "non_blocking" => opts.non_blocking = true,
                "skip" => opts.skip = true,
                _ => {
                    return Err(Error::new(
                        ident.span(),
                        "unknown option, expected `non_blocking` or `skip`",
                    ));
                },
            }
        }
        Ok(opts)
    }
}

fn forbid(span: &impl Spanned, what: &str, forbidden: bool) -> Result<()> {
    if forbidden {
        return Err(Error::new(
            span.span(),
            format!("this `#[dodo_bindgen]` option is not supported on {what}"),
        ));
    }
    Ok(())
}

fn private() -> TokenStream {
    quote!(::dodo_bindgen::__private)
}

fn crate_name() -> String {
    std::env::var("CARGO_CRATE_NAME").unwrap_or_else(|_| "crate".to_string())
}

fn doc_string(attrs: &[Attribute]) -> String {
    attrs
        .iter()
        .filter_map(|attr| match &attr.meta {
            Meta::NameValue(meta) if meta.path.is_ident("doc") => match &meta.value {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(lit), ..
                }) => Some(lit.value()),
                _ => None,
            },
            _ => None,
        })
        .map(|line| line.strip_prefix(' ').map(str::to_string).unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}

struct StaticLifetimes;

impl VisitMut for StaticLifetimes {
    fn visit_lifetime_mut(&mut self, lifetime: &mut syn::Lifetime) {
        lifetime.ident = Ident::new("static", lifetime.ident.span());
    }

    fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
        if reference.lifetime.is_none() {
            reference.lifetime = Some(syn::Lifetime::new("'static", reference.and_token.span));
        }
        syn::visit_mut::visit_type_reference_mut(self, reference);
    }
}

fn with_static_lifetimes(ty: &Type) -> Type {
    let mut ty = ty.clone();
    StaticLifetimes.visit_type_mut(&mut ty);
    ty
}

fn is_unit(ty: &Type) -> bool {
    matches!(ty, Type::Tuple(tuple) if tuple.elems.is_empty())
}

#[derive(Clone, Copy)]
enum ReceiverTy {
    Ref,
    RefMut,
    Owned,
}

struct Param {
    name: String,
    ident: Ident,
    ty: Type,
}

struct ExportSig {
    receiver: Option<(ReceiverTy, Type)>,
    params: Vec<Option<Param>>,
    output: Type,
}

impl ExportSig {
    fn parse(sig: &Signature, in_impl: bool) -> Result<Self> {
        if let Some(asyncness) = sig.asyncness {
            return Err(Error::new(
                asyncness.span,
                "async functions are not supported",
            ));
        }
        if let Some(variadic) = &sig.variadic {
            return Err(Error::new(
                variadic.span(),
                "variadic functions are not supported",
            ));
        }
        if let Some(param) = sig.generics.type_params().next() {
            return Err(Error::new(
                param.span(),
                "generic functions are not supported",
            ));
        }
        if let Some(param) = sig.generics.const_params().next() {
            return Err(Error::new(
                param.span(),
                "generic functions are not supported",
            ));
        }

        let mut receiver = None;
        let mut params = Vec::new();
        for (i, input) in sig.inputs.iter().enumerate() {
            match input {
                FnArg::Receiver(recv) => {
                    if !in_impl {
                        return Err(Error::new(
                            recv.span(),
                            "`self` is only allowed in impl blocks",
                        ));
                    }
                    let ty: Type = match &recv.kind {
                        ReceiverKind::Value => parse_quote!(Self),
                        ReceiverKind::Reference(_, _, None) => parse_quote!(&Self),
                        ReceiverKind::Reference(_, _, Some(_)) => {
                            parse_quote!(&mut Self)
                        },
                        ReceiverKind::Typed(_, ty) => (**ty).clone(),
                        _ => return Err(Error::new(recv.span(), "unsupported receiver")),
                    };
                    let kind = match &ty {
                        Type::Reference(reference) if reference.mutability.is_some() => {
                            ReceiverTy::RefMut
                        },
                        Type::Reference(_) => ReceiverTy::Ref,
                        _ => ReceiverTy::Owned,
                    };
                    receiver = Some((kind, with_static_lifetimes(&ty)));
                },
                FnArg::Typed(pat_type) => {
                    if is_unit(&pat_type.ty) {
                        params.push(None);
                        continue;
                    }
                    if let Type::ImplTrait(ty) = &*pat_type.ty {
                        return Err(Error::new(
                            ty.span(),
                            "`impl Trait` parameters are not supported",
                        ));
                    }
                    let name = match &*pat_type.pat {
                        Pat::Ident(pat) => pat.ident.unraw().to_string(),
                        _ => format!("arg{i}"),
                    };
                    params.push(Some(Param {
                        name,
                        ident: format_ident!("arg{}", i, span = pat_type.ty.span()),
                        ty: with_static_lifetimes(&pat_type.ty),
                    }));
                },
            }
        }

        let output = match &sig.output {
            ReturnType::Default => parse_quote!(()),
            ReturnType::Type(_, ty) => {
                if let Type::ImplTrait(ty) = &**ty {
                    return Err(Error::new(
                        ty.span(),
                        "`impl Trait` return types are not supported",
                    ));
                }
                with_static_lifetimes(ty)
            },
        };

        Ok(Self {
            receiver,
            params,
            output,
        })
    }

    fn shim(&self, symbol: &Ident, callee: TokenStream) -> TokenStream {
        let p = private();
        let mut params = Vec::new();
        let mut args = Vec::new();
        if let Some((_, ty)) = &self.receiver {
            params.push(quote_spanned!(ty.span()=> this: <#ty as #p::Lift>::Abi));
            args.push(quote_spanned!(ty.span()=> <#ty as #p::Lift>::lift(this)));
        }
        for param in &self.params {
            match param {
                Some(Param { ident, ty, .. }) => {
                    params.push(quote_spanned!(ty.span()=> #ident: <#ty as #p::Lift>::Abi));
                    args.push(quote_spanned!(ty.span()=> <#ty as #p::Lift>::lift(#ident)));
                },
                None => args.push(quote!(())),
            }
        }
        let output = &self.output;
        let output_abi = quote_spanned!(output.span()=> <#output as #p::Lower>::Abi);
        let lower = quote_spanned!(output.span()=> <#output as #p::Lower>::lower);
        quote! {
            #[doc(hidden)]
            #[unsafe(no_mangle)]
            #[allow(non_snake_case, unused_unsafe, clippy::not_unsafe_ptr_arg_deref)]
            extern "C" fn #symbol(#(#params),*) -> #output_abi {
                unsafe { #lower(#callee(#(#args),*)) }
            }
        }
    }

    fn meta(&self, name: &str, symbol: &Ident, doc: &str, non_blocking: bool) -> TokenStream {
        let p = private();
        let symbol = symbol.to_string();
        let flags = if non_blocking {
            quote!(#p::tag::flag::NON_BLOCKING)
        } else {
            quote!(0)
        };

        let mut inputs = Vec::new();
        if let Some((_, ty)) = &self.receiver {
            inputs.push(("self".to_string(), ty));
        }
        for Param { name, ty, .. } in self.params.iter().flatten() {
            inputs.push((name.clone(), ty));
        }
        let argc = inputs.len() as u8;
        let inputs = inputs.iter().map(|(name, ty)| {
            quote_spanned! {ty.span()=>
                .str(#name)
                .concat(<#ty as #p::Describe>::META)
                .u8(<<#ty as #p::Lift>::Abi as #p::AbiType>::ABI)
            }
        });
        let output = &self.output;
        let output = quote_spanned! {output.span()=>
            .concat(<#output as #p::Describe>::META)
            .u8(<<#output as #p::Lower>::Abi as #p::AbiType>::ABI)
        };

        quote! {
            #p::MetaBuf::new()
                .str(#name)
                .str(#symbol)
                .str(#doc)
                .u8(#flags)
                .u8(#argc)
                #(#inputs)*
                #output
        }
    }
}

fn export_static(meta_symbol: &Ident, meta: TokenStream) -> TokenStream {
    let p = private();
    quote! {
        const _: () = {
            const META: #p::MetaBuf = #meta;
            #[unsafe(no_mangle)]
            #[allow(non_upper_case_globals)]
            static #meta_symbol: [u8; META.len] = META.into_array();
        };
    }
}

fn expand_fn(opts: &Options, item: syn::ItemFn) -> Result<TokenStream> {
    let p = private();
    let crate_name = crate_name();
    let sig = ExportSig::parse(&item.sig, false)?;
    let ident = &item.sig.ident;
    let name = ident.unraw().to_string();
    let symbol = format_ident!("__dodo_{}_{}", crate_name, name);
    let meta_symbol = format_ident!("DODO_META_{}_FN_{}", crate_name, name);

    let shim = sig.shim(&symbol, quote!(#ident));
    let meta = sig.meta(&name, &symbol, &doc_string(&item.attrs), opts.non_blocking);
    let export = export_static(
        &meta_symbol,
        quote! {
            #p::MetaBuf::new()
                .u8(#p::tag::SCHEMA_VERSION)
                .u8(#p::tag::kind::FN)
                .concat(#meta)
        },
    );

    Ok(quote! {
        #item
        #shim
        #export
    })
}

fn bindgen_options(attrs: &mut Vec<Attribute>) -> Result<Options> {
    let mut opts = Options::default();
    let mut error = None;
    attrs.retain(|attr| {
        if !attr.path().is_ident("dodo_bindgen") {
            return true;
        }
        let parsed = match &attr.meta {
            Meta::Path(_) => Ok(Options::default()),
            Meta::List(list) => Options::parse(list.tokens.clone()),
            Meta::NameValue(meta) => {
                Err(Error::new(meta.span(), "expected `#[dodo_bindgen(...)]`"))
            },
        };
        match parsed {
            Ok(parsed) => {
                opts.non_blocking |= parsed.non_blocking;
                opts.skip |= parsed.skip;
            },
            Err(err) => error = Some(err),
        }
        false
    });
    match error {
        Some(err) => Err(err),
        None => Ok(opts),
    }
}

fn expand_impl(mut item: ItemImpl) -> Result<TokenStream> {
    let p = private();
    if let Some((path, _)) = &item.trait_ {
        return Err(Error::new(
            path.span(),
            "trait implementations are not supported, use an inherent impl block",
        ));
    }
    if let Some(param) = item.generics.params.first() {
        return Err(Error::new(
            param.span(),
            "generic impl blocks are not supported",
        ));
    }
    let self_ty = &*item.self_ty;
    let class = match self_ty {
        Type::Path(path) if path.qself.is_none() => {
            let segment = path.path.segments.last().unwrap();
            if !segment.arguments.is_none() {
                return Err(Error::new(
                    segment.arguments.span(),
                    "types with generic arguments are not supported",
                ));
            }
            segment.ident.unraw().to_string()
        },
        ty => return Err(Error::new(ty.span(), "expected a type path")),
    };

    let crate_name = crate_name();
    let mut shims = Vec::new();
    let mut consts = Vec::new();
    let mut exports = Vec::new();

    for impl_item in &mut item.items {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let opts = bindgen_options(&mut method.attrs)?;
        if opts.skip {
            continue;
        }

        let ident = &method.sig.ident;
        let name = ident.unraw().to_string();
        if let "constructor" | "ptr" | "take" = name.as_str() {
            return Err(Error::new(
                ident.span(),
                format!("`{name}` is reserved by the generated TypeScript class"),
            ));
        }

        let sig = ExportSig::parse(&method.sig, true)?;
        let symbol = format_ident!("__dodo_{}_{}_{}", crate_name, class, name);
        let meta_const = format_ident!("__dodo_meta_{}", name);
        let meta_symbol = format_ident!("DODO_META_{}_METHOD_{}_{}", crate_name, class, name);

        shims.push(sig.shim(&symbol, quote!(Self::#ident)));

        let receiver = match sig.receiver {
            None => quote!(#p::tag::receiver::STATIC),
            Some((ReceiverTy::Ref, _)) => quote!(#p::tag::receiver::REF),
            Some((ReceiverTy::RefMut, _)) => quote!(#p::tag::receiver::REF_MUT),
            Some((ReceiverTy::Owned, _)) => quote!(#p::tag::receiver::OWNED),
        };
        let meta = sig.meta(
            &name,
            &symbol,
            &doc_string(&method.attrs),
            opts.non_blocking,
        );
        consts.push(quote! {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            const #meta_const: #p::MetaBuf = #p::MetaBuf::new()
                .u8(#p::tag::SCHEMA_VERSION)
                .u8(#p::tag::kind::METHOD)
                .str(#class)
                .u8(#receiver)
                .concat(#meta);
        });
        exports.push(quote! {
            #[unsafe(no_mangle)]
            #[allow(non_upper_case_globals)]
            static #meta_symbol: [u8; <#self_ty>::#meta_const.len] =
                <#self_ty>::#meta_const.into_array();
        });
    }

    Ok(quote! {
        #item
        impl #self_ty {
            #(#shims)*
            #(#consts)*
        }
        const _: () = {
            #p::assert_describe::<#self_ty>();
            #(#exports)*
        };
    })
}

fn expand_object(
    attrs: &[Attribute],
    ident: &Ident,
    generics: &syn::Generics,
    item: TokenStream,
) -> Result<TokenStream> {
    let p = private();
    if let Some(param) = generics.params.first() {
        return Err(Error::new(param.span(), "generic types are not supported"));
    }
    let crate_name = crate_name();
    let name = ident.unraw().to_string();
    let drop_symbol = format_ident!("__dodo_{}_{}_drop", crate_name, name);
    let drop_symbol_str = drop_symbol.to_string();
    let meta_symbol = format_ident!("DODO_META_{}_CLASS_{}", crate_name, name);
    let doc = doc_string(attrs);
    let export = export_static(
        &meta_symbol,
        quote! {
            #p::MetaBuf::new()
                .u8(#p::tag::SCHEMA_VERSION)
                .u8(#p::tag::kind::CLASS)
                .str(::core::module_path!())
                .str(#name)
                .str(#drop_symbol_str)
                .str(#doc)
        },
    );

    Ok(quote! {
        #item

        impl #p::Describe for #ident {
            const META: #p::MetaBuf = #p::MetaBuf::new()
                .u8(#p::tag::ty::OBJECT)
                .str(::core::module_path!())
                .str(#name);
        }

        impl #p::Lift for #ident {
            type Abi = *mut #ident;
            unsafe fn lift(abi: *mut #ident) -> #ident {
                unsafe { #p::lift_handle(abi) }
            }
        }

        impl #p::Lower for #ident {
            type Abi = *mut #ident;
            fn lower(self) -> *mut #ident {
                #p::lower_handle(self)
            }
        }

        #[doc(hidden)]
        #[unsafe(no_mangle)]
        #[allow(non_snake_case)]
        extern "C" fn #drop_symbol(this: *mut #ident) {
            ::core::mem::drop(unsafe { #p::lift_handle(this) });
        }

        #export
    })
}
