const __dodo_encoder = new TextEncoder();
const __dodo_decoder = new TextDecoder();

function __dodo_encode_str(value: string): Uint8Array<ArrayBuffer> {
    const buffer = new Uint8Array(8 + value.length * 3);
    const { written } = __dodo_encoder.encodeInto(value, buffer.subarray(8));
    new DataView(buffer.buffer).setBigUint64(0, BigInt(written), true);
    return buffer;
}

function __dodo_decode_str(raw: Deno.PointerValue): string {
    const view = new Deno.UnsafePointerView(raw!);
    const len = Number(view.getBigUint64(8));
    const value = len === 0
        ? ""
        : __dodo_decoder.decode(Deno.UnsafePointerView.getArrayBuffer(view.getPointer(0)!, len));
    symbols.__dodo_js_free(raw);
    return value;
}
