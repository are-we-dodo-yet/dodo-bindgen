function __dodo_view(view: ArrayBufferView & { readonly length: number }): BigUint64Array<ArrayBuffer> {
    const ptr = view.length === 0
        ? 0n
        : BigInt(Deno.UnsafePointer.value(Deno.UnsafePointer.of(view as ArrayBufferView<ArrayBuffer>)));
    return new BigUint64Array([ptr, BigInt(view.length)]);
}

function __dodo_decode_vec<T extends ArrayBufferView<ArrayBuffer>>(
    raw: Deno.PointerValue,
    ctor: new (length: number) => T,
): T {
    const view = new Deno.UnsafePointerView(raw!);
    const out = new ctor(Number(view.getBigUint64(8)));
    if (out.byteLength > 0) {
        new Deno.UnsafePointerView(view.getPointer(0)!).copyInto(out);
    }
    symbols.__dodo_js_free(raw);
    return out;
}
