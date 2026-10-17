#![allow(unused_imports)]

pub use dodo_bindgen_macros::*;
pub use dodo_bindgen_utils::*;

/// Trait to let the tool identify a user-defined type/struct.
/// Used by the macro to auto-generate a drop implementation for a struct
/// When overriding this trait, make sure to provide a drop implementation
pub trait DenoBindgen {}

#[unsafe(no_mangle)]
pub static DENO_BINDGEN_PKG_VERSION: &str = env!("CARGO_PKG_VERSION");

#[unsafe(no_mangle)]
pub static DENO_BINDGEN_PKG_NAME: &str = env!("CARGO_PKG_NAME");

/// Should be called from build.rs
pub fn build() {
	println!("cargo::rustc-check-cfg=cfg(dodo_bindgen)")
}
