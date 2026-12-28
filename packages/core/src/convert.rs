use dodo_bindgen_rust_ir::{MetaBuf, tag};

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot cross the dodo-bindgen FFI boundary",
    label = "unsupported type",
    note = "annotate the type definition with `#[dodo_bindgen]`, or wrap it in `dodo_bindgen::Opaque`"
)]
pub trait Describe {
    const META: MetaBuf;
}

pub trait AbiType {
    const ABI: u8;
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be passed from JavaScript to Rust",
    label = "unsupported parameter type"
)]
pub trait Lift: Describe + Sized {
    type Abi: AbiType;

    #[allow(clippy::missing_safety_doc)]
    unsafe fn lift(abi: Self::Abi) -> Self;
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be returned from Rust to JavaScript",
    label = "unsupported return type"
)]
pub trait Lower: Describe + Sized {
    type Abi: AbiType;

    fn lower(self) -> Self::Abi;
}

pub const fn custom(ts_type: &str, to_rust: &str, from_rust: &str, helper: &str) -> MetaBuf {
    MetaBuf::new()
        .u8(tag::ty::CUSTOM)
        .str(ts_type)
        .str(to_rust)
        .str(from_rust)
        .str(helper)
}

pub struct Opaque<T>(pub T);

#[allow(clippy::missing_safety_doc)]
pub unsafe fn lift_handle<T>(ptr: *mut T) -> T {
    *unsafe { Box::from_raw(ptr) }
}

pub fn lower_handle<T>(value: T) -> *mut T {
    Box::into_raw(Box::new(value))
}

macro_rules! primitive {
    ($($ty:ty => $ty_tag:ident, $abi_tag:ident;)*) => {$(
        impl Describe for $ty {
            const META: MetaBuf = MetaBuf::new().u8(tag::ty::$ty_tag);
        }
        impl AbiType for $ty {
            const ABI: u8 = tag::abi::$abi_tag;
        }
        impl Lift for $ty {
            type Abi = $ty;
            unsafe fn lift(abi: $ty) -> $ty {
                abi
            }
        }
        impl Lower for $ty {
            type Abi = $ty;
            fn lower(self) -> $ty {
                self
            }
        }
    )*};
}

primitive! {
    () => VOID, VOID;
    u8 => U8, U8;
    u16 => U16, U16;
    u32 => U32, U32;
    u64 => U64, U64;
    usize => USIZE, USIZE;
    i8 => I8, I8;
    i16 => I16, I16;
    i32 => I32, I32;
    i64 => I64, I64;
    isize => ISIZE, ISIZE;
    f32 => F32, F32;
    f64 => F64, F64;
    bool => BOOL, BOOL;
}

impl Describe for char {
    // TODO: Assert that there is exactly one codepoint
    const META: MetaBuf = custom(
        "string",
        "{}.codePointAt(0)!",
        "String.fromCodePoint({})",
        "",
    );
}

impl Lift for char {
    type Abi = u32;
    unsafe fn lift(abi: u32) -> char {
        char::from_u32(abi).expect("invalid unicode scalar value passed as `char`")
    }
}

impl Lower for char {
    type Abi = u32;
    fn lower(self) -> u32 {
        self as u32
    }
}

impl Describe for str {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::STR);
}

impl<T: Describe> Describe for [T] {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::SLICE).concat(T::META);
}

impl<T> AbiType for *const T {
    const ABI: u8 = tag::abi::POINTER;
}

impl<T> AbiType for *mut T {
    const ABI: u8 = tag::abi::POINTER;
}

impl<T: ?Sized + Describe> Describe for *const T {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::PTR).concat(T::META);
}

impl<T: ?Sized + Describe> Describe for *mut T {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::PTR_MUT).concat(T::META);
}

impl<T: Describe> Lift for *const T {
    type Abi = *const T;
    unsafe fn lift(abi: *const T) -> *const T {
        abi
    }
}

impl<T: Describe> Lower for *const T {
    type Abi = *const T;
    fn lower(self) -> *const T {
        self
    }
}

impl<T: Describe> Lift for *mut T {
    type Abi = *mut T;
    unsafe fn lift(abi: *mut T) -> *mut T {
        abi
    }
}

impl<T: Describe> Lower for *mut T {
    type Abi = *mut T;
    fn lower(self) -> *mut T {
        self
    }
}

impl<T: ?Sized + Describe> Describe for &T {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::REF).concat(T::META);
}

impl<T: ?Sized + Describe> Describe for &mut T {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::REF_MUT).concat(T::META);
}

