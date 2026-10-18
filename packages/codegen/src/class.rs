use std::collections::BTreeMap;

use crate::TsMethod;
use crate::util::*;
use proc_macro2::TokenStream;
use syn::Ident;

#[derive(Clone, Debug, Default)]
pub struct TsClass {
    pub methods: Vec<TsMethod>,
}

#[derive(Clone, Debug, Default)]
pub struct ClassDefs {
    pub store: BTreeMap<Ident, TsClass>,
}

impl ToTokens for ClassDefs {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        for (ident, TsClass { methods }) in &self.store {
            let mut _methods = Vec::new();
            for method in methods {
                let method = method.print();
                _methods.push(method);
            }

            tokens.extend(quote! {
                export class #ident extends RustPrototype<#ident> {
                    #(#_methods)*
                }
            });
        }
    }
}

/* -------------------------------------------------------------------------- */

// MARK: tests

#[cfg(test)]
mod tests {
    use crate::{CodegenOpts, TsFormat, TsModule};
    use dodo_bindgen_rust_ir::{Abi, Arg, Item, ItemClass, ItemFn, ItemMethod, Receiver, Type};
    use quote::ToTokens;

    #[test]
    fn test_print() {
        let custom = Type::Object {
            module_path: "crate".to_string(),
            name: "CustomType".to_string(),
        };
        let items = vec![
            Item::Class(ItemClass {
                module_path: "crate".to_string(),
                name: "CustomType".to_string(),
                drop_symbol: "__dodo_crate_CustomType_drop".to_string(),
                doc: String::new(),
            }),
            Item::Method(ItemMethod {
                class: "CustomType".to_string(),
                receiver: Receiver::Ref,
                func: ItemFn {
                    name: "test_fn".to_string(),
                    symbol: "__dodo_crate_CustomType_test_fn".to_string(),
                    doc: String::new(),
                    non_blocking: false,
                    inputs: vec![Arg {
                        name: "self".to_string(),
                        ty: Type::Ref(Box::new(custom)),
                        abi: Abi::Pointer,
                    }],
                    output: Type::Void,
                    output_abi: Abi::Void,
                },
            }),
        ];
        let opts = CodegenOpts {
            file_name: "mod.ts".to_string(),
            dylib_path: "lib.so".to_string(),
            lazy: false,
            extended: false,
            embedded: None,
        };
        let module = TsModule::new(items, &opts);

        let ffi_lib = TsFormat::format(module.ffi_lib.to_token_stream().to_string());
        assert!(ffi_lib.contains(
            r#"__dodo_crate_CustomType_drop: { parameters: ["pointer"], result: "void" }"#
        ));
        assert!(ffi_lib.contains(
            r#"__dodo_crate_CustomType_test_fn: { parameters: ["pointer"], result: "void" }"#
        ));

        let class_defs = TsFormat::format(module.class_defs.to_token_stream().to_string());
        assert!(class_defs.contains("export class CustomType extends RustPrototype<CustomType> {"));
        assert!(class_defs.contains("symbols.__dodo_crate_CustomType_test_fn(this.ptr);"));
    }
}
