extern crate self as dodo_bindgen;

mod convert;
mod js_array;
mod js_buffer;
mod js_string;
mod rust_string;

pub use convert::{AbiType, Describe, Lift, Lower, Opaque, custom};
pub use dodo_bindgen_macros::{dodo_bindgen, typescript};
pub use dodo_bindgen_rust_ir::MetaBuf;
pub use js_array::{JsElement, JsSlice, JsSliceMut, JsVec};
pub use js_buffer::{JsBuffer, RawJsVec};
pub use js_string::{JsStr, JsString};

typescript! {
    id = runtime,
    runtime,
    code = include_str!("lib.ts"),
}

#[doc(hidden)]
pub mod __private {
    pub use crate::convert::{lift_handle, lower_handle};
    pub use crate::{AbiType, Describe, Lift, Lower};
    pub use dodo_bindgen_rust_ir::{MetaBuf, tag};

    pub const fn assert_describe<T: ?Sized + Describe>() {}

    pub const fn assert_non_blocking_ref<T: ?Sized + Sync>() {}
    pub const fn assert_non_blocking_mut<T: ?Sized + Send>() {}
}
