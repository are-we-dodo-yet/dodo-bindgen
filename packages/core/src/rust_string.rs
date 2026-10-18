#![allow(non_snake_case)]

use crate::convert::{lift_handle, lower_handle};

fn str_from_raw<'a>(ptr: *const u8, len: usize) -> &'a str {
    std::str::from_utf8(unsafe { std::slice::from_raw_parts(ptr, len) })
        .expect("string must be utf-8")
}

#[unsafe(no_mangle)]
extern "C" fn __RustString__new() -> *mut String {
    lower_handle(String::new())
}

#[unsafe(no_mangle)]
extern "C" fn __RustString__from(ptr: *const u8, len: usize) -> *mut String {
    lower_handle(str_from_raw(ptr, len).to_owned())
}

#[unsafe(no_mangle)]
extern "C" fn __RustString__into_ptr(string: *const String) -> *const u8 {
    unsafe { &*string }.as_ptr()
}

#[unsafe(no_mangle)]
extern "C" fn __RustString__into_len(string: *const String) -> usize {
    unsafe { &*string }.len()
}

#[unsafe(no_mangle)]
extern "C" fn __RustString__push(string: *mut String, ptr: *const u8, len: usize) {
    unsafe { &mut *string }.push_str(str_from_raw(ptr, len));
}

#[unsafe(no_mangle)]
extern "C" fn __RustString__drop(string: *mut String) {
    drop(unsafe { lift_handle(string) });
}
