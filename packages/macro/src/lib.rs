use deno_bindgen2_rust_ir::Marker;
use proc_macro2::TokenStream;
use quote::quote;
use syn::Item;

macro_rules! diag_warning {
    ( $span:ident, $( $rest:tt )+ ) => {
        $crate::diagnostic!($span, proc_macro::Level::Warning, $( $rest )*)
    };
}
macro_rules! diagnostic {
    ( $span:ident, $level:expr, $msg:expr ) => {
        proc_macro::Diagnostic::spanned(syn::spanned::Spanned::span(&$span).unwrap(), $level, $msg)
    };

    ( $span:ident, $level:expr, $fmt:expr, $( $args:expr ),+ ) => {
        proc_macro::Diagnostic::spanned(syn::spanned::Spanned::span(&$span).unwrap(), $level, format!($fmt, $( $args ),*)).emit()
    };
}

// TODO: move from doc attributes to inert attributes
// support custom inert attributes rfc
// https://github.com/rust-lang/rust/issues/66079

fn deno_bindgen_i(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let input = TokenStream::from(input);
    let mut item: deno_bindgen2_rust_ir::Item = match syn::parse2(input.clone()) {
        Ok(item) => item,
        Err(err) => return err.to_compile_error().into(),
    };
    item.transform();
    quote! {
        #[cfg_attr(not(deno_bindgen), doc = "deno_bindgen")]
        #input
        #item
    }
    .into()
}

fn non_blocking_i(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let input = TokenStream::from(input);
    quote! {
        #[cfg_attr(not(deno_bindgen), doc = "deno_bindgen_non_blocking")]
        #input
    }
    .into()
}

#[proc_macro_attribute]
pub fn deno_bindgen(
    _attr: proc_macro::TokenStream,
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    deno_bindgen_i(input.into()).into()
}

#[proc_macro_attribute]
pub fn non_blocking(
    _attr: proc_macro::TokenStream,
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    non_blocking_i(input.into()).into()
}
