use std::collections::BTreeMap;

use crate::TsMethod;
use crate::util::Printer;

#[derive(Clone, Debug, Default)]
pub struct TsClass {
    pub methods: Vec<TsMethod>,
    pub drop_symbol: Option<String>,
    pub snippets: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ClassDefs {
    pub store: BTreeMap<String, TsClass>,
}

impl ClassDefs {
    pub fn print(&self) -> String {
        let mut printer = Printer::default();

        for (ident, class) in &self.store {
            printer.separate();
            printer.line(format!(
                "export class {ident} extends RustPrototype<{ident}> {{"
            ));
            printer.indented(|printer| {
                if let Some(drop_symbol) = &class.drop_symbol {
                    printer.line("[Symbol.dispose]() {");
                    printer.indented(|printer| {
                        printer.line(format!("__dodo_dispose(this, symbols.{drop_symbol});"));
                    });
                    printer.line("}");
                }
                for method in &class.methods {
                    printer.separate();
                    method.print(printer);
                }
                for snippet in &class.snippets {
                    printer.separate();
                    printer.line(snippet.trim());
                }
            });
            printer.line("}");
        }

        printer.finish()
    }
}

/* -------------------------------------------------------------------------- */

// MARK: tests

#[cfg(test)]
mod tests {
    use crate::{CodegenOpts, TsModule};
    use dodo_bindgen_rust_ir::{
        Abi, Arg, HelperSymbol, Item, ItemClass, ItemFn, ItemHelper, ItemMethod, ItemTs, Receiver,
        Type, TypeNumeric,
    };

    fn generate(items: Vec<Item>) -> String {
        TsModule::new(items, &opts()).generate_single(&opts())
    }

    fn opts() -> CodegenOpts {
        CodegenOpts {
            file_name: "mod.ts".to_string(),
            lib_name: "lib".to_string(),
            lazy: false,
        }
    }

    fn class(name: &str, ty: Type) -> Item {
        Item::Class(ItemClass {
            module_path: "crate".to_string(),
            name: name.to_string(),
            drop_symbol: format!("__dodo_crate_{name}_drop"),
            drop_link_name: format!("__dodo_crate_{name}_drop_0123456789abcdef"),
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
                link_name: format!("__dodo_crate_{class}_{name}_0123456789abcdef"),
                doc: String::new(),
                non_blocking: false,
                inputs,
                output_abi: if output == Type::Void {
                    Abi::Void
                } else {
                    Abi::Pointer
                },
                output,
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
        insta::assert_snapshot!(generate(items));
    }

    fn echo(ty: Type) -> Item {
        Item::Fn(ItemFn {
            name: "echo".to_string(),
            symbol: "__dodo_crate_echo".to_string(),
            link_name: "__dodo_crate_echo_0123456789abcdef".to_string(),
            doc: String::new(),
            non_blocking: false,
            inputs: vec![arg(ty, Abi::Pointer)],
            output: Type::Void,
            output_abi: Abi::Void,
        })
    }

    #[test]
    fn output_is_deterministic() {
        let items: Vec<Item> = (0..16)
            .flat_map(|i| {
                let name = format!("Class{i}");
                [
                    class(&name, object(&name)),
                    method(&name, "new", Receiver::Static, vec![], object(&name)),
                ]
            })
            .collect();
        let generate =
            || TsModule::new(items.clone(), &opts()).generate_multiple(&opts(), "rust_type.ts");
        assert_eq!(generate(), generate());
    }

    #[test]
    fn foreign_classes_map_types_and_prune() {
        let items = vec![
            class("RustString", Type::String),
            method("RustString", "new", Receiver::Static, vec![], Type::String),
            class(
                "RustBytes",
                Type::Vec(Box::new(Type::Numeric(TypeNumeric::U8))),
            ),
            method("RustBytes", "new", Receiver::Static, vec![], Type::Void),
            echo(Type::Box(Box::new(Type::String))),
        ];
        insta::assert_snapshot!(generate(items));
    }

    #[test]
    fn emits_used_and_runtime_helpers() {
        let helper = |id: &str, runtime: bool, code: &str, symbols: Vec<HelperSymbol>| {
            Item::Helper(ItemHelper {
                id: id.to_string(),
                runtime,
                code: code.to_string(),
                symbols,
            })
        };
        let free = |id: &str| HelperSymbol {
            name: "__dodo_free".to_string(),
            link_name: format!("__dodo_crate_{id}___dodo_free_0123456789abcdef"),
            inputs: vec![Abi::Pointer],
            output: Abi::Void,
        };
        let items = vec![
            helper(
                "runtime",
                true,
                "abstract class RustPrototype<T> {}",
                vec![free("runtime")],
            ),
            helper(
                "encode",
                false,
                "function encode(value: string) {\n    return value;\n}",
                vec![free("encode")],
            ),
            helper("unused", false, "function unused() {}", vec![]),
            echo(Type::Custom {
                ts_type: "string".to_string(),
                to_rust: "encode({})".to_string(),
                from_rust: String::new(),
                helper: "encode".to_string(),
            }),
        ];
        insta::assert_snapshot!(generate(items));
    }

    #[test]
    #[should_panic(expected = "`__dodo_crate_Gate_drop` is defined more than once")]
    fn clashing_symbols_are_rejected() {
        generate(vec![
            class("Gate", object("Gate")),
            method("Gate", "drop", Receiver::Static, vec![], Type::Void),
        ]);
    }

    #[test]
    fn new_becomes_constructor() {
        let items = vec![
            class("Counter", object("Counter")),
            method(
                "Counter",
                "new",
                Receiver::Static,
                vec![arg(Type::Numeric(TypeNumeric::U32), Abi::U32)],
                object("Counter"),
            ),
            method(
                "Counter",
                "fork",
                Receiver::Ref,
                vec![arg(Type::Ref(Box::new(object("Counter"))), Abi::Pointer)],
                object("Counter"),
            ),
        ];
        insta::assert_snapshot!(generate(items));
    }

    #[test]
    fn receivers_reject_moved_values() {
        let this = || arg(object("Encoder"), Abi::Pointer);
        let items = vec![
            class("Encoder", object("Encoder")),
            method(
                "Encoder",
                "len",
                Receiver::Ref,
                vec![this()],
                Type::Numeric(TypeNumeric::U32),
            ),
            method(
                "Encoder",
                "append_frame",
                Receiver::RefMut,
                vec![this()],
                Type::Void,
            ),
            method(
                "Encoder",
                "finish",
                Receiver::Owned,
                vec![this()],
                Type::Void,
            ),
        ];
        insta::assert_snapshot!(generate(items));
    }

    fn non_blocking(mut item: Item) -> Item {
        if let Item::Method(method) = &mut item {
            method.func.non_blocking = true;
        }
        item
    }

    #[test]
    fn non_blocking_receivers_borrow() {
        let this = || arg(object("Decoder"), Abi::Pointer);
        let items = vec![
            class("Decoder", object("Decoder")),
            non_blocking(method(
                "Decoder",
                "next",
                Receiver::Ref,
                vec![this()],
                Type::Void,
            )),
            non_blocking(method(
                "Decoder",
                "seek",
                Receiver::RefMut,
                vec![this()],
                Type::Void,
            )),
            non_blocking(method(
                "Decoder",
                "finish",
                Receiver::Owned,
                vec![this()],
                Type::Void,
            )),
        ];
        insta::assert_snapshot!(generate(items));
    }
}
