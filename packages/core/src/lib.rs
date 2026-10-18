extern crate self as dodo_bindgen;

mod convert;
mod js_string;
mod rust_string;

pub use convert::{AbiType, Describe, Lift, Lower, Opaque};
pub use dodo_bindgen_macros::dodo_bindgen;
pub use js_string::{JsBuffer, JsStr, JsString, RawJsString};

#[doc(hidden)]
pub mod __private {
    pub use crate::convert::{lift_handle, lower_handle};
    pub use crate::{AbiType, Describe, Lift, Lower};
    pub use dodo_bindgen_rust_ir::{MetaBuf, tag};

    pub const fn assert_describe<T: ?Sized + Describe>() {}
}
