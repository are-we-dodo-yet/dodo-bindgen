// benchmarks

#[cfg(test)]
mod tests {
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