impl<'a, T: Describe> Lift for &'a T {
    type Abi = *const T;
    unsafe fn lift(abi: *const T) -> &'a T {
        unsafe { &*abi }
    }
}

impl<T: Describe> Lower for &T {
    type Abi = *const T;
    fn lower(self) -> *const T {
        self
    }
}

impl<'a, T: Describe> Lift for &'a mut T {
    type Abi = *mut T;
    unsafe fn lift(abi: *mut T) -> &'a mut T {
        unsafe { &mut *abi }
    }
}

impl<T: Describe> Lower for &mut T {
    type Abi = *mut T;
    fn lower(self) -> *mut T {
        self
    }
}

macro_rules! fat_ref {
    ($($ty:ty $(, $param:ident)?;)*) => {$(
        impl<'a $(, $param: Describe)?> Lift for $ty {
            type Abi = *mut $ty;
            unsafe fn lift(abi: *mut $ty) -> $ty {
                unsafe { lift_handle(abi) }
            }
        }
        impl<'a $(, $param: Describe)?> Lower for $ty {
            type Abi = *mut $ty;
            fn lower(self) -> *mut $ty {
                lower_handle(self)
            }
        }
    )*};
}

fat_ref! {
    &'a str;
    &'a mut str;
    &'a [T], T;
    &'a mut [T], T;
}

impl<T: Describe> Describe for Box<T> {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::BOX).concat(T::META);
}

impl<T: Describe> Lift for Box<T> {
    type Abi = *mut T;
    unsafe fn lift(abi: *mut T) -> Box<T> {
        unsafe { Box::from_raw(abi) }
    }
}

impl<T: Describe> Lower for Box<T> {
    type Abi = *mut T;
    fn lower(self) -> *mut T {
        Box::into_raw(self)
    }
}

macro_rules! handle {
    ($ty:ty $(, $param:ident)* $(; const $n:ident)?) => {
        impl<$($param: Describe,)* $(const $n: usize)?> Lift for $ty {
            type Abi = *mut $ty;
            unsafe fn lift(abi: *mut $ty) -> $ty {
                unsafe { lift_handle(abi) }
            }
        }
        impl<$($param: Describe,)* $(const $n: usize)?> Lower for $ty {
            type Abi = *mut $ty;
            fn lower(self) -> *mut $ty {
                lower_handle(self)
            }
        }
    };
}

impl Describe for String {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::STRING);
}
handle!(String);

impl<T: Describe> Describe for Vec<T> {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::VEC).concat(T::META);
}
handle!(Vec<T>, T);

impl<T: Describe, const N: usize> Describe for [T; N] {
    const META: MetaBuf = MetaBuf::new()
        .u8(tag::ty::ARRAY)
        .u32(N as u32)
        .concat(T::META);
}
handle!([T; N], T; const N);

impl<T> Describe for Opaque<T> {
    const META: MetaBuf = MetaBuf::new().u8(tag::ty::OPAQUE);
}

impl<T> Lift for Opaque<T> {
    type Abi = *mut Opaque<T>;
    unsafe fn lift(abi: *mut Opaque<T>) -> Opaque<T> {
        unsafe { lift_handle(abi) }
    }
}

impl<T> Lower for Opaque<T> {
    type Abi = *mut Opaque<T>;
    fn lower(self) -> *mut Opaque<T> {
        lower_handle(self)
    }
}

macro_rules! tuple {
    ($len:literal: $($param:ident)+) => {
        impl<$($param: Describe),+> Describe for ($($param,)+) {
            const META: MetaBuf = MetaBuf::new()
                .u8(tag::ty::TUPLE)
                .u8($len)
                $(.concat($param::META))+;
        }
        handle!(($($param,)+), $($param),+);
    };
}

tuple!(1: A);
tuple!(2: A B);
tuple!(3: A B C);
tuple!(4: A B C D);
tuple!(5: A B C D E);
tuple!(6: A B C D E F);
tuple!(7: A B C D E F G);
tuple!(8: A B C D E F G H);

macro_rules! fn_ptr {
    ($len:literal: $($param:ident)*) => {
        impl<R: Describe $(, $param: Describe)*> Describe for extern "C" fn($($param),*) -> R {
            const META: MetaBuf = MetaBuf::new()
                .u8(tag::ty::FN_PTR)
                .u8($len)
                $(.concat($param::META))*
                .concat(R::META);
        }
        impl<R $(, $param)*> AbiType for extern "C" fn($($param),*) -> R {
            const ABI: u8 = tag::abi::FUNCTION;
        }
        impl<R: Describe $(, $param: Describe)*> Lift for extern "C" fn($($param),*) -> R {
            type Abi = Self;
            unsafe fn lift(abi: Self) -> Self {
                abi
            }
        }
        impl<R: Describe $(, $param: Describe)*> Lower for extern "C" fn($($param),*) -> R {
            type Abi = Self;
            fn lower(self) -> Self {
                self
            }
        }
    };
}

