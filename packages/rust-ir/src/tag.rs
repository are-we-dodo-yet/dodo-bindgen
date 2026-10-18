pub const SCHEMA_VERSION: u8 = 1;

pub const JS_STRING_FREE_SYMBOL: &str = "__dodo_js_string_free";

pub mod kind {
    pub const FN: u8 = 1;
    pub const METHOD: u8 = 2;
    pub const CLASS: u8 = 3;
    pub const TS: u8 = 4;
}

pub mod receiver {
    pub const STATIC: u8 = 0;
    pub const REF: u8 = 1;
    pub const REF_MUT: u8 = 2;
    pub const OWNED: u8 = 3;
}

pub mod flag {
    pub const NON_BLOCKING: u8 = 1;
}

pub mod ty {
    pub const VOID: u8 = 0;
    pub const U8: u8 = 1;
    pub const U16: u8 = 2;
    pub const U32: u8 = 3;
    pub const U64: u8 = 4;
    pub const USIZE: u8 = 5;
    pub const I8: u8 = 6;
    pub const I16: u8 = 7;
    pub const I32: u8 = 8;
    pub const I64: u8 = 9;
    pub const ISIZE: u8 = 10;
    pub const F32: u8 = 11;
    pub const F64: u8 = 12;
    pub const BOOL: u8 = 13;
    pub const CHAR: u8 = 14;
    pub const STR: u8 = 15;
    pub const STRING: u8 = 16;
    pub const VEC: u8 = 17;
    pub const SLICE: u8 = 18;
    pub const BOX: u8 = 19;
    pub const REF: u8 = 20;
    pub const REF_MUT: u8 = 21;
    pub const PTR: u8 = 22;
    pub const PTR_MUT: u8 = 23;
    pub const FN_PTR: u8 = 24;
    pub const TUPLE: u8 = 25;
    pub const ARRAY: u8 = 26;
    pub const OBJECT: u8 = 27;
    pub const OPAQUE: u8 = 28;
    pub const JS_STRING: u8 = 29;
}

pub mod abi {
    pub const VOID: u8 = 0;
    pub const U8: u8 = 1;
    pub const U16: u8 = 2;
    pub const U32: u8 = 3;
    pub const U64: u8 = 4;
    pub const USIZE: u8 = 5;
    pub const I8: u8 = 6;
    pub const I16: u8 = 7;
    pub const I32: u8 = 8;
    pub const I64: u8 = 9;
    pub const ISIZE: u8 = 10;
    pub const F32: u8 = 11;
    pub const F64: u8 = 12;
    pub const BOOL: u8 = 13;
    pub const POINTER: u8 = 14;
    pub const BUFFER: u8 = 15;
    pub const FUNCTION: u8 = 16;
}
