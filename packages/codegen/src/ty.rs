use std::collections::BTreeSet;
use std::fmt;

use crate::util::Printer;
use crate::{ClassDefs, FfiType, TsModule};
use dodo_bindgen_rust_ir::{Abi, Type, TypeNumeric};

/* -------------------------------------------------------------------------- */

// MARK: rust type

#[derive(Clone, Debug, PartialEq)]
pub enum RustTypeNumeric {
    U8,
    U16,
    U32,
    I8,
    I16,
    I32,
    F32,
    F64,
    U64,
    I64,
    Usize,
    Isize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RustType {
    Void,
    Numeric(RustTypeNumeric),
    Boolean,
    FnPtr(String), // pointer object containing actual reference value and signature value
    Ptr(Box<RustType>),
    PtrMut(Box<RustType>),
    Ref(Box<RustType>),
    RefMut(Box<RustType>),
    Box(Box<RustType>),
    Str,
    Slice(Box<RustType>),
    Vec(Box<RustType>),
    Tuple(Vec<RustType>),
    UserDefined(String),
    Unsupported, // generic deno pointer object
    Custom {
        ts_type: String,
        to_rust: String,
        from_rust: String,
    },
}

fn numeric(type_numeric: TypeNumeric) -> RustTypeNumeric {
    match type_numeric {
        TypeNumeric::U8 => RustTypeNumeric::U8,
        TypeNumeric::U16 => RustTypeNumeric::U16,
        TypeNumeric::U32 => RustTypeNumeric::U32,
        TypeNumeric::I8 => RustTypeNumeric::I8,
        TypeNumeric::I16 => RustTypeNumeric::I16,
        TypeNumeric::I32 => RustTypeNumeric::I32,
        TypeNumeric::F32 => RustTypeNumeric::F32,
        TypeNumeric::F64 => RustTypeNumeric::F64,
        TypeNumeric::U64 => RustTypeNumeric::U64,
        TypeNumeric::I64 => RustTypeNumeric::I64,
        TypeNumeric::Usize => RustTypeNumeric::Usize,
        TypeNumeric::Isize => RustTypeNumeric::Isize,
    }
}

/* -------------------------------------------------------------------------- */

// MARK:  transform

pub trait TypeExt {
    fn unwrap(self, module: &mut TsModule) -> RustType;
}

impl TypeExt for Type {
    fn unwrap(self, module: &mut TsModule) -> RustType {
        fn match_str_or_slice(
            elem: Box<Type>,
            module: &mut TsModule,
            fallback: &dyn Fn(Box<Type>, &mut TsModule) -> RustType,
        ) -> RustType {
            match *elem {
                Type::Str => {
                    module.type_defs.insert(RustTypeList::Str);
                    RustType::Str
                },
                Type::Slice(elem) => {
                    module.type_defs.insert(RustTypeList::Slice);
                    let elem = Box::new(elem.unwrap(module));
                    RustType::Slice(elem)
                },
                _ => fallback(elem, module),
            }
        }

        if let Some(class) = module.class_types.get(&self) {
            return RustType::UserDefined(class.clone());
        }

        let type_defs = &mut module.type_defs;
        match self {
            Type::Void => RustType::Void,
            Type::Numeric(type_numeric) => RustType::Numeric(numeric(type_numeric)),
            Type::Bool => RustType::Boolean,
            fn_ptr @ Type::FnPtr { .. } => {
                type_defs.insert(RustTypeList::FnPtr);
                RustType::FnPtr(fn_ptr.to_string())
            },
            Type::Ptr(elem) => match_str_or_slice(elem, module, &|elem, module| {
                module.type_defs.insert(RustTypeList::Ptr);
                RustType::Ptr(Box::new(elem.unwrap(module)))
            }),
            Type::PtrMut(elem) => match_str_or_slice(elem, module, &|elem, module| {
                module.type_defs.insert(RustTypeList::PtrMut);
                RustType::PtrMut(Box::new(elem.unwrap(module)))
            }),
            Type::Ref(elem) => match_str_or_slice(elem, module, &|elem, module| {
                module.type_defs.insert(RustTypeList::Ref);
                RustType::Ref(Box::new(elem.unwrap(module)))
            }),
            Type::RefMut(elem) => match_str_or_slice(elem, module, &|elem, module| {
                module.type_defs.insert(RustTypeList::RefMut);
                RustType::RefMut(Box::new(elem.unwrap(module)))
            }),
            Type::Box(elem) => match_str_or_slice(elem, module, &|elem, module| {
                module.type_defs.insert(RustTypeList::Box);
                RustType::Box(Box::new(elem.unwrap(module)))
            }),
            Type::Str => {
                type_defs.insert(RustTypeList::Str);
                RustType::Str
            },
            Type::Slice(elem) => {
                type_defs.insert(RustTypeList::Slice);
                RustType::Slice(Box::new(elem.unwrap(module)))
            },
            Type::Vec(elem) => {
                type_defs.insert(RustTypeList::Vec);
                RustType::Vec(Box::new(elem.unwrap(module)))
            },
            Type::Tuple(elems) => {
                type_defs.insert(RustTypeList::Tuple);
                RustType::Tuple(elems.into_iter().map(|elem| elem.unwrap(module)).collect())
            },
            Type::Object { name, .. } => {
                module.user_defs.insert(name.clone());
                RustType::UserDefined(name)
            },
            Type::Custom {
                ts_type,
                to_rust,
                from_rust,
                helper,
            } => {
                if !helper.is_empty() {
                    module.used_helpers.insert(helper);
                }
                RustType::Custom {
                    ts_type,
                    to_rust,
                    from_rust,
                }
            },
            Type::String | Type::Array { .. } | Type::Opaque => {
                type_defs.insert(RustTypeList::Unsupported);
                RustType::Unsupported
            },
        }
    }
}

impl From<Abi> for FfiType {
    fn from(abi: Abi) -> Self {
        match abi {
            Abi::Void => FfiType::Void,
            Abi::U8 => FfiType::U8,
            Abi::U16 => FfiType::U16,
            Abi::U32 => FfiType::U32,
            Abi::U64 => FfiType::U64,
            Abi::Usize => FfiType::Usize,
            Abi::I8 => FfiType::I8,
            Abi::I16 => FfiType::I16,
            Abi::I32 => FfiType::I32,
            Abi::I64 => FfiType::I64,
            Abi::Isize => FfiType::Isize,
            Abi::F32 => FfiType::F32,
            Abi::F64 => FfiType::F64,
            Abi::Bool => FfiType::Bool,
            Abi::Pointer => FfiType::Pointer,
            Abi::Buffer => FfiType::Buffer,
            Abi::Function => FfiType::FnPointer,
        }
    }
}

/* -------------------------------------------------------------------------- */

// MARK: transform tests

#[cfg(test)]
mod transform_tests {
    use super::*;

