use std::collections::{HashMap, HashSet};

use crate::util::*;
use crate::{ClassDefs, FfiFunction, FfiLib, FfiType, FunctionDefs, RustTypeDefs, TsFormat, UserDefinedDefs};
use dodo_bindgen_rust_ir::{Item, ItemClass, ItemFn, ItemMethod, ItemTs, Type, tag};
use syn::Ident;

use super::fn_::ItemFnExt as _;

/* -------------------------------------------------------------------------- */

#[derive(Clone, Debug)]
pub struct CodegenOpts {
    pub file_name: String,
    pub dylib_path: String,
    pub lazy: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TsModule {
    pub ffi_lib: FfiLib, // symbol definitions
    pub type_defs: RustTypeDefs, /* import statements or type definitions if `inline = true`.
                          * links to standard types */
    pub user_defs: UserDefinedDefs,
    pub functions: FunctionDefs,
    pub class_defs: ClassDefs,
    pub class_types: HashMap<Type, Ident>,
    pub uses_js_string: bool,
}

const JS_STRING_HELPERS: &str = r#"
const __dodo_encoder = new TextEncoder();
const __dodo_decoder = new TextDecoder();

function __dodo_encode_str(value: string): Uint8Array<ArrayBuffer> {
    const buffer = new Uint8Array(8 + value.length * 3);
    const { written } = __dodo_encoder.encodeInto(value, buffer.subarray(8));
    new DataView(buffer.buffer).setBigUint64(0, BigInt(written), true);
    return buffer;
}

function __dodo_decode_str(raw: Deno.PointerValue): string {
    const view = new Deno.UnsafePointerView(raw!);
    const len = Number(view.getBigUint64(8));
    const value = len === 0
        ? ""
        : __dodo_decoder.decode(Deno.UnsafePointerView.getArrayBuffer(view.getPointer(0)!, len));
    symbols.__dodo_js_string_free(raw);
    return value;
}
"#;

// TODO: use buffer where possible to handle large projects

fn type_contains(haystack: &Type, needle: &Type) -> bool {
    if haystack == needle {
        return true;
    }
    match haystack {
        Type::Ptr(elem)
        | Type::PtrMut(elem)
        | Type::Ref(elem)
        | Type::RefMut(elem)
        | Type::Box(elem)
        | Type::Slice(elem)
        | Type::Vec(elem)
        | Type::Array { elem, .. } => type_contains(elem, needle),
        Type::Tuple(elems) => elems.iter().any(|elem| type_contains(elem, needle)),
        Type::FnPtr { inputs, output } => {
            inputs.iter().any(|input| type_contains(input, needle)) || type_contains(output, needle)
        },
        _ => false,
    }
}

fn fn_types(func: &ItemFn) -> impl Iterator<Item = &Type> {
    func.inputs
        .iter()
        .map(|arg| &arg.ty)
        .chain(std::iter::once(&func.output))
}

fn is_foreign(class: &ItemClass) -> bool {
    !matches!(class.ty, Type::Object { .. })
}

fn kept_classes(classes: &[ItemClass], methods: &[ItemMethod], fns: &[ItemFn]) -> HashSet<String> {
    let mut kept: HashSet<String> = classes
        .iter()
        .filter(|class| !is_foreign(class))
        .map(|class| class.name.clone())
        .collect();
    let mut roots: Vec<&Type> = fns.iter().flat_map(fn_types).collect();
    roots.extend(
        methods
            .iter()
            .filter(|method| kept.contains(&method.class))
            .flat_map(|method| fn_types(&method.func)),
    );

    loop {
        let newly_kept: Vec<&ItemClass> = classes
            .iter()
            .filter(|class| is_foreign(class) && !kept.contains(&class.name))
            .filter(|class| roots.iter().any(|root| type_contains(root, &class.ty)))
            .collect();
        if newly_kept.is_empty() {
            return kept;
        }
        for class in newly_kept {
            kept.insert(class.name.clone());
            roots.extend(
                methods
                    .iter()
                    .filter(|method| method.class == class.name)
                    .flat_map(|method| fn_types(&method.func)),
            );
        }
    }
}

impl TsModule {
    pub fn new(items: Vec<Item>, opts: &CodegenOpts) -> Self {
        let mut module = TsModule::default();
        module.ffi_lib.dylib_path = opts.dylib_path.clone();
        module.ffi_lib.lazy = opts.lazy;

        module.unwrap(items);
        module.user_defs.dedup(&module.class_defs);
        module
    }

