# dodo-bindgen

> [!WARNING]
> Work in Progress 🚧 \
> This documentation is currently incomplete, the code here has very poor quality, and awaits refactoring

`dodo-bindgen` is an FFI bindings generator that simplifies writing Rust libraries for Dodo.

It works by providing procedural macros that create wrappers around native Rust functions and make it FFI-safe. This makes writing FFI libraries easier as it deals with boilerplate code generation so you don't have to.

It also provides a CLI tool that generates a TypeScript module and tries to follow the semantics of your code wherever possible.

This project works along with the `dodo-bindgen-utils` library (to be) published on JSR, which contains utilities for interfacing with Rust's data structures in TypeScript.

This project aims to empower TypeScript development by bridging access to Rust's powerful memory-safe ecosystem.

## To use

Add the `dodo-bindgen` crate to your library crate's dependencies (note the spelling and dash `-` separator)

```toml
# Cargo.toml
[dependencies]
dodo-bindgen = "1.0"
```

Import *everything* from `dodo_bindgen` and use the `dodo_bindgen` attribute macro on a function, implement, or struct item in your source code:

```rust
// lib.rs
// TODO: Drop wildcard import
use dodo_bindgen::*;

#[dodo_bindgen]
fn test_1() {
    println!("Hello, world!");
}

#[dodo_bindgen]
fn test_2(string: String) -> String {
    format!("{} to Rust!", string)
}
```

> [!NOTE]
>
> Currently, `dodo-bindgen` only supports a limited set of Rust types that can be idiomatically converted or passed between Rust/Deno contexts. Although eventual support for all possible types is planned.
>
> See the [limitations](docs/limitations.md) documentation for more info

Next, to generate the bindings and TypeScript code, you must install the CLI tool with the command below:

```sh
cargo install dodo-bindgen-cli
```

Then, run this command in your project's package folder (not the workspace folder).

```sh
dodo-bindgen --release
```

This will automatically generate a TypeScript module in `<pkg_root>/dist/<your_module>`, along with another module `rust_type.ts` that contains TypeScript representations of Rust types.

Finally, you can write your TypeScript code and import the functions with the same name/identity from the Rust code.

```ts
// hello_world.ts
import { RustString, test_1, test_2 } from "./dist/libmy_mod.ts";

test_1();

Deno.test("test_string", () => {
    // create a `RustString` instance from a JavaScript string
    // by calling the `from()` static method
    const hello_string = test_2(RustString.from("Hello from Deno"));

    // turn the RustString into a JavaScript string
    // by calling its `into()` method
    console.log(hello_string.into());
})

```

To run:

```bash
deno run --allow-all --unstable-ffi hello_world.ts
```

This should output:

```text
Hello, world!
Hello from Deno to Rust!
```

For additional code generation options, run `dodo-bindgen --help`

### JavaScript strings

`String` values cross the boundary as `RustString` handles. To work with plain JavaScript strings instead, use `JsStr` (borrowed, parameters only) and `JsString` (owned, parameters and return values):

```rust
#[dodo_bindgen]
fn greet(name: JsStr) -> JsString {
    format!("Hello, {name}!").into()
}
```

```ts
greet("Deno"); // "Hello, Deno!"
```

### Extending foreign types

Types from other crates can be exposed as TypeScript classes with a `foreign` impl block. The block is turned into a private extension trait, so the orphan rule does not apply. Concrete instances of generic types work too:

```rust
#[dodo_bindgen(foreign, name = "Bytes")]
impl Vec<u8> {
    fn new() -> Self {
        Vec::new()
    }

    fn len(&self) -> usize {
        self.len()
    }
}
```

Every signature using `Vec<u8>` is then typed as `Bytes` in TypeScript. `RustString` itself is defined this way inside `dodo-bindgen`. Foreign classes that no exported item refers to are left out of the generated module.

### Custom TypeScript

Additional TypeScript class members can be attached to any exported struct, enum or impl block:

```rust
#[dodo_bindgen(ts = "override toString(): string { return this.into(); }")]
```

Every generated class also implements `[Symbol.dispose]`, so instances can be released with `using`.

## Examples

Check out the [test directory](example/) to see some examples

## Performance

This project improves proc macro performance by [as much as 15x](packages/bench/bench_data.md) over `deno_bindgen`, reducing processing time from ~0.30 ms to ~0.02 ms