    #[test]
    fn test_ts_type() {
        let mut module = TsModule::default();
        assert_eq!(Type::Void.unwrap(&mut module), RustType::Void);
        assert_eq!(
            Type::Ref(Box::new(Type::Str)).unwrap(&mut module),
            RustType::Str
        );
        assert_eq!(
            Type::FnPtr {
                inputs: vec![Type::Numeric(TypeNumeric::U8)],
                output: Box::new(Type::Numeric(TypeNumeric::U8)),
            }
            .unwrap(&mut module),
            RustType::FnPtr("extern \"C\" fn(u8) -> u8".to_string())
        );
    }

    #[test]
    fn test_custom_records_helper() {
        let mut module = TsModule::default();
        let ty = Type::Custom {
            ts_type: "string".to_string(),
            to_rust: "encode({})".to_string(),
            from_rust: "decode({})".to_string(),
            helper: "codec".to_string(),
        };
        assert!(matches!(ty.unwrap(&mut module), RustType::Custom { .. }));
        assert!(module.used_helpers.contains("codec"));
    }
}

/* -------------------------------------------------------------------------- */

// MARK: print

impl fmt::Display for RustTypeNumeric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RustTypeNumeric::U64
            | RustTypeNumeric::I64
            | RustTypeNumeric::Usize
            | RustTypeNumeric::Isize => "bigint",
            _ => "number",
        })
    }
}

impl fmt::Display for RustType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn pointer(f: &mut fmt::Formatter<'_>, name: &str, elem: &RustType) -> fmt::Result {
            match elem {
                RustType::Str | RustType::Slice(_) => write!(f, "{elem}"),
                _ => write!(f, "{name}<{elem}>"),
            }
        }

        match self {
            RustType::Void => f.write_str("void"),
            RustType::Numeric(ts_type_numeric) => write!(f, "{ts_type_numeric}"),
            RustType::Boolean => f.write_str("boolean"),
            RustType::FnPtr(sig) => write!(f, "RustFnPtr<{sig:?}>"),
            RustType::Ptr(elem) => pointer(f, "RustPtr", elem),
            RustType::PtrMut(elem) => pointer(f, "RustPtrMut", elem),
            RustType::Ref(elem) => pointer(f, "RustRef", elem),
            RustType::RefMut(elem) => pointer(f, "RustRefMut", elem),
            RustType::Box(elem) => pointer(f, "RustBox", elem),
            RustType::Str => f.write_str("RustStr"),
            RustType::Slice(elem) => write!(f, "RustSlice<{elem}>"),
            RustType::Vec(elem) => write!(f, "RustVec<{elem}>"),
            RustType::Tuple(elems) => {
                let elems: Vec<String> = elems.iter().map(RustType::to_string).collect();
                write!(f, "RustTuple<[{}]>", elems.join(", "))
            },
            RustType::UserDefined(ident) => f.write_str(ident),
            RustType::Unsupported => f.write_str("RustUnsupportedType"),
            RustType::Custom { ts_type, .. } => f.write_str(ts_type),
        }
    }
}