    fn unwrap(&mut self, items: Vec<Item>) {
        let mut classes = Vec::new();
        let mut methods = Vec::new();
        let mut fns = Vec::new();
        let mut snippets = Vec::new();
        for item in items {
            match item {
                Item::Fn(item_fn) => fns.push(item_fn),
                Item::Method(item_method) => methods.push(item_method),
                Item::Class(item_class) => classes.push(item_class),
                Item::Ts(item_ts) => snippets.push(item_ts),
            }
        }

        let kept = kept_classes(&classes, &methods, &fns);
        let foreign: HashSet<String> = classes
            .iter()
            .filter(|class| is_foreign(class))
            .map(|class| class.name.clone())
            .collect();
        let is_kept = |class: &str| !foreign.contains(class) || kept.contains(class);

        for ItemClass {
            name,
            drop_symbol,
            ty,
            ..
        } in classes.into_iter().filter(|class| is_kept(&class.name))
        {
            let class = format_ident!("{}", name);
            let drop_symbol = format_ident!("{}", drop_symbol);
            self.ffi_lib.interface.push_fn(FfiFunction {
                ident: drop_symbol.clone(),
                inputs: vec![FfiType::Pointer],
                output: FfiType::Void,
                non_blocking: false,
            });
            self.class_types.insert(ty, class.clone());
            self.class_defs.store.entry(class).or_default().drop_symbol = Some(drop_symbol);
        }

        for item_fn in fns {
            let method = item_fn.unwrap(self, None);
            self.functions.push(method);
        }

        for ItemMethod {
            class,
            receiver,
            func,
        } in methods.into_iter().filter(|method| is_kept(&method.class))
        {
            let class = format_ident!("{}", class);
            let method = func.unwrap(self, Some((class.clone(), receiver)));
            self.class_defs.store.entry(class).or_default().methods.push(method);
        }

        for ItemTs { class, code } in snippets.into_iter().filter(|snippet| is_kept(&snippet.class)) {
            self.class_defs
                .store
                .entry(format_ident!("{}", class))
                .or_default()
                .snippets
                .push(code);
        }

        if self.uses_js_string {
            self.ffi_lib.interface.push_fn(FfiFunction {
                ident: format_ident!("{}", tag::JS_STRING_FREE_SYMBOL),
                inputs: vec![FfiType::Pointer],
                output: FfiType::Void,
                non_blocking: false,
            });
        }
    }

    fn helpers(&self) -> &'static str {
        if self.uses_js_string { JS_STRING_HELPERS } else { "" }
    }

    /// Generate a single typescript module with rust type definitions inlined
    pub fn generate_single(self, _opts: &CodegenOpts) -> String {
        let helpers = self.helpers();
        let TsModule {
            ffi_lib,
            type_defs,
            user_defs,
            functions,
            class_defs,
            ..
        } = self;

        let type_defs = type_defs.print_inline();
        let ffi_lib = ffi_lib.to_token_stream().to_string();
        let user_defs = user_defs.to_token_stream().to_string();
        let functions = functions.to_token_stream().to_string();
        let class_defs = class_defs.print();

        TsFormat::format(format!(
            "// deno-lint-ignore-file\n
            {ffi_lib}
            {type_defs}
            {helpers}
            {user_defs}
            {class_defs}
            {functions}
            "
        ))
    }

    /// Generate multiple typescript modules with rust type definitions on a
    /// separate file
    pub fn generate_multiple(self, _opts: &CodegenOpts, type_defs_name: &str) -> (String, String) {
        let helpers = self.helpers();
        let TsModule {
            mut ffi_lib,
            type_defs,
            user_defs,
            functions,
            class_defs,
            ..
        } = self;
        ffi_lib.export = true;

        let mut type_defs_builder = String::from("// deno-lint-ignore-file\n");
        type_defs_builder.push_str(&type_defs.print_inline());
        let (type_defs, imports) = type_defs.print_separate(type_defs_builder, type_defs_name);

        let ffi_lib = ffi_lib.to_token_stream().to_string();
        let user_defs = user_defs.to_token_stream().to_string();
        let functions = functions.to_token_stream().to_string();
        let class_defs = class_defs.print();

        let module = TsFormat::format(format!(
            "
            {imports}
            {ffi_lib}
            {helpers}
            {user_defs}
            {class_defs}
            {functions}
            "
        ));

        (module, type_defs)
    }
}
