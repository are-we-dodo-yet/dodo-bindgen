use std::fmt;

use crate::util::Printer;

/* -------------------------------------------------------------------------- */

// MARK: api
// https://docs.deno.com/runtime/reference/deno_namespace_apis/#supported-types
#[derive(Clone, Debug, PartialEq)]
pub enum FfiType {
    U8,
    U16,
    U32,
    U64,
    Usize,
    I8,
    I16,
    I32,
    I64,
    Isize,
    F32,
    F64,
    Void,
    Bool,
    Pointer,
    Buffer, /* cannot be constructed directly. must be passed through the utility modules for
             * conversion from opaque pointer to access internal buffer */
    FnPointer,
    // Struct, // [!TODO] support for struct type
}

// https://docs.deno.com/api/deno/~/Deno.ForeignFunction
#[derive(Clone, Debug, PartialEq)]
pub struct FfiFunction {
    pub ident: String,
    pub link_name: String,
    pub inputs: Vec<FfiType>,
    pub output: FfiType,
    pub non_blocking: bool, /* [!ISSUE] how to prevent data races and enforce integrity
                             * pub optional:     bool, */
}

// https://docs.deno.com/api/deno/~/Deno.ForeignLibraryInterface
#[derive(Clone, Debug, PartialEq)]
pub enum FfiSymbol {
    Function(FfiFunction),
    // Static(FfiStatic),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FfiInterface {
    pub symbols: Vec<FfiSymbol>,
}

impl FfiInterface {
    pub fn push_fn(&mut self, ffi_function: FfiFunction) {
        for FfiSymbol::Function(existing) in &self.symbols {
            assert!(
                existing.ident != ffi_function.ident,
                "symbol `{}` is defined more than once, rename one of the items",
                existing.ident
            );
        }
        self.symbols.push(FfiSymbol::Function(ffi_function));
    }
    pub fn append(&mut self, other: &mut FfiInterface) {
        self.symbols.append(&mut other.symbols);
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FfiLib {
    pub interface: FfiInterface,
    pub lib_name: String,
    pub lazy: bool,
    pub export: bool,
}

impl FfiLib {
    pub fn file_name(lib_name: &str, target: &str, extension: &str) -> String {
        format!("{lib_name}.{target}.{extension}")
    }
}

/* -------------------------------------------------------------------------- */

// MARK: print

#[rustfmt::skip]
impl fmt::Display for FfiType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            FfiType::U8        => "u8",
            FfiType::U16       => "u16",
            FfiType::U32       => "u32",
            FfiType::U64       => "u64",
            FfiType::Usize     => "usize",
            FfiType::I8        => "i8",
            FfiType::I16       => "i16",
            FfiType::I32       => "i32",
            FfiType::I64       => "i64",
            FfiType::Isize     => "isize",
            FfiType::F32       => "f32",
            FfiType::F64       => "f64",
            FfiType::Void      => "void",
            FfiType::Bool      => "bool",
            FfiType::Pointer   => "pointer",
            FfiType::Buffer    => "buffer",
            FfiType::FnPointer => "function",
        })
    }
}

impl FfiFunction {
    fn print(&self, printer: &mut Printer) {
        let FfiFunction {
            ident,
            link_name,
            inputs,
            output,
            non_blocking,
        } = self;

        let inputs: Vec<String> = inputs
            .iter()
            .filter(|ffi_type| **ffi_type != FfiType::Void)
            .map(|ffi_type| format!("\"{ffi_type}\""))
            .collect();

        let mut fields = vec![
            format!("name: \"{link_name}\""),
            format!("parameters: [{}]", inputs.join(", ")),
            format!("result: \"{output}\""),
        ];
        if *non_blocking {
            fields.push("nonblocking: true".to_string());
        }
        printer.list(&format!("{ident}: {{"), &fields, "},");
    }
}

impl FfiSymbol {
    fn print(&self, printer: &mut Printer) {
        match self {
            FfiSymbol::Function(ffi_function) => ffi_function.print(printer),
        }
    }
}

impl FfiLib {
    pub fn print(&self) -> String {
        let FfiLib {
            interface,
            lib_name,
            lazy,
            export,
        } = self;

        let file_name = FfiLib::file_name(
            lib_name,
            "${Deno.build.target}",
            "${({ windows: \"dll\", darwin: \"dylib\" } as Record<string, string>)[Deno.build.os] ?? \"so\"}",
        );

        let mut printer = Printer::default();
        printer.line("const __dodo_lib = new URL(");
        printer.indented(|printer| {
            printer.line(format!("`./{file_name}`,"));
            printer.line("import.meta.url,");
        });
        printer.line(");");

        let symbols = |printer: &mut Printer| {
            for symbol in &interface.symbols {
                symbol.print(printer);
            }
        };
        if *lazy {
            // [!TODO] refactor to a class?
            printer.line("// deno-lint-ignore no-explicit-any");
            printer.line("let symbols: any;");
            printer.separate();
            printer.line("export function load(path: string | URL = __dodo_lib) {");
            printer.indented(|printer| {
                printer.line("const { dlopen } = Deno;");
                printer.line("const { symbols: symbols_ } = dlopen(path, {");
                printer.indented(symbols);
                printer.line("});");
                printer.line("symbols = symbols_;");
            });
            printer.line("}");
        } else {
            let export = if *export { "export " } else { "" };
            printer.line(format!(
                "{export}const {{ symbols }} = Deno.dlopen(__dodo_lib, {{"
            ));
            printer.indented(symbols);
            printer.line("});");
        }
        printer.finish()
    }
}

/* -------------------------------------------------------------------------- */

// MARK: tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print() {
        let mut ffi_lib = FfiLib {
            lib_name: "lib".to_string(),
            export: true,
            ..FfiLib::default()
        };
        ffi_lib.interface.push_fn(FfiFunction {
            ident: "some_symbol".to_string(),
            link_name: "some_symbol_0123456789abcdef".to_string(),
            inputs: vec![FfiType::Pointer, FfiType::U8],
            output: FfiType::Void,
            non_blocking: false,
        });
        ffi_lib.interface.push_fn(FfiFunction {
            ident: "slow_symbol".to_string(),
            link_name: "slow_symbol_0123456789abcdef".to_string(),
            inputs: vec![FfiType::Buffer],
            output: FfiType::U64,
            non_blocking: true,
        });
        let eager = ffi_lib.print();
        ffi_lib.lazy = true;
        let lazy = ffi_lib.print();
        insta::assert_snapshot!(format!("{eager}\n{lazy}"));
    }
}
