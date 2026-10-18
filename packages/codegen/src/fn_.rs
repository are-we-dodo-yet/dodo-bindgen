use crate::util::*;
use crate::{FfiFunction, FfiType, RustType, TsModule};
use dodo_bindgen_rust_ir::{ItemFn, Receiver};
use proc_macro2::TokenStream;
use syn::Ident;

use super::ty::TypeExt as _;

#[derive(Clone, Debug, Default)]
pub struct FunctionDefs {
    pub functions: Vec<TsMethod>,
}

#[derive(Clone, Debug)]
pub struct TsMethod {
    pub non_blocking: bool,
    pub ident: Ident,
    pub inputs: Vec<RustType>,
    pub output: RustType,
    pub assoc: Option<Receiver>,
    pub ffi_ident: Ident,
    pub self_ty: Option<Ident>,
}

/* -------------------------------------------------------------------------- */

// MARK: transform

pub trait ItemFnExt {
    fn unwrap(self, module: &mut TsModule, class: Option<(Ident, Receiver)>) -> TsMethod;
}

impl ItemFnExt for ItemFn {
    fn unwrap(self, module: &mut TsModule, class: Option<(Ident, Receiver)>) -> TsMethod {
        let mut ffi_inputs = Vec::new();
        let mut inputs = Vec::new();
        for arg in self.inputs {
            ffi_inputs.push(FfiType::from(arg.abi));
            inputs.push(arg.ty.unwrap(module));
        }

        let output = self.output.unwrap(module);
        let ffi_ident = format_ident!("{}", self.symbol);

        module.ffi_lib.interface.push_fn(FfiFunction {
            ident: ffi_ident.clone(),
            inputs: ffi_inputs,
            output: FfiType::from(self.output_abi),
            non_blocking: self.non_blocking,
        });

        let (self_ty, assoc) = class.unzip();
        TsMethod {
            non_blocking: self.non_blocking,
            ident: format_ident!("{}", self.name),
            inputs,
            output,
            assoc,
            ffi_ident,
            self_ty,
        }
    }
}

impl FunctionDefs {
    pub fn push(&mut self, method: TsMethod) {
        self.functions.push(method);
    }
}

/* -------------------------------------------------------------------------- */

// MARK: print