/* -------------------------------------------------------------------------- */

// MARK: user defined

/// Container for user-defined types that do not have implementations or not
/// included in the list of declared structs
#[derive(Clone, Debug, Default)]
pub struct UserDefinedDefs {
    store: BTreeSet<String>,
}

impl UserDefinedDefs {
    fn insert(&mut self, ident: String) {
        self.store.insert(ident);
    }

    /// removes any user defined type from this list if it matches that from the
    /// list of class definitions
    pub fn dedup(&mut self, class_defs: &ClassDefs) {
        class_defs.store.keys().for_each(|class_name| {
            self.store
                .extract_if(.., |user_defined| *user_defined == *class_name)
                .for_each(drop);
        });
    }
}

impl UserDefinedDefs {
    pub fn print(&self) -> String {
        let mut printer = Printer::default();
        for ident in &self.store {
            printer.line(format!(
                "export class {ident} extends RustPrototype<{ident}> {{}}"
            ));
        }
        printer.finish()
    }
}

/* -------------------------------------------------------------------------- */

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum RustTypeList {
    FnPtr,
    Ptr,
    PtrMut,
    Ref,
    RefMut,
    Box,
    Str,
    Slice,
    Vec,
    Tuple,
    Unsupported,
    // types not checked:
    // Void,
    // Boolean,
    // UserDefined,
}

impl fmt::Display for RustTypeList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RustTypeList::FnPtr => "RustFnPtr",
            RustTypeList::Ptr => "RustPtr",
            RustTypeList::PtrMut => "RustPtrMut",
            RustTypeList::Ref => "RustRef",
            RustTypeList::RefMut => "RustRefMut",
            RustTypeList::Box => "RustBox",
            RustTypeList::Str => "RustStr",
            RustTypeList::Slice => "RustSlice",
            RustTypeList::Vec => "RustVec",
            RustTypeList::Tuple => "RustTuple",
            RustTypeList::Unsupported => "RustUnsupportedType",
        })
    }
}

/* -------------------------------------------------------------------------- */

// MARK: rust type defs

/// Helper for generating typescript declarations/representations of standard
/// rust types. These types should not be exposed to downstream external users
/// of the generated ffi library to prevent accidental misuse of the API
#[derive(Clone, Debug, Default)]
pub struct RustTypeDefs {
    store: BTreeSet<RustTypeList>,
}

impl RustTypeDefs {
    fn insert(&mut self, ty: RustTypeList) {
        self.store.insert(ty);
    }
}

impl RustTypeDefs {
    /// Print rust types as a new file, along with an import statement
    pub fn print_separate(&self, type_defs_name: &str) -> (String, String) {
        let mut type_imports = Vec::new();
        let mut class_imports = vec![
            "RustPrototype".to_string(),
            "__dodo_borrow".to_string(),
            "__dodo_borrow_mut".to_string(),
            "__dodo_borrow_async".to_string(),
            "__dodo_borrow_mut_async".to_string(),
            "__dodo_take_async".to_string(),
            "__dodo_dispose".to_string(),
        ];

        for ty in &self.store {
            match ty {
                RustTypeList::Box
                | RustTypeList::Str
                | RustTypeList::Slice
                | RustTypeList::Vec
                | RustTypeList::Tuple => class_imports.push(ty.to_string()),
                rest => type_imports.push(rest.to_string()),
            };
        }

        let mut exports = Printer::default();
        let mut imports = Printer::default();
        if !type_imports.is_empty() {
            exports.list("export type {", &type_imports, "};");
            imports.list(
                "import type {",
                &type_imports,
                &format!("}} from \"./{type_defs_name}\";"),
            );
        }
        exports.list("export {", &class_imports, "};");
        imports.list(
            "import {",
            &class_imports,
            &format!("}} from \"./{type_defs_name}\";"),
        );

        (exports.finish(), imports.finish())
    }
}
