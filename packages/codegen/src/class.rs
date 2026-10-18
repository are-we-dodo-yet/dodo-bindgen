use std::collections::BTreeMap;

use crate::TsMethod;
use crate::util::*;
use syn::Ident;

#[derive(Clone, Debug, Default)]
pub struct TsClass {
    pub methods: Vec<TsMethod>,
    pub drop_symbol: Option<Ident>,
    pub snippets: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ClassDefs {
    pub store: BTreeMap<Ident, TsClass>,
}

impl ClassDefs {
    pub fn print(&self) -> String {
        let mut snippets = Vec::new();
        let mut tokens = proc_macro2::TokenStream::new();

        for (ident, class) in &self.store {
            let dispose = class.drop_symbol.as_ref().map(|drop_symbol| {
                quote! {
                    [Symbol.dispose]() {
                        if (this.ptr) {
                            symbols.#drop_symbol(this.take());
                        }
                    }
                }
            });
            let methods = class.methods.iter().map(TsMethod::print);
            let placeholders = class
                .snippets
                .iter()
                .map(|snippet| {
                    let placeholder = format_ident!("__dodo_ts_snippet_{}__", snippets.len());
                    snippets.push((placeholder.to_string(), snippet.as_str()));
                    placeholder
                })
                .collect::<Vec<_>>();

            tokens.extend(quote! {
                export class #ident extends RustPrototype<#ident> {
                    #dispose
                    #(#methods)*
                    #(#placeholders)*
                }
            });
        }

        let mut out = tokens.to_string();
        for (placeholder, snippet) in snippets {
            out = out.replacen(&placeholder, &format!("\n{snippet}\n"), 1);
        }
        out
    }
}

/* -------------------------------------------------------------------------- */

// MARK: tests

#[cfg(test)]
mod tests {
    use crate::{CodegenOpts, TsFormat, TsModule};
    use dodo_bindgen_rust_ir::{
        Abi, Arg, Item, ItemClass, ItemFn, ItemMethod, ItemTs, Receiver, Type,
    };
    use quote::ToTokens;

    fn opts() -> CodegenOpts {
        CodegenOpts {
            file_name: "mod.ts".to_string(),
            dylib_path: "lib.so".to_string(),
            lazy: false,
        }
    }

    fn class(name: &str, ty: Type) -> Item {
        Item::Class(ItemClass {
            module_path: "crate".to_string(),
            name: name.to_string(),
            drop_symbol: format!("__dodo_crate_{name}_drop"),
            doc: String::new(),
            ty,
        })
    }

    fn method(class: &str, name: &str, receiver: Receiver, inputs: Vec<Arg>, output: Type) -> Item {
        Item::Method(ItemMethod {
            class: class.to_string(),
            receiver,
            func: ItemFn {
                name: name.to_string(),
                symbol: format!("__dodo_crate_{class}_{name}"),
                doc: String::new(),
                non_blocking: false,
                inputs,
                output,
                output_abi: Abi::Pointer,
            },
        })
    }

    fn arg(ty: Type, abi: Abi) -> Arg {
        Arg {
            name: "arg".to_string(),
            ty,
            abi,
        }
    }

    fn object(name: &str) -> Type {
        Type::Object {
            module_path: "crate".to_string(),
            name: name.to_string(),
        }
    }

    #[test]
    fn test_print() {
        let items = vec![
            class("CustomType", object("CustomType")),
            method(
                "CustomType",
                "test_fn",
                Receiver::Ref,
                vec![arg(Type::Ref(Box::new(object("CustomType"))), Abi::Pointer)],
                Type::Void,
            ),
            Item::Ts(ItemTs {
                class: "CustomType".to_string(),
                code: "get answer(): number { return 42; }".to_string(),
            }),
        ];
        let module = TsModule::new(items, &opts());

        let ffi_lib = TsFormat::format(module.ffi_lib.to_token_stream().to_string());
        assert!(ffi_lib.contains(
            r#"__dodo_crate_CustomType_drop: { parameters: ["pointer"], result: "void" }"#
        ));
        assert!(ffi_lib.contains(r#"__dodo_crate_CustomType_test_fn: { parameters: ["pointer"]"#));

        let class_defs = TsFormat::format(module.class_defs.print());
        assert!(class_defs.contains("export class CustomType extends RustPrototype<CustomType> {"));
        assert!(class_defs.contains("symbols.__dodo_crate_CustomType_test_fn(this.ptr);"));
        assert!(class_defs.contains("symbols.__dodo_crate_CustomType_drop(this.take());"));
        assert!(class_defs.contains("get answer(): number {\n        return 42;\n    }"));
    }

    #[test]
    fn foreign_classes_map_types_and_prune() {
        let items = vec![
            class("RustString", Type::String),
            method("RustString", "new", Receiver::Static, vec![], Type::String),
            class("RustBytes", Type::Vec(Box::new(Type::Numeric(dodo_bindgen_rust_ir::TypeNumeric::U8)))),
            method("RustBytes", "new", Receiver::Static, vec![], Type::Void),
            Item::Fn(ItemFn {
                name: "echo".to_string(),
                symbol: "__dodo_crate_echo".to_string(),
                doc: String::new(),
                non_blocking: false,
                inputs: vec![arg(Type::Box(Box::new(Type::String)), Abi::Pointer)],
                output: Type::Void,
                output_abi: Abi::Void,
            }),
        ];
        let module = TsModule::new(items, &opts());
        let class_defs = TsFormat::format(module.class_defs.print());
        assert!(class_defs.contains("export class RustString extends RustPrototype<RustString> {"));
        assert!(class_defs.contains("static new(): RustString {"));
        assert!(!class_defs.contains("RustBytes"));

        let ffi_lib = module.ffi_lib.to_token_stream().to_string();
        assert!(!ffi_lib.contains("RustBytes"));

        let functions = TsFormat::format(module.functions.to_token_stream().to_string());
        assert!(functions.contains("arg_0: RustBox<RustString>"));
    }
}
