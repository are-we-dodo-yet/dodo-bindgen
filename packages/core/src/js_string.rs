use std::fmt;
use std::ops::Deref;

use dodo_bindgen_rust_ir::MetaBuf;

use crate::js_buffer::{__dodo_js_free, JsBuffer, RawJsVec};
use crate::{Describe, Lift, Lower, custom, typescript};

typescript! {
    id = js_string,
    code = include_str!("js_string.ts"),
    fn __dodo_js_free(raw: *mut RawJsVec),
}

const JS_STRING: MetaBuf = custom(
    "string",
    "__dodo_encode_str({})",
    "__dodo_decode_str({})",
    "js_string",
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct JsStr<'a>(pub &'a str);

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct JsString(pub String);

impl Deref for JsStr<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        self.0
    }
}

impl Deref for JsString {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for JsStr<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl fmt::Display for JsString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for JsString {
    fn from(value: String) -> Self {
        JsString(value)
    }
}

impl From<&str> for JsString {
    fn from(value: &str) -> Self {
        JsString(value.to_owned())
    }
}

impl From<JsStr<'_>> for JsString {
    fn from(value: JsStr<'_>) -> Self {
        JsString(value.0.to_owned())
    }
}

impl From<JsString> for String {
    fn from(value: JsString) -> Self {
        value.0
    }
}

impl Describe for JsStr<'_> {
    const META: MetaBuf = JS_STRING;
}

impl Describe for JsString {
    const META: MetaBuf = JS_STRING;
}

unsafe fn read_buffer<'a>(buffer: JsBuffer) -> &'a str {
    let header = unsafe { buffer.0.cast::<[u8; 8]>().read_unaligned() };
    let len = u64::from_le_bytes(header) as usize;
    let bytes = unsafe { std::slice::from_raw_parts(buffer.0.add(8), len) };
    std::str::from_utf8(bytes).expect("JavaScript string buffer is not valid utf-8")
}

impl<'a> Lift for JsStr<'a> {
    type Abi = JsBuffer;
    unsafe fn lift(abi: JsBuffer) -> JsStr<'a> {
        JsStr(unsafe { read_buffer(abi) })
    }
}

impl Lift for JsString {
    type Abi = JsBuffer;
    unsafe fn lift(abi: JsBuffer) -> JsString {
        JsString(unsafe { read_buffer(abi) }.to_owned())
    }
}

impl Lower for JsString {
    type Abi = *mut RawJsVec;
    fn lower(self) -> *mut RawJsVec {
        RawJsVec::new(self.0.into_bytes())
    }
}

impl Lower for JsStr<'_> {
    type Abi = *mut RawJsVec;
    fn lower(self) -> *mut RawJsVec {
        JsString::from(self).lower()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(value: &str) -> Vec<u8> {
        let mut buffer = (value.len() as u64).to_le_bytes().to_vec();
        buffer.extend_from_slice(value.as_bytes());
        buffer
    }

    #[test]
    fn lifts_length_prefixed_buffer() {
        let buffer = encode("hello, \u{1f980}");
        let value: JsStr = unsafe { Lift::lift(JsBuffer(buffer.as_ptr())) };
        assert_eq!(&*value, "hello, \u{1f980}");
        let owned: JsString = unsafe { Lift::lift(JsBuffer(buffer.as_ptr())) };
        assert_eq!(&*owned, "hello, \u{1f980}");
    }
}
