use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Type {
    #[default]
    Void,
    Numeric(TypeNumeric),
    Bool,
    FnPtr {
        inputs: Vec<Type>,
        output: Box<Type>,
    },
    Ptr(Box<Type>),
    PtrMut(Box<Type>),
    Ref(Box<Type>),
    RefMut(Box<Type>),
    Box(Box<Type>),
    Str,
    String,
    Slice(Box<Type>),
    Array {
        elem: Box<Type>,
        len: u32,
    },
    Vec(Box<Type>),
    Tuple(Vec<Type>),
    Object {
        module_path: String,
        name: String,
    },
    Opaque,
    Custom {
        ts_type: String,
        to_rust: String,
        from_rust: String,
        helper: String,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum TypeNumeric {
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
}

impl fmt::Display for TypeNumeric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TypeNumeric::U8 => "u8",
            TypeNumeric::U16 => "u16",
            TypeNumeric::U32 => "u32",
            TypeNumeric::U64 => "u64",
            TypeNumeric::Usize => "usize",
            TypeNumeric::I8 => "i8",
            TypeNumeric::I16 => "i16",
            TypeNumeric::I32 => "i32",
            TypeNumeric::I64 => "i64",
            TypeNumeric::Isize => "isize",
            TypeNumeric::F32 => "f32",
            TypeNumeric::F64 => "f64",
        })
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn list(f: &mut fmt::Formatter<'_>, types: &[Type]) -> fmt::Result {
            for (i, ty) in types.iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{ty}")?;
            }
            Ok(())
        }

        match self {
            Type::Void => f.write_str("()"),
            Type::Numeric(numeric) => write!(f, "{numeric}"),
            Type::Bool => f.write_str("bool"),
            Type::FnPtr { inputs, output } => {
                f.write_str("extern \"C\" fn(")?;
                list(f, inputs)?;
                f.write_str(")")?;
                if **output != Type::Void {
                    write!(f, " -> {output}")?;
                }
                Ok(())
            },
            Type::Ptr(elem) => write!(f, "*const {elem}"),
            Type::PtrMut(elem) => write!(f, "*mut {elem}"),
            Type::Ref(elem) => write!(f, "&{elem}"),
            Type::RefMut(elem) => write!(f, "&mut {elem}"),
            Type::Box(elem) => write!(f, "Box<{elem}>"),
            Type::Str => f.write_str("str"),
            Type::String => f.write_str("String"),
            Type::Slice(elem) => write!(f, "[{elem}]"),
            Type::Array { elem, len } => write!(f, "[{elem}; {len}]"),
            Type::Vec(elem) => write!(f, "Vec<{elem}>"),
            Type::Tuple(elems) => {
                f.write_str("(")?;
                list(f, elems)?;
                if elems.len() == 1 {
                    f.write_str(",")?;
                }
                f.write_str(")")
            },
            Type::Object { module_path, name } => write!(f, "{module_path}::{name}"),
            Type::Opaque => f.write_str("Opaque<_>"),
            Type::Custom { ts_type, .. } => f.write_str(ts_type),
        }
    }
}
