use std::mem::ManuallyDrop;

use dodo_bindgen_rust_ir::tag;

use crate::AbiType;

#[repr(transparent)]
pub struct JsBuffer(pub(crate) *const u8);

impl AbiType for JsBuffer {
    const ABI: u8 = tag::abi::BUFFER;
}

#[repr(C)]
pub struct RawJsVec {
    ptr: *mut u8,
    len: usize,
    cap: usize,
    drop: unsafe fn(*mut u8, usize, usize),
}

unsafe fn drop_vec<T>(ptr: *mut u8, len: usize, cap: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr.cast::<T>(), len, cap) });
}

impl RawJsVec {
    pub(crate) fn new<T>(vec: Vec<T>) -> *mut RawJsVec {
        let mut vec = ManuallyDrop::new(vec);
        Box::into_raw(Box::new(RawJsVec {
            ptr: vec.as_mut_ptr().cast(),
            len: vec.len(),
            cap: vec.capacity(),
            drop: drop_vec::<T>,
        }))
    }
}

#[unsafe(no_mangle)]
pub(crate) extern "C" fn __dodo_js_free(raw: *mut RawJsVec) {
    let raw = unsafe { Box::from_raw(raw) };
    unsafe { (raw.drop)(raw.ptr, raw.len, raw.cap) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frees_with_element_layout() {
        let raw = RawJsVec::new(vec![1.5f64, 2.5]);
        let (ptr, len) = unsafe { ((*raw).ptr, (*raw).len) };
        assert_eq!(len, 2);
        assert_eq!(unsafe { *ptr.cast::<f64>().add(1) }, 2.5);
        __dodo_js_free(raw);
    }
}
