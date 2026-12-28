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

const LOADER: &str = r#"
function __dodo_file_name(name: string, os: string): string {
    switch (os) {
        case "windows":
            return `${name}.dll`;
        case "darwin":
            return `lib${name}.dylib`;
        default:
            return `lib${name}.so`;
    }
}

function __dodo_paths(): string[] {
    if (/^([a-z]:)?[\\/]/i.test(__dodo_name)) {
        return [__dodo_name];
    }
    const file = __dodo_file_name(__dodo_name, Deno.build.os);
    const dir = import.meta.dirname;
    return dir ? [`${dir}/${file}`, file] : [file];
}

function __dodo_load(paths: (string | URL)[]) {
    const meta = import.meta as ImportMeta & { snapshot?: { snapshotting?: boolean } };
    if (meta.snapshot?.snapshotting) {
        throw new Error(
            `cannot load native library "${__dodo_name}" while a snapshot is being created, do not call it at the top level of a module`,
        );
    }
    const tried: string[] = [];
    for (const path of paths) {
        let probe;
        try {
            probe = Deno.dlopen(path, {});
        } catch (error) {
            tried.push(`\n  ${path}: ${error instanceof Error ? error.message : error}`);
            continue;
        }
        try {
            const library = Deno.dlopen(path, __dodo_interface);
            for (const key of Object.keys(__dodo_interface)) {
                Object.defineProperty(symbols, key, { value: Reflect.get(library.symbols, key) });
            }
            return;
        } catch (error) {
            throw new Error(
                `native library "${__dodo_name}" at ${path} does not match its bindings, they are from different versions: ${error instanceof Error ? error.message : error}`,
                { cause: error },
            );
        } finally {
            probe.close();
        }
    }
    throw new Error(`could not load native library "${__dodo_name}", tried:${tried.join("")}`);
}

for (const key of Object.keys(__dodo_interface)) {
    Object.defineProperty(symbols, key, {
        configurable: true,
        enumerable: true,
        get() {
            __dodo_load(__dodo_paths());
            return Reflect.get(symbols, key);
        },
    });
}
"#;

const LAZY_LOADER: &str = r#"
export function load(path?: string | URL) {
    __dodo_load(path === undefined ? __dodo_paths() : [path]);
}
"#;

impl FfiLib {
    pub fn print(&self) -> String {
        let FfiLib {
            interface,
            lib_name,
            lazy,
            export,
        } = self;

        let mut printer = Printer::default();
        printer.line(format!(
            "const __dodo_name = /* nix-library: {lib_name} */ '{lib_name}';"
        ));
        printer.separate();
        printer.line("const __dodo_interface = {");
        printer.indented(|printer| {
            for symbol in &interface.symbols {
                symbol.print(printer);
            }
        });
        printer.line("} as const;");
        printer.separate();
        let export = if *export { "export " } else { "" };
        printer.line(format!(
            "{export}const symbols = {{}} as Deno.DynamicLibrary<typeof __dodo_interface>[\"symbols\"];"
        ));

        let mut out = printer.finish();
        out.push_str(LOADER);
        if *lazy {
            out.push_str(LAZY_LOADER);
        }
        out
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
        insta::assert_snapshot!(ffi_lib.print());
    }

    #[test]
    fn lazy_only_adds_load() {
        let mut ffi_lib = FfiLib {
            lib_name: "lib".to_string(),
            ..FfiLib::default()
        };
        let default = ffi_lib.print();
        ffi_lib.lazy = true;
        assert_eq!(ffi_lib.print(), format!("{default}{LAZY_LOADER}"));
    }

    #[test]
    fn library_name_follows_its_marker() {
        let ffi_lib = FfiLib {
            lib_name: "watch".to_string(),
            ..FfiLib::default()
        };
        let marked = "const __dodo_name = /* nix-library: watch */ 'watch';\n";
        assert!(ffi_lib.print().starts_with(marked));
    }
}
