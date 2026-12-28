use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::tag;
use crate::{
    Abi, Arg, HelperSymbol, Item, ItemClass, ItemFn, ItemHelper, ItemMethod, ItemTs, Receiver,
    Type, TypeNumeric,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    UnexpectedEof,
    SchemaVersion(u8),
    UnknownTag { what: &'static str, tag: u8 },
    InvalidUtf8,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::UnexpectedEof => write!(f, "unexpected end of metadata"),
            DecodeError::SchemaVersion(version) => write!(
                f,
                "metadata schema version {version} does not match expected version {}; make sure the `dodo-bindgen` crate and CLI versions match",
                tag::SCHEMA_VERSION
            ),
            DecodeError::UnknownTag { what, tag } => write!(f, "unknown {what} tag {tag}"),
            DecodeError::InvalidUtf8 => write!(f, "metadata string is not valid utf-8"),
        }
    }
}

impl core::error::Error for DecodeError {}

struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    fn u8(&mut self) -> Result<u8, DecodeError> {
        let (&first, rest) = self.bytes.split_first().ok_or(DecodeError::UnexpectedEof)?;
        self.bytes = rest;
        Ok(first)
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], DecodeError> {
        if self.bytes.len() < len {
            return Err(DecodeError::UnexpectedEof);
        }
        let (head, rest) = self.bytes.split_at(len);
        self.bytes = rest;
        Ok(head)
    }

    fn u16(&mut self) -> Result<u16, DecodeError> {
        let bytes = self.take(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn u32(&mut self) -> Result<u32, DecodeError> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn str(&mut self) -> Result<String, DecodeError> {
        let len = self.u16()? as usize;
        let bytes = self.take(len)?;
        core::str::from_utf8(bytes)
            .map(String::from)
            .map_err(|_| DecodeError::InvalidUtf8)
    }

    fn numeric(tag: u8) -> Option<TypeNumeric> {
        Some(match tag {
            tag::ty::U8 => TypeNumeric::U8,
            tag::ty::U16 => TypeNumeric::U16,
            tag::ty::U32 => TypeNumeric::U32,
            tag::ty::U64 => TypeNumeric::U64,
            tag::ty::USIZE => TypeNumeric::Usize,
            tag::ty::I8 => TypeNumeric::I8,
            tag::ty::I16 => TypeNumeric::I16,
            tag::ty::I32 => TypeNumeric::I32,
            tag::ty::I64 => TypeNumeric::I64,
            tag::ty::ISIZE => TypeNumeric::Isize,
            tag::ty::F32 => TypeNumeric::F32,
            tag::ty::F64 => TypeNumeric::F64,
            _ => return None,
        })
    }

    fn ty(&mut self) -> Result<Type, DecodeError> {
        let tag = self.u8()?;
        if let Some(numeric) = Self::numeric(tag) {
            return Ok(Type::Numeric(numeric));
        }
        Ok(match tag {
            tag::ty::VOID => Type::Void,
            tag::ty::BOOL => Type::Bool,
            tag::ty::STR => Type::Str,
            tag::ty::STRING => Type::String,
            tag::ty::VEC => Type::Vec(Box::new(self.ty()?)),
            tag::ty::SLICE => Type::Slice(Box::new(self.ty()?)),
            tag::ty::BOX => Type::Box(Box::new(self.ty()?)),
            tag::ty::REF => Type::Ref(Box::new(self.ty()?)),
            tag::ty::REF_MUT => Type::RefMut(Box::new(self.ty()?)),
            tag::ty::PTR => Type::Ptr(Box::new(self.ty()?)),
            tag::ty::PTR_MUT => Type::PtrMut(Box::new(self.ty()?)),
            tag::ty::FN_PTR => {
                let inputs = self.types()?;
                let output = Box::new(self.ty()?);
                Type::FnPtr { inputs, output }
            },
            tag::ty::TUPLE => Type::Tuple(self.types()?),
            tag::ty::ARRAY => {
                let len = self.u32()?;
                let elem = Box::new(self.ty()?);
                Type::Array { elem, len }
            },
            tag::ty::OBJECT => {
                let module_path = self.str()?;
                let name = self.str()?;
                Type::Object { module_path, name }
            },
            tag::ty::OPAQUE => Type::Opaque,
            tag::ty::CUSTOM => Type::Custom {
                ts_type: self.str()?,
                to_rust: self.str()?,
                from_rust: self.str()?,
                helper: self.str()?,
            },
            tag => return Err(DecodeError::UnknownTag { what: "type", tag }),
        })
    }

    fn types(&mut self) -> Result<Vec<Type>, DecodeError> {
        let len = self.u8()?;
        (0..len).map(|_| self.ty()).collect()
    }

    fn abi(&mut self) -> Result<Abi, DecodeError> {
        let tag = self.u8()?;
        Ok(match tag {
            tag::abi::VOID => Abi::Void,
            tag::abi::U8 => Abi::U8,
            tag::abi::U16 => Abi::U16,
            tag::abi::U32 => Abi::U32,
            tag::abi::U64 => Abi::U64,
            tag::abi::USIZE => Abi::Usize,
            tag::abi::I8 => Abi::I8,
            tag::abi::I16 => Abi::I16,
            tag::abi::I32 => Abi::I32,
            tag::abi::I64 => Abi::I64,
            tag::abi::ISIZE => Abi::Isize,
            tag::abi::F32 => Abi::F32,
            tag::abi::F64 => Abi::F64,
            tag::abi::BOOL => Abi::Bool,
            tag::abi::POINTER => Abi::Pointer,
            tag::abi::BUFFER => Abi::Buffer,
            tag::abi::FUNCTION => Abi::Function,
            tag => return Err(DecodeError::UnknownTag { what: "abi", tag }),
        })
    }

    fn receiver(&mut self) -> Result<Receiver, DecodeError> {
        let tag = self.u8()?;
        Ok(match tag {
            tag::receiver::STATIC => Receiver::Static,
            tag::receiver::REF => Receiver::Ref,
            tag::receiver::REF_MUT => Receiver::RefMut,
            tag::receiver::OWNED => Receiver::Owned,
            tag => {
                return Err(DecodeError::UnknownTag {
                    what: "receiver",
                    tag,
                });
            },
        })
    }

    fn func(&mut self) -> Result<ItemFn, DecodeError> {
        let name = self.str()?;
        let symbol = self.str()?;
        let link_name = self.str()?;
        let doc = self.str()?;
        let flags = self.u8()?;
        let argc = self.u8()?;
        let inputs = (0..argc)
            .map(|_| {
                Ok(Arg {
                    name: self.str()?,
                    ty: self.ty()?,
                    abi: self.abi()?,
                })
            })
            .collect::<Result<_, _>>()?;
        let output = self.ty()?;
        let output_abi = self.abi()?;
        Ok(ItemFn {
            name,
            symbol,
            link_name,
            doc,
            non_blocking: flags & tag::flag::NON_BLOCKING != 0,
            inputs,
            output,
            output_abi,
        })
    }

    fn item(&mut self) -> Result<Item, DecodeError> {
        let version = self.u8()?;
        if version != tag::SCHEMA_VERSION {
            return Err(DecodeError::SchemaVersion(version));
        }
        let kind = self.u8()?;
        Ok(match kind {
            tag::kind::FN => Item::Fn(self.func()?),
            tag::kind::METHOD => {
                let class = self.str()?;
                let receiver = self.receiver()?;
                let func = self.func()?;
                Item::Method(ItemMethod {
                    class,
                    receiver,
                    func,
                })
            },
            tag::kind::CLASS => Item::Class(ItemClass {
                module_path: self.str()?,
                name: self.str()?,
                drop_symbol: self.str()?,
                drop_link_name: self.str()?,
                doc: self.str()?,
                ty: self.ty()?,
            }),
            tag::kind::TS => Item::Ts(ItemTs {
                class: self.str()?,
                code: self.str()?,
            }),
            tag::kind::HELPER => {
                let id = self.str()?;
                let runtime = self.u8()? & tag::flag::RUNTIME != 0;
                let code = self.str()?;
                let count = self.u8()?;
                let symbols = (0..count)
                    .map(|_| {
                        let name = self.str()?;
                        let link_name = self.str()?;
                        let argc = self.u8()?;
                        let inputs = (0..argc).map(|_| self.abi()).collect::<Result<_, _>>()?;
                        let output = self.abi()?;
                        Ok(HelperSymbol {
                            name,
                            link_name,
                            inputs,
                            output,
                        })
                    })
                    .collect::<Result<_, _>>()?;
                Item::Helper(ItemHelper {
                    id,
                    runtime,
                    code,
                    symbols,
                })
            },
            tag => {
                return Err(DecodeError::UnknownTag {
                    what: "item kind",
                    tag,
                });
            },
        })
    }
}

impl Item {
    pub fn decode(bytes: &[u8]) -> Result<Item, DecodeError> {
        Reader { bytes }.item()
    }
}
