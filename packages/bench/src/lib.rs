// benchmarks

use deno_bindgen2::*;

#[deno_bindgen]
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use deno_bindgen2_rust_ir::Marker;
    use proc_macro2::TokenStream;
    use quote::quote;

    use super::*;

    // we measure proc-macro processing performance here
    // TODO: Criterion
    /*
    #[bench]
    fn bench_add(b: &mut Bencher) {
        let input: TokenStream = quote! {
            pub fn add(left: u64, right: u64) -> u64 {
                left + right
            }
        };

        b.iter(|| {
            Marker::deno_bindgen(input.clone());
        });
    }
    */
}