fn_ptr!(0:);
fn_ptr!(1: A);
fn_ptr!(2: A B);
fn_ptr!(3: A B C);
fn_ptr!(4: A B C D);
fn_ptr!(5: A B C D E);
fn_ptr!(6: A B C D E F);

#[cfg(test)]
mod tests {
    use super::*;
    use dodo_bindgen_rust_ir::{Abi, Item, Type, TypeNumeric};

    fn ty_of<T: ?Sized + Describe>() -> Type {
        let meta = MetaBuf::new()
            .u8(tag::SCHEMA_VERSION)
            .u8(tag::kind::FN)
            .str("")
            .str("")
            .str("")
            .str("")
            .u8(0)
            .u8(0)
            .concat(T::META)
            .u8(tag::abi::VOID);
        match Item::decode(meta.as_bytes()).unwrap() {
            Item::Fn(func) => func.output,
            item => panic!("unexpected {item:?}"),
        }
    }

    fn abi_of<T: AbiType>() -> u8 {
        T::ABI
    }

    type Alias = Vec<Pair>;
    type Pair = (u32, std::string::String);

    #[test]
    fn describes_through_aliases() {
        assert_eq!(
            ty_of::<Alias>(),
            Type::Vec(Box::new(Type::Tuple(vec![
                Type::Numeric(TypeNumeric::U32),
                Type::String
            ])))
        );
    }

    #[test]
    fn describes_refs_and_fn_ptrs() {
        assert_eq!(ty_of::<&str>(), Type::Ref(Box::new(Type::Str)));
        assert_eq!(
            ty_of::<&mut [u8]>(),
            Type::RefMut(Box::new(Type::Slice(Box::new(Type::Numeric(
                TypeNumeric::U8
            )))))
        );
        assert_eq!(
            ty_of::<extern "C" fn(u8) -> u8>(),
            Type::FnPtr {
                inputs: vec![Type::Numeric(TypeNumeric::U8)],
                output: Box::new(Type::Numeric(TypeNumeric::U8)),
            }
        );
        assert_eq!(
            ty_of::<[u8; 8]>(),
            Type::Array {
                elem: Box::new(Type::Numeric(TypeNumeric::U8)),
                len: 8
            }
        );
    }

    fn custom_type(ts_type: &str, to_rust: &str, from_rust: &str, helper: &str) -> Type {
        Type::Custom {
            ts_type: ts_type.to_string(),
            to_rust: to_rust.to_string(),
            from_rust: from_rust.to_string(),
            helper: helper.to_string(),
        }
    }

    #[test]
    fn describes_custom_types() {
        assert_eq!(
            ty_of::<char>(),
            custom_type(
                "string",
                "{}.codePointAt(0)!",
                "String.fromCodePoint({})",
                ""
            )
        );
        assert_eq!(
            ty_of::<crate::JsString>(),
            custom_type(
                "string",
                "__dodo_encode_str({})",
                "__dodo_decode_str({})",
                "js_string"
            )
        );
        assert_eq!(
            ty_of::<crate::JsVec<f64>>(),
            custom_type(
                "Float64Array<ArrayBuffer>",
                "__dodo_view({})",
                "__dodo_decode_vec({}, Float64Array)",
                "js_array"
            )
        );
    }

    #[test]
    fn abi_tags() {
        assert_eq!(abi_of::<<char as Lift>::Abi>(), tag::abi::U32);
        assert_eq!(abi_of::<<&str as Lift>::Abi>(), tag::abi::POINTER);
        assert_eq!(abi_of::<<String as Lower>::Abi>(), tag::abi::POINTER);
        assert_eq!(abi_of::<<() as Lower>::Abi>(), tag::abi::VOID);
        assert_eq!(
            abi_of::<<extern "C" fn() as Lift>::Abi>(),
            tag::abi::FUNCTION
        );
        let _ = Abi::Pointer;
    }

    #[test]
    fn handles_roundtrip() {
        let ptr = Lower::lower(String::from("hello"));
        let back: String = unsafe { Lift::lift(ptr) };
        assert_eq!(back, "hello");

        let ptr = Lower::lower("borrowed");
        let back: &str = unsafe { Lift::lift(ptr) };
        assert_eq!(back, "borrowed");
    }
}