impl TsMethod {
    pub fn print(&self) -> TokenStream {
        let TsMethod {
            ident,
            inputs,
            output,
            assoc,
            ffi_ident,
            self_ty,
            ..
        } = self;

        let inputs: Vec<&RustType> = inputs.iter().filter(|ty| **ty != RustType::Void).collect();

        let mut fn_args = Vec::new();
        let mut call_args = Vec::new();

        if !inputs.is_empty() {
            let inputs_slice = if let Some(assoc) = assoc {
                if self_ty.is_some() {
                    match assoc {
                        Receiver::Static => inputs.as_slice(),
                        _ => &inputs[1..inputs.len()],
                    }
                } else {
                    panic!("this method has an association but is missing a self type");
                }
            } else {
                inputs.as_slice()
            };

            for (i, input) in inputs_slice.iter().enumerate() {
                let fn_arg = format_ident!("arg_{i}");
                fn_args.push(quote! { #fn_arg: #input });

                match input {
                    RustType::Void => (),
                    rest => call_args.push(match rest {
                        RustType::Numeric(_)
                        | RustType::Boolean
                        | RustType::FnPtr(_)
                        | RustType::Ptr(_)
                        | RustType::PtrMut(_)
                        | RustType::Ref(_)
                        | RustType::RefMut(_)
                        | RustType::Unsupported => quote! { #fn_arg },
                        RustType::Char => quote! { #fn_arg.get() },
                        RustType::JsString => quote! { __dodo_encode_str(#fn_arg) },
                        _ => quote! { #fn_arg.take() },
                    }),
                };
            }
        }

        let mut stmts = TokenStream::new();

        let (async_, await_) = if self.non_blocking {
            (quote! { async }, quote! { await })
        } else {
            (TokenStream::new(), TokenStream::new())
        };
        let mut static_ = TokenStream::new();
        let fn_output = match (output, self.non_blocking) {
            (RustType::Void, false) => TokenStream::new(),
            (rest, true) => quote! { : Promise<#rest> },
            (rest, false) => quote! { : #rest },
        };
        let call_expr = match output {
            RustType::Void => quote! { #await_ symbols.#ffi_ident },
            _ => quote! { const out = #await_ symbols.#ffi_ident },
        };

        let generate_return_stmt = || -> TokenStream {
            match &output {
                RustType::Void => TokenStream::new(),
                RustType::Numeric(_)
                | RustType::Boolean
                | RustType::FnPtr(_)
                | RustType::Ptr(_)
                | RustType::PtrMut(_)
                | RustType::Ref(_)
                | RustType::RefMut(_)
                | RustType::Unsupported => quote! {
                    return out! as #output;
                },
                RustType::JsString => quote! {
                    return __dodo_decode_str(out);
                },
                rest => quote! {
                    return new #rest(out!) as #output;
                },
            }
        };

        if let Some(assoc) = assoc {
            stmts.extend(match assoc {
                Receiver::Static => {
                    static_ = quote! { static };
                    quote! {
                        #call_expr(#(#call_args),*);
                    }
                },

                Receiver::Ref => {
                    quote! {
                        #call_expr(this.ptr, #(#call_args),*);
                    }
                },
                Receiver::RefMut => {
                    quote! {
                        const ptr = this.ptr;
                        this.ptr = null;
                        #call_expr(ptr, #(#call_args),*)!;
                        this.ptr = ptr;
                    }
                },
                Receiver::Owned => {
                    quote! {
                        const ptr = this.ptr;
                        this.ptr = null;
                        #call_expr(ptr, #(#call_args),*);
                    }
                },
            });
            stmts.extend(generate_return_stmt());
        } else {
            stmts.extend(quote! {
                #call_expr(#(#call_args),*);
            });
            stmts.extend(generate_return_stmt());
        }

        let head = if self_ty.is_some() {
            quote! { #static_ #async_ #ident }
        } else {
            quote! { export #async_ function #ident }
        };

        quote! {
            #head(#(#fn_args),*) #fn_output {
                #stmts
            }

        }
    }
}

impl ToTokens for FunctionDefs {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        for method in &self.functions {
            tokens.extend(method.print());
        }
    }
}

/* -------------------------------------------------------------------------- */

// MARK: print tests

#[cfg(test)]
mod print_tests {
    use super::*;
    use crate::{TsFormat, TsModule};
    use dodo_bindgen_rust_ir::{Abi, Arg, Type, TypeNumeric};

    fn arg(ty: Type, abi: Abi) -> Arg {
        Arg {
            name: "arg".to_string(),
            ty,
            abi,
        }
    }

    fn func(inputs: Vec<Arg>, output: Type, output_abi: Abi) -> ItemFn {
        ItemFn {
            name: "test_fn".to_string(),
            symbol: "__dodo_crate_test_fn".to_string(),
            doc: String::new(),
            non_blocking: false,
            inputs,
            output,
            output_abi,
        }
    }

    fn print(item: ItemFn) -> (String, String) {
        let mut module = TsModule::default();
        let method = item.unwrap(&mut module, None);
        module.functions.push(method);
        (
            TsFormat::format(module.ffi_lib.to_token_stream().to_string()),
            TsFormat::format(module.functions.to_token_stream().to_string()),
        )
    }

    #[test]
    fn test_empty() {
        let (ffi, functions) = print(func(vec![], Type::Void, Abi::Void));
        assert!(ffi.contains(r#"__dodo_crate_test_fn: { parameters: [], result: "void" }"#));
        assert!(functions.contains("export function test_fn() {"));
    }

    #[test]
    fn test_return() {
        let u8_ty = Type::Numeric(TypeNumeric::U8);
        let (ffi, functions) = print(func(vec![arg(u8_ty.clone(), Abi::U8)], u8_ty, Abi::U8));
        assert!(ffi.contains(r#"parameters: ["u8"], result: "u8""#));
        assert!(functions.contains("export function test_fn(arg_0: RustU8): RustU8 {"));
    }

    #[test]
    fn test_many_args() {
        let custom = Type::Object {
            module_path: "crate".to_string(),
            name: "CustomType".to_string(),
        };
        let (ffi, functions) = print(func(
            vec![
                arg(
                    Type::RefMut(Box::new(Type::Slice(Box::new(Type::Numeric(
                        TypeNumeric::U8,
                    ))))),
                    Abi::Pointer,
                ),
                arg(Type::Ref(Box::new(Type::Str)), Abi::Pointer),
                arg(Type::Box(Box::new(custom)), Abi::Pointer),
                arg(Type::Vec(Box::new(Type::Bool)), Abi::Pointer),
            ],
            Type::Void,
            Abi::Void,
        ));
        assert!(ffi.contains(r#"parameters: ["pointer", "pointer", "pointer", "pointer"]"#));
        assert!(functions.contains("arg_2: RustBox<CustomType>"));
        assert!(functions.contains("arg_3.take()"));
    }

    #[test]
    fn test_js_string() {
        let (ffi, functions) = print(func(
            vec![arg(Type::JsString, Abi::Buffer)],
            Type::JsString,
            Abi::Pointer,
        ));
        assert!(ffi.contains(r#"parameters: ["buffer"], result: "pointer""#));
        assert!(functions.contains("export function test_fn(arg_0: string): string {"));
        assert!(functions.contains("symbols.__dodo_crate_test_fn(__dodo_encode_str(arg_0))"));
        assert!(functions.contains("return __dodo_decode_str(out);"));
    }
}
