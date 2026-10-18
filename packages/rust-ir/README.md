# dodo-bindgen-rust-ir

Intermediate representation of items exported by `dodo-bindgen`.

The `dodo-bindgen` crate encodes this representation at compile time (through `const fn` evaluation of `MetaBuf`) into `DODO_META_*` statics exported from the user's `cdylib`. The CLI reads those statics back from the built library, decodes them into `Item`s and hands them to the TypeScript code generator.
