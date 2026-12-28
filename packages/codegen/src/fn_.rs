use crate::util::Printer;
use crate::{FfiFunction, FfiType, RustType, TsModule};
use dodo_bindgen_rust_ir::{ItemFn, Receiver};
use heck::ToLowerCamelCase as _;

use super::ty::TypeExt as _;

#[derive(Clone, Debug, Default)]
pub struct FunctionDefs {
    pub functions: Vec<TsMethod>,
}

#[derive(Clone, Debug)]
pub struct TsMethod {
    pub non_blocking: bool,
    pub ident: String,
    pub inputs: Vec<RustType>,
    pub output: RustType,
    pub assoc: Option<Receiver>,
    pub ffi_ident: String,
    pub self_ty: Option<String>,
}

/* -------------------------------------------------------------------------- */

// MARK: transform

pub trait ItemFnExt {
    fn unwrap(self, module: &mut TsModule, class: Option<(String, Receiver)>) -> TsMethod;
}

impl ItemFnExt for ItemFn {
    fn unwrap(self, module: &mut TsModule, class: Option<(String, Receiver)>) -> TsMethod {
        let mut ffi_inputs = Vec::new();
        let mut inputs = Vec::new();
        for arg in self.inputs {
            ffi_inputs.push(FfiType::from(arg.abi));
            inputs.push(arg.ty.unwrap(module));
        }

        let output = self.output.unwrap(module);
        let ffi_ident = self.symbol;

        module.ffi_lib.interface.push_fn(FfiFunction {
            ident: ffi_ident.clone(),
            link_name: self.link_name,
            inputs: ffi_inputs,
            output: FfiType::from(self.output_abi),
            non_blocking: self.non_blocking,
        });

        let (self_ty, assoc) = class.unzip();
        let method = TsMethod {
            non_blocking: self.non_blocking,
            ident: self.name.to_lower_camel_case(),
            inputs,
            output,
            assoc,
            ffi_ident,
            self_ty,
        };
        module.uses_pin |= method.needs_pin();
        method
    }
}

impl FunctionDefs {
    pub fn push(&mut self, method: TsMethod) {
        self.functions.push(method);
    }
}

/* -------------------------------------------------------------------------- */

// MARK: print

fn return_stmt(output: &RustType) -> Option<String> {
    Some(match output {
        RustType::Void => return None,
        RustType::Numeric(_)
        | RustType::Boolean
        | RustType::FnPtr(_)
        | RustType::Ptr(_)
        | RustType::PtrMut(_)
        | RustType::Ref(_)
        | RustType::RefMut(_)
        | RustType::Unsupported => format!("return out! as {output};"),
        RustType::Custom { from_rust, .. } => {
            format!("return {};", from_rust.replace("{}", "out"))
        },
        RustType::UserDefined(ident) => {
            format!("return Reflect.construct(RustPrototype, [out!], {ident}) as {ident};")
        },
        rest => format!("return new {rest}(out!) as {output};"),
    })
}

impl TsMethod {
    pub fn needs_pin(&self) -> bool {
        self.non_blocking
            && self
                .inputs
                .iter()
                .any(|input| matches!(input, RustType::Custom { .. }))
    }

    fn is_constructor(&self) -> bool {
        self.ident == "new"
            && self.assoc == Some(Receiver::Static)
            && !self.non_blocking
            && self
                .self_ty
                .as_ref()
                .is_some_and(|class| self.output == RustType::UserDefined(class.clone()))
    }

