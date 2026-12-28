use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit_mut::VisitMut;
use syn::{
    Attribute, Error, Expr, ExprLit, FnArg, Ident, ImplItem, ImplItemFn, Item, ItemImpl, Lit,
    LitStr, Meta, Pat, ReceiverKind, Result, ReturnType, Signature, Token, Type, Visibility,
    parse_quote,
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

#[proc_macro]
pub fn typescript(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    syn::parse::<HelperArgs>(input)
        .and_then(expand_helper)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

#[derive(Default)]
struct HelperArgs {
    id: Option<Ident>,
    runtime: bool,
    code: Option<Expr>,
    symbols: Vec<Signature>,
}

impl syn::parse::Parse for HelperArgs {
    fn parse(input: syn::parse::ParseStream) -> Result<Self> {
        let mut args = HelperArgs::default();
        while !input.is_empty() {
            if input.peek(Token![fn]) {
                args.symbols.push(input.parse()?);
            } else {
                let key: Ident = input.parse()?;
                match key.to_string().as_str() {
                    "id" => {
                        input.parse::<Token![=]>()?;
                        args.id = Some(input.parse()?);
                    },
                    "code" => {
                        input.parse::<Token![=]>()?;
                        args.code = Some(input.parse()?);
                    },
                    "runtime" => args.runtime = true,
                    _ => {
                        return Err(Error::new(
                            key.span(),
                            "expected `id = ...`, `code = ...`, `runtime` or a `fn` signature",
                        ));
                    },
                }
            }
            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }
        Ok(args)
    }
}

fn expand_helper(args: HelperArgs) -> Result<TokenStream> {
    let p = private();
    let Some(code) = &args.code else {
        return Err(Error::new(
            proc_macro2::Span::call_site(),
            "missing `code = ...`",
        ));
    };
    let id = args.id.as_ref().map(Ident::to_string).unwrap_or_default();
    let flags = if args.runtime {
        quote!(#p::tag::flag::RUNTIME)
    } else {
        quote!(0)
    };

    let suffix = if id.is_empty() {
        short_hash(&quote!(#code).to_string())
    } else {
        id.clone()
    };

    let mut exports = Vec::new();
    let mut symbols = Vec::new();
    for sig in &args.symbols {
        let name = &sig.ident;
        let name_str = name.to_string();
        let mut inputs = Vec::new();
        for input in &sig.inputs {
            match input {
                FnArg::Typed(pat_type) => inputs.push(with_static_lifetimes(&pat_type.ty)),
                FnArg::Receiver(recv) => {
                    return Err(Error::new(recv.span(), "symbols cannot take `self`"));
                },
            }
        }
        let output: Type = match &sig.output {
            ReturnType::Default => parse_quote!(()),
            ReturnType::Type(_, ty) => with_static_lifetimes(ty),
        };
        let argc = inputs.len() as u8;
        let link_name = format_ident!(
            "__dodo_{}_{}_{}_{}",
            crate_name(),
            suffix,
            name_str,
            signature_hash(false, &inputs, &output)
        );
        let link_name_str = link_name.to_string();
        let args: Vec<Ident> = (0..inputs.len()).map(|i| format_ident!("arg{i}")).collect();
        exports.push(quote_spanned! {sig.span()=>
            const _: () = {
                const _: unsafe extern "C" fn(#(#inputs),*) -> #output = #name;
                #[doc(hidden)]
                #[unsafe(no_mangle)]
                #[allow(non_snake_case, unused_unsafe)]
                unsafe extern "C" fn #link_name(#(#args: #inputs),*) -> #output {
                    unsafe { #name(#(#args),*) }
                }
            };
        });
        symbols.push(quote! {
            .str(#name_str)
            .str(#link_name_str)
            .u8(#argc)
            #(.u8(<#inputs as #p::AbiType>::ABI))*
            .u8(<#output as #p::AbiType>::ABI)
        });
    }
    let count = symbols.len() as u8;

    let meta_symbol = format_ident!("DODO_META_{}_HELPER_{}", crate_name(), suffix);
    let header = header(quote!(HELPER));
    let export = export_static(
        &meta_symbol,
        quote! {
            #header
                .str(#id)
                .u8(#flags)
                .str(#code)
                .u8(#count)
                #(#symbols)*
        },
    );

    Ok(quote! {
        #(#exports)*
        #export
    })
}

fn expand(attr: TokenStream, input: TokenStream) -> Result<TokenStream> {
    let opts = Options::parse(attr)?;
    match syn::parse2::<Item>(input)? {
        Item::Fn(item) => {
            opts.allow(&["non_blocking"])?;
            expand_fn(&opts, item)
        },
        Item::Impl(item) => {
            opts.allow(&["foreign", "name", "ts"])?;
            expand_impl(&opts, item)
        },
        Item::Struct(item) => {
            opts.allow(&["ts"])?;
            expand_object(
                &opts,
                &item.attrs,
                &item.ident,
                &item.generics,
                quote!(#item),
            )
        },
        Item::Enum(item) => {
            opts.allow(&["ts"])?;
            expand_object(
                &opts,
                &item.attrs,
                &item.ident,
                &item.generics,
                quote!(#item),
            )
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
    foreign: bool,
    name: Option<LitStr>,
    ts: Option<Expr>,
    spans: Vec<(&'static str, proc_macro2::Span)>,
}

impl Options {
    fn parse(attr: TokenStream) -> Result<Self> {
        let mut opts = Options::default();
        let parser = Punctuated::<Meta, Token![,]>::parse_terminated;
        for meta in syn::parse::Parser::parse2(parser, attr)? {
            let key = meta
                .path()
                .get_ident()
                .map(Ident::to_string)
                .unwrap_or_default();
            let key: &'static str = match (key.as_str(), &meta) {
                ("non_blocking", Meta::Path(_)) => {
                    opts.non_blocking = true;
                    "non_blocking"
                },
                ("skip", Meta::Path(_)) => {
                    opts.skip = true;
                    "skip"
                },
                ("foreign", Meta::Path(_)) => {
                    opts.foreign = true;
                    "foreign"
                },
                ("name", Meta::NameValue(value)) => {
                    opts.name = Some(lit_str(&value.value)?);
                    "name"
                },
                ("ts", Meta::NameValue(value)) => {
                    opts.ts = Some(value.value.clone());
                    "ts"
                },
                _ => {
                    return Err(Error::new(
                        meta.span(),
                        "unknown option, expected one of `non_blocking`, `skip`, `foreign`, `name = \"...\"`, `ts = \"...\"`",
                    ));
                },
            };
            opts.spans.push((key, meta.span()));
        }
        Ok(opts)
    }

    fn allow(&self, allowed: &[&str]) -> Result<()> {
        match self.spans.iter().find(|(key, _)| !allowed.contains(key)) {
            Some((key, span)) => Err(Error::new(*span, format!("`{key}` is not supported here"))),
            None => Ok(()),
        }
    }
}

fn lit_str(expr: &Expr) -> Result<LitStr> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(lit), ..
        }) => Ok(lit.clone()),
        expr => Err(Error::new(expr.span(), "expected a string literal")),
    }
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
            Meta::NameValue(meta) if meta.path.is_ident("doc") => lit_str(&meta.value).ok(),
            _ => None,
        })
        .map(|lit| {
            let line = lit.value();
            line.strip_prefix(' ').map(str::to_string).unwrap_or(line)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn short_hash(value: &str) -> String {
    let hash = value.bytes().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ byte as u64).wrapping_mul(0x100000001b3)
    });
    format!("{hash:016x}")
}

fn push_tokens(tokens: TokenStream, out: &mut String) {
    for tree in tokens {
        match tree {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("( ", ") "),
                    Delimiter::Bracket => ("[ ", "] "),
                    Delimiter::Brace => ("{ ", "} "),
                    Delimiter::None => ("", ""),
                };
                out.push_str(open);
                push_tokens(group.stream(), out);
                out.push_str(close);
            },
            tree => {
                out.push_str(&tree.to_string());
                out.push(' ');
            },
        }
    }
}

const SIGNATURE_VERSION: u32 = 1;

fn signature_hash<'a>(
    non_blocking: bool,
    inputs: impl IntoIterator<Item = &'a Type>,
    output: &Type,
) -> String {
    let mut signature = format!("dodo-bindgen {SIGNATURE_VERSION}\n");
    if non_blocking {
        signature.push_str("non_blocking\n");
    }
    for input in inputs {
        signature.push_str("in ");
        push_tokens(quote!(#input), &mut signature);
        signature.push('\n');
    }
    signature.push_str("out ");
    push_tokens(quote!(#output), &mut signature);
    signature.push('\n');
    short_hash(&signature)
}

fn drop_link_name(drop_symbol: &Ident, self_ty: &Type) -> Ident {
    let hash = signature_hash(false, [self_ty], &parse_quote!(()));
    format_ident!("{drop_symbol}_{hash}")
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

struct ReplaceSelf<'a>(&'a Type);

impl VisitMut for ReplaceSelf<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let Type::Path(path) = ty
            && path.qself.is_none()
            && path.path.is_ident("Self")
        {
            *ty = self.0.clone();
            return;
        }
        syn::visit_mut::visit_type_mut(self, ty);
    }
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

    fn replace_self(&mut self, self_ty: &Type) {
        let mut visitor = ReplaceSelf(self_ty);
        if let Some((_, ty)) = &mut self.receiver {
            visitor.visit_type_mut(ty);
        }
        for Param { ty, .. } in self.params.iter_mut().flatten() {
            visitor.visit_type_mut(ty);
        }
        visitor.visit_type_mut(&mut self.output);
    }

    fn link_name(&self, symbol: &Ident, non_blocking: bool) -> Ident {
        let receiver = self.receiver.iter().map(|(_, ty)| ty);
        let params = self.params.iter().flatten().map(|param| &param.ty);
        let hash = signature_hash(non_blocking, receiver.chain(params), &self.output);
        format_ident!("{symbol}_{hash}")
    }

    fn receiver_tag(&self) -> TokenStream {
        let p = private();
        match self.receiver {
            None => quote!(#p::tag::receiver::STATIC),
            Some((ReceiverTy::Ref, _)) => quote!(#p::tag::receiver::REF),
            Some((ReceiverTy::RefMut, _)) => quote!(#p::tag::receiver::REF_MUT),
            Some((ReceiverTy::Owned, _)) => quote!(#p::tag::receiver::OWNED),
        }
    }

    fn shim(&self, symbol: &Ident, non_blocking: bool, callee: TokenStream) -> TokenStream {
        let p = private();
        let link_name = self.link_name(symbol, non_blocking);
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
            extern "C" fn #link_name(#(#params),*) -> #output_abi {
                unsafe { #lower(#callee(#(#args),*)) }
            }
        }
    }

    fn meta(&self, name: &str, symbol: &Ident, doc: &str, non_blocking: bool) -> TokenStream {
        let p = private();
        let link_name = self.link_name(symbol, non_blocking).to_string();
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
                .str(#link_name)
                .str(#doc)
                .u8(#flags)
                .u8(#argc)
                #(#inputs)*
                #output
        }
    }
}

fn header(kind: TokenStream) -> TokenStream {
    let p = private();
    quote! {
        #p::MetaBuf::new()
            .u8(#p::tag::SCHEMA_VERSION)
            .u8(#p::tag::kind::#kind)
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

fn class_meta(
    name: &str,
    drop_symbol: &Ident,
    drop_link_name: &Ident,
    doc: &str,
    self_ty: &Type,
) -> TokenStream {
    let p = private();
    let header = header(quote!(CLASS));
    let drop_symbol = drop_symbol.to_string();
    let drop_link_name = drop_link_name.to_string();
    quote! {
        #header
            .str(::core::module_path!())
            .str(#name)
            .str(#drop_symbol)
            .str(#drop_link_name)
            .str(#doc)
            .concat(<#self_ty as #p::Describe>::META)
    }
}

fn ts_export(class: &str, ts: Option<&Expr>) -> TokenStream {
    let Some(ts) = ts else {
        return TokenStream::new();
    };
    let header = header(quote!(TS));
    let meta_symbol = format_ident!(
        "DODO_META_{}_TS_{}_{}",
        crate_name(),
        class,
        short_hash(&quote!(#ts).to_string())
    );
    export_static(
        &meta_symbol,
        quote! {
            #header
                .str(#class)
                .str(#ts)
        },
    )
}

fn expand_fn(opts: &Options, item: syn::ItemFn) -> Result<TokenStream> {
    let crate_name = crate_name();
    let sig = ExportSig::parse(&item.sig, false)?;
    let ident = &item.sig.ident;
    let name = ident.unraw().to_string();
    let symbol = format_ident!("__dodo_{}_{}", crate_name, name);
    let meta_symbol = format_ident!("DODO_META_{}_FN_{}", crate_name, name);

    let shim = sig.shim(&symbol, opts.non_blocking, quote!(#ident));
    let header = header(quote!(FN));
    let meta = sig.meta(&name, &symbol, &doc_string(&item.attrs), opts.non_blocking);
    let export = export_static(&meta_symbol, quote!(#header.concat(#meta)));

    Ok(quote! {
        #item
        #shim
        #export
    })
}

fn method_options(attrs: &mut Vec<Attribute>) -> Result<Options> {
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
        match parsed.and_then(|parsed| parsed.allow(&["non_blocking", "skip"]).map(|_| parsed)) {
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

struct Method {
    ident: Ident,
    name: String,
    opts: Options,
    sig: ExportSig,
    doc: String,
}

fn exported_methods(item: &mut ItemImpl, foreign: bool) -> Result<Vec<Method>> {
    let mut methods = Vec::new();
    for impl_item in &mut item.items {
        let method = match impl_item {
            ImplItem::Fn(method) => method,
            other if foreign => {
                return Err(Error::new(
                    other.span(),
                    "foreign impl blocks may only contain methods",
                ));
            },
            _ => continue,
        };
        let opts = method_options(&mut method.attrs)?;
        if opts.skip {
            continue;
        }
        let ident = method.sig.ident.clone();
        let name = ident.unraw().to_string();
        if let "constructor" | "ptr" | "take" = name.as_str() {
            return Err(Error::new(
                ident.span(),
                format!("`{name}` is reserved by the generated TypeScript class"),
            ));
        }
        methods.push(Method {
            ident,
            name,
            opts,
            sig: ExportSig::parse(&method.sig, true)?,
            doc: doc_string(&method.attrs),
        });
    }
    Ok(methods)
}

fn non_blocking_assert(method: &Method, self_ty: &Type) -> Option<TokenStream> {
    if !method.opts.non_blocking {
        return None;
    }
    let p = private();
    let assert = match method.sig.receiver.as_ref()?.0 {
        ReceiverTy::Ref => quote!(assert_non_blocking_ref),
        ReceiverTy::RefMut | ReceiverTy::Owned => quote!(assert_non_blocking_mut),
    };
    let span = method.ident.span();
    let self_ty = respan(quote!(#self_ty), span);
    Some(quote_spanned!(span=> #p::#assert::<#self_ty>();))
}

fn respan(tokens: TokenStream, span: Span) -> TokenStream {
    tokens
        .into_iter()
        .map(|mut tree| {
            if let TokenTree::Group(group) = &tree {
                tree =
                    TokenTree::Group(Group::new(group.delimiter(), respan(group.stream(), span)));
            }
            tree.set_span(span);
            tree
        })
        .collect()
}

fn method_meta(class: &str, method: &Method, symbol: &Ident) -> TokenStream {
    let header = header(quote!(METHOD));
    let receiver = method.sig.receiver_tag();
    let meta = method
        .sig
        .meta(&method.name, symbol, &method.doc, method.opts.non_blocking);
    quote! {
        #header
            .str(#class)
            .u8(#receiver)
            .concat(#meta)
    }
}

fn expand_impl(opts: &Options, mut item: ItemImpl) -> Result<TokenStream> {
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
    if opts.foreign {
        return expand_foreign_impl(opts, item);
    }
    if let Some(name) = &opts.name {
        return Err(Error::new(
            name.span(),
            "`name` is only supported together with `foreign`",
        ));
    }

    let p = private();
    let self_ty = item.self_ty.clone();
    let class = match &*self_ty {
        Type::Path(path) if path.qself.is_none() => {
            let segment = path.path.segments.last().unwrap();
            if !segment.arguments.is_none() {
                return Err(Error::new(
                    segment.arguments.span(),
                    "types with generic arguments are not supported, use `#[dodo_bindgen(foreign, name = \"...\")]` for concrete instances",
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
    let mut asserts = Vec::new();

    for method in exported_methods(&mut item, false)? {
        asserts.extend(non_blocking_assert(&method, &self_ty));
        let ident = &method.ident;
        let symbol = format_ident!("__dodo_{}_{}_{}", crate_name, class, method.name);
        let meta_const = format_ident!("__dodo_meta_{}", method.name);
        let meta_symbol =
            format_ident!("DODO_META_{}_METHOD_{}_{}", crate_name, class, method.name);

        shims.push(
            method
                .sig
                .shim(&symbol, method.opts.non_blocking, quote!(Self::#ident)),
        );
        let meta = method_meta(&class, &method, &symbol);
        consts.push(quote! {
            #[doc(hidden)]
            #[allow(non_upper_case_globals)]
            const #meta_const: #p::MetaBuf = #meta;
        });
        exports.push(quote! {
            #[unsafe(no_mangle)]
            #[allow(non_upper_case_globals)]
            static #meta_symbol: [u8; <#self_ty>::#meta_const.len] =
                <#self_ty>::#meta_const.into_array();
        });
    }
    let ts = ts_export(&class, opts.ts.as_ref());

    Ok(quote! {
        #item
        impl #self_ty {
            #(#shims)*
            #(#consts)*
        }
        const _: () = {
            #p::assert_describe::<#self_ty>();
            #(#asserts)*
            #(#exports)*
        };
        #ts
    })
}

fn expand_foreign_impl(opts: &Options, mut item: ItemImpl) -> Result<TokenStream> {
    let p = private();
    let Some(class) = opts.name.as_ref().map(LitStr::value) else {
        return Err(Error::new(
            item.impl_token.span,
            "foreign impl blocks need a TypeScript class name: `#[dodo_bindgen(foreign, name = \"...\")]`",
        ));
    };
    let self_ty = (*item.self_ty).clone();
    let crate_name = crate_name();

    let methods = exported_methods(&mut item, true)?;

    let mut decls = Vec::new();
    let mut impls = Vec::new();
    for impl_item in &item.items {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let mut sig = method.sig.clone();
        sig.constness = None;
        decls.push(quote!(#sig;));
        let method = ImplItemFn {
            vis: Visibility::Inherited,
            sig,
            ..method.clone()
        };
        impls.push(quote!(#method));
    }

    let mut shims = Vec::new();
    let mut exports = Vec::new();
    let mut asserts = Vec::new();
    for mut method in methods {
        asserts.extend(non_blocking_assert(&method, &self_ty));
        method.sig.replace_self(&self_ty);
        let ident = &method.ident;
        let symbol = format_ident!("__dodo_{}_{}_{}", crate_name, class, method.name);
        let meta_symbol =
            format_ident!("DODO_META_{}_METHOD_{}_{}", crate_name, class, method.name);
        shims.push(method.sig.shim(
            &symbol,
            method.opts.non_blocking,
            quote!(<#self_ty as __DodoForeign>::#ident),
        ));
        exports.push(export_static(
            &meta_symbol,
            method_meta(&class, &method, &symbol),
        ));
    }

    let drop_symbol = format_ident!("__dodo_{}_{}_drop", crate_name, class);
    let drop_link_name = drop_link_name(&drop_symbol, &self_ty);
    let class_symbol = format_ident!("DODO_META_{}_CLASS_{}", crate_name, class);
    let class_export = export_static(
        &class_symbol,
        class_meta(
            &class,
            &drop_symbol,
            &drop_link_name,
            &doc_string(&item.attrs),
            &self_ty,
        ),
    );
    let ts = ts_export(&class, opts.ts.as_ref());

    Ok(quote! {
        const _: () = {
            #[allow(non_camel_case_types, dead_code)]
            trait __DodoForeign: Sized {
                #(#decls)*
            }

            impl __DodoForeign for #self_ty {
                #(#impls)*
            }

            #(#shims)*

            #[doc(hidden)]
            #[unsafe(no_mangle)]
            #[allow(non_snake_case)]
            extern "C" fn #drop_link_name(this: <#self_ty as #p::Lift>::Abi) {
                ::core::mem::drop(unsafe { <#self_ty as #p::Lift>::lift(this) });
            }

            #(#asserts)*
            #(#exports)*
            #class_export
            #ts
        };
    })
}

fn expand_object(
    opts: &Options,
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
    let self_ty: Type = parse_quote!(#ident);
    let drop_link_name = drop_link_name(&drop_symbol, &self_ty);
    let meta_symbol = format_ident!("DODO_META_{}_CLASS_{}", crate_name, name);
    let export = export_static(
        &meta_symbol,
        class_meta(
            &name,
            &drop_symbol,
            &drop_link_name,
            &doc_string(attrs),
            &self_ty,
        ),
    );
    let ts = ts_export(&name, opts.ts.as_ref());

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
        extern "C" fn #drop_link_name(this: *mut #ident) {
            ::core::mem::drop(unsafe { #p::lift_handle(this) });
        }

        #export
        #ts
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(sig: &str) -> String {
        let mut sig: Signature = syn::parse_str(sig).unwrap();
        let non_blocking = sig.asyncness.take().is_some();
        let link_name = ExportSig::parse(&sig, true)
            .unwrap()
            .link_name(&format_ident!("symbol"), non_blocking)
            .to_string();
        link_name.strip_prefix("symbol_").unwrap().to_string()
    }

    #[test]
    fn signature_hash_is_stable() {
        assert_eq!(
            hash("fn f(a: u32, b: &mut [u8]) -> Vec<u8>"),
            "50759e66edfd017d"
        );
        assert_eq!(hash("fn f()"), "7b991f200aef69b7");
    }

    #[test]
    fn signature_hash_ignores_what_js_does_not_see() {
        let base = hash("fn f(a: &str, b: u32) -> String");
        assert_eq!(base, hash("fn g(x: &str, y: u32) -> String"));
        assert_eq!(base, hash("fn f<'a>(a: &'a str, b: u32) -> String"));
        assert_eq!(base, hash("fn f(a: &str, unit: (), b: u32) -> String"));
        assert_eq!(hash("fn f()"), hash("fn f() -> ()"));
    }

    #[test]
    fn signature_hash_sees_changes() {
        let signatures = [
            "fn f(a: u32, b: u8) -> u32",
            "fn f(a: u8, b: u32) -> u32",
            "fn f(a: u32) -> u32",
            "fn f(a: u32, b: u8)",
            "fn f(a: u32, b: u8) -> u64",
            "fn f(a: u32, b: &u8) -> u32",
            "fn f(a: u32, b: &mut u8) -> u32",
            "fn f(a: u32, b: Vec<u8>) -> u32",
            "fn f(a: u32, b: Vec<u16>) -> u32",
            "fn f(a: u32, b: [u8; 4]) -> u32",
            "fn f(a: u32, b: [u8; 8]) -> u32",
            "async fn f(a: u32, b: u8) -> u32",
            "fn f(self, b: u8) -> u32",
            "fn f(&self, b: u8) -> u32",
            "fn f(&mut self, b: u8) -> u32",
        ];
        let hashes: std::collections::HashSet<String> =
            signatures.iter().map(|sig| hash(sig)).collect();
        assert_eq!(hashes.len(), signatures.len());
    }
}
