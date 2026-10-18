use std::ops::{Deref, DerefMut};

use dodo_bindgen_rust_ir::{MetaBuf, tag};

use crate::js_buffer::{__dodo_js_free, JsBuffer, RawJsVec};
use crate::{Describe, Lift, Lower, typescript};

typescript! {
    id = js_array,
    code = include_str!("js_array.ts"),
    fn __dodo_js_free(raw: *mut RawJsVec),
}

mod sealed {
    pub trait Sealed {}
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` has no JavaScript typed array equivalent",
    note = "supported element types are u8, i8, u16, i16, u32, i32, u64, i64, f32 and f64"
)]
pub trait JsElement: Copy + sealed::Sealed {
    const TS: &'static str;
}

macro_rules! element {
    ($($ty:ty => $ts:literal),*) => {$(
        impl sealed::Sealed for $ty {}
        impl JsElement for $ty {
            const TS: &'static str = $ts;
        }
    )*};
}

element!(
    u8 => "Uint8Array",
    i8 => "Int8Array",
    u16 => "Uint16Array",
    i16 => "Int16Array",
    u32 => "Uint32Array",
    i32 => "Int32Array",
    u64 => "BigUint64Array",
    i64 => "BigInt64Array",
    f32 => "Float32Array",
    f64 => "Float64Array"
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JsSlice<'a, T: JsElement>(pub &'a [T]);

#[derive(Debug, PartialEq)]
pub struct JsSliceMut<'a, T: JsElement>(pub &'a mut [T]);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JsVec<T: JsElement>(pub Vec<T>);

impl<T: JsElement> Deref for JsSlice<'_, T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.0
    }
}

impl<T: JsElement> Deref for JsSliceMut<'_, T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.0
    }
}

impl<T: JsElement> DerefMut for JsSliceMut<'_, T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.0
    }
}

impl<T: JsElement> Deref for JsVec<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> {
        &self.0
    }
}

impl<T: JsElement> DerefMut for JsVec<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        &mut self.0
    }
}

impl<T: JsElement> From<Vec<T>> for JsVec<T> {
    fn from(value: Vec<T>) -> Self {
        JsVec(value)
    }
}

impl<T: JsElement> From<&[T]> for JsVec<T> {
    fn from(value: &[T]) -> Self {
        JsVec(value.to_vec())
    }
}

impl<T: JsElement> From<JsVec<T>> for Vec<T> {
    fn from(value: JsVec<T>) -> Self {
        value.0
    }
}

impl<T: JsElement> FromIterator<T> for JsVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        JsVec(iter.into_iter().collect())
    }
}

const fn array_meta(ts_type: &str) -> MetaBuf {
    MetaBuf::new()
        .u8(tag::ty::CUSTOM)
        .strs(&[ts_type, "<ArrayBuffer>"])
        .str("__dodo_view({})")
        .strs(&["__dodo_decode_vec({}, ", ts_type, ")"])
        .str("js_array")
}

impl<T: JsElement> Describe for JsSlice<'_, T> {
    const META: MetaBuf = array_meta(T::TS);
}

impl<T: JsElement> Describe for JsSliceMut<'_, T> {
    const META: MetaBuf = array_meta(T::TS);
}

impl<T: JsElement> Describe for JsVec<T> {
    const META: MetaBuf = array_meta(T::TS);
}

unsafe fn read_view<T>(buffer: JsBuffer) -> (*mut T, usize) {
    let [ptr, len] = unsafe { buffer.0.cast::<[u64; 2]>().read_unaligned() };
    if len == 0 {
        (std::ptr::NonNull::dangling().as_ptr(), 0)
    } else {
        (
            std::ptr::with_exposed_provenance_mut(ptr as usize),
            len as usize,
        )
    }
}

impl<'a, T: JsElement> Lift for JsSlice<'a, T> {
    type Abi = JsBuffer;
    unsafe fn lift(abi: JsBuffer) -> JsSlice<'a, T> {
        let (ptr, len) = unsafe { read_view::<T>(abi) };
        JsSlice(unsafe { std::slice::from_raw_parts(ptr, len) })
    }
}

impl<'a, T: JsElement> Lift for JsSliceMut<'a, T> {
    type Abi = JsBuffer;
    unsafe fn lift(abi: JsBuffer) -> JsSliceMut<'a, T> {
        let (ptr, len) = unsafe { read_view::<T>(abi) };
        JsSliceMut(unsafe { std::slice::from_raw_parts_mut(ptr, len) })
    }
}

impl<T: JsElement> Lift for JsVec<T> {
    type Abi = JsBuffer;
    unsafe fn lift(abi: JsBuffer) -> JsVec<T> {
        let slice: JsSlice<T> = unsafe { Lift::lift(abi) };
        JsVec(slice.0.to_vec())
    }
}

impl<T: JsElement> Lower for JsVec<T> {
    type Abi = *mut RawJsVec;
    fn lower(self) -> *mut RawJsVec {
        RawJsVec::new(self.0)
    }
}

impl<T: JsElement> Lower for JsSlice<'_, T> {
    type Abi = *mut RawJsVec;
    fn lower(self) -> *mut RawJsVec {
        RawJsVec::new(self.0.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header<T>(data: *const T, len: usize) -> [u64; 2] {
        [data.expose_provenance() as u64, len as u64]
    }

    #[test]
    fn lifts_views() {
        let mut data = [1u16, 2, 3];
        let head = header(data.as_mut_ptr(), data.len());
        let mut slice: JsSliceMut<u16> = unsafe { Lift::lift(JsBuffer(head.as_ptr().cast())) };
        slice[1] = 20;
        assert_eq!(data, [1, 20, 3]);

        let head = header(data.as_ptr(), data.len());
        let owned: JsVec<u16> = unsafe { Lift::lift(JsBuffer(head.as_ptr().cast())) };
        assert_eq!(owned.0, vec![1, 20, 3]);
    }

    #[test]
    fn lifts_empty_view_from_null() {
        let head = [0u64, 0];
        let slice: JsSlice<f64> = unsafe { Lift::lift(JsBuffer(head.as_ptr().cast())) };
        assert!(slice.is_empty());
    }
}