    pub fn print(&self, printer: &mut Printer) {
        let TsMethod {
            ident,
            inputs,
            output,
            assoc,
            ffi_ident,
            self_ty,
            non_blocking,
        } = self;

        let inputs: Vec<&RustType> = inputs.iter().filter(|ty| **ty != RustType::Void).collect();
        let explicit = match assoc {
            Some(Receiver::Ref | Receiver::RefMut | Receiver::Owned) => &inputs[1..],
            Some(Receiver::Static) | None => &inputs[..],
        };

        let mut pre = Vec::new();
        let mut call_args = Vec::new();
        let borrow = |helper: &str| {
            if *non_blocking {
                format!("using borrow = await {helper}_async(this);")
            } else {
                format!("using borrow = {helper}(this);")
            }
        };
        match assoc {
            Some(Receiver::Ref) => {
                pre.push(borrow("__dodo_borrow"));
                call_args.push("borrow.ptr".to_string());
            },
            Some(Receiver::RefMut) => {
                pre.push(borrow("__dodo_borrow_mut"));
                call_args.push("borrow.ptr".to_string());
            },
            Some(Receiver::Owned) => {
                pre.push(if *non_blocking {
                    "const ptr = await __dodo_take_async(this);".to_string()
                } else {
                    "const ptr = this.take();".to_string()
                });
                call_args.push("ptr".to_string());
            },
            Some(Receiver::Static) | None => (),
        }

        let mut fn_args = Vec::new();
        let mut pinned = Vec::new();
        for (i, input) in explicit.iter().enumerate() {
            let arg = format!("arg_{i}");
            fn_args.push(format!("{arg}: {input}"));

            let value = match input {
                RustType::Numeric(_)
                | RustType::Boolean
                | RustType::FnPtr(_)
                | RustType::Ptr(_)
                | RustType::PtrMut(_)
                | RustType::Ref(_)
                | RustType::RefMut(_)
                | RustType::Unsupported => arg.clone(),
                RustType::Custom { to_rust, .. } => to_rust.replace("{}", &arg),
                _ => format!("{arg}.take()"),
            };

            if *non_blocking && matches!(input, RustType::Custom { .. }) {
                let temp = format!("pin_{i}");
                pre.push(format!("const {temp} = {value};"));
                pinned.push(temp.clone());
                pinned.push(arg);
                call_args.push(temp);
            } else {
                call_args.push(value);
            }
        }

        if self.is_constructor() {
            printer.list("constructor(", &fn_args, ") {");
            printer.indented(|printer| {
                printer.list(&format!("super(symbols.{ffi_ident}("), &call_args, "));");
            });
            printer.line("}");
            return;
        }

        let async_ = if *non_blocking { "async " } else { "" };
        let head = match (self_ty, assoc) {
            (Some(_), Some(Receiver::Static)) => format!("static {async_}{ident}("),
            (Some(_), _) => format!("{async_}{ident}("),
            (None, _) => format!("export {async_}function {ident}("),
        };
        let fn_output = match (output, non_blocking) {
            (RustType::Void, false) => String::new(),
            (rest, true) => format!(": Promise<{rest}>"),
            (rest, false) => format!(": {rest}"),
        };
        let await_ = if *non_blocking { "await " } else { "" };
        let out = match output {
            RustType::Void => "",
            _ => "const out = ",
        };
        let call = |printer: &mut Printer| {
            printer.list(
                &format!("{out}{await_}symbols.{ffi_ident}("),
                &call_args,
                ");",
            );
            if let Some(ret) = return_stmt(output) {
                printer.line(ret);
            }
        };

        printer.list(&head, &fn_args, &format!("){fn_output} {{"));
        printer.indented(|printer| {
            for stmt in &pre {
                printer.line(stmt);
            }
            if pinned.is_empty() {
                call(printer);
                return;
            }
            printer.list("const pinned = [", &pinned, "];");
            printer.line("__dodo_pinned.add(pinned);");
            printer.line("try {");
            printer.indented(call);
            printer.line("} finally {");
            printer.indented(|printer| printer.line("__dodo_pinned.delete(pinned);"));
            printer.line("}");
        });
        printer.line("}");
    }
}

impl FunctionDefs {
    pub fn print(&self) -> String {
        let mut printer = Printer::default();
        for method in &self.functions {
            printer.separate();
            method.print(&mut printer);
        }
        printer.finish()
    }
}

/* -------------------------------------------------------------------------- */

// MARK: print tests

#[cfg(test)]
mod print_tests {
    use super::*;
    use crate::TsModule;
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
            link_name: "__dodo_crate_test_fn_0123456789abcdef".to_string(),
            doc: String::new(),
            non_blocking: false,
            inputs,
            output,
            output_abi,
        }
    }

    fn print(item: ItemFn) -> String {
        let mut module = TsModule::default();
        module.ffi_lib.lib_name = "lib".to_string();
        let method = item.unwrap(&mut module, None);
        module.functions.push(method);
        format!("{}\n{}", module.ffi_lib.print(), module.functions.print())
    }

    #[test]
    fn test_empty() {
        insta::assert_snapshot!(print(func(vec![], Type::Void, Abi::Void)));
    }

    #[test]
    fn test_return() {
        let u8_ty = Type::Numeric(TypeNumeric::U8);
        insta::assert_snapshot!(print(func(
            vec![arg(u8_ty.clone(), Abi::U8)],
            u8_ty,
            Abi::U8
        )));
    }

    fn custom(ts_type: &str, to_rust: &str, from_rust: &str) -> Type {
        Type::Custom {
            ts_type: ts_type.to_string(),
            to_rust: to_rust.to_string(),
            from_rust: from_rust.to_string(),
            helper: String::new(),
        }
    }

    #[test]
    fn test_many_args() {
        let custom = Type::Object {
            module_path: "crate".to_string(),
            name: "CustomType".to_string(),
        };
        insta::assert_snapshot!(print(func(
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
        )));
    }

    #[test]
    fn test_custom() {
        insta::assert_snapshot!(print(func(
            vec![arg(
                custom("string", "`${{}}`.codePointAt(0)!", "''"),
                Abi::U32,
            )],
            custom(
                "Float64Array<ArrayBuffer>",
                "",
                "__dodo_decode_vec({}, Float64Array)",
            ),
            Abi::Pointer,
        )));
    }

    #[test]
    fn test_non_blocking_pins_buffers() {
        let mut item = func(
            vec![
                arg(
                    custom("Uint8Array<ArrayBuffer>", "__dodo_view({})", ""),
                    Abi::Buffer,
                ),
                arg(custom("string", "__dodo_encode_str({})", ""), Abi::Buffer),
            ],
            Type::Void,
            Abi::Void,
        );
        item.non_blocking = true;
        let mut module = TsModule::default();
        let method = item.unwrap(&mut module, None);
        assert!(module.uses_pin);
        module.functions.push(method);
        insta::assert_snapshot!(module.functions.print());
    }
}
