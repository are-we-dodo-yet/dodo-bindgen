// deno-fmt-ignore-file
// deno-lint-ignore-file ban-unused-ignore no-unused-vars verbatim-module-syntax

import type {
    RustFnPtr,
    RustPtr,
    RustPtrMut,
    RustRef,
    RustRefMut,
    RustUnsupportedType,
} from "./rust_type.ts";
import {
    RustPrototype,
    __dodo_borrow,
    __dodo_borrow_mut,
    __dodo_borrow_async,
    __dodo_borrow_mut_async,
    __dodo_take_async,
    __dodo_dispose,
    RustBox,
    RustStr,
    RustSlice,
} from "./rust_type.ts";

const __dodo_lib = new URL(
    `./dodo_bindgen_example.${Deno.build.target}.${({ windows: "dll", darwin: "dylib" } as Record<string, string>)[Deno.build.os] ?? "so"}`,
    import.meta.url,
);
export const { symbols } = Deno.dlopen(__dodo_lib, {
    __dodo_dodo_bindgen_RustString_drop: {
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Bytes_drop: {
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_CustomType_drop: {
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Gate_drop: {
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_SomeOtherType_drop: {
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_checksum: {
        parameters: ["buffer"],
        result: "u64",
        nonblocking: true,
    },
    __dodo_dodo_bindgen_example_gate_drops: { parameters: [], result: "u32" },
    __dodo_dodo_bindgen_example_greet: {
        parameters: ["buffer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_negate: {
        parameters: ["buffer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_range: {
        parameters: ["u32"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_scale: {
        parameters: ["buffer", "f32"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_shout: {
        parameters: ["buffer"],
        result: "pointer",
        nonblocking: true,
    },
    __dodo_dodo_bindgen_example_sum: { parameters: ["buffer"], result: "f64" },
    __dodo_dodo_bindgen_example_test_1: { parameters: [], result: "void" },
    __dodo_dodo_bindgen_example_test_2: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_array: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_bool: {
        parameters: ["bool"],
        result: "bool",
    },
    __dodo_dodo_bindgen_example_test_box: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_char: {
        parameters: ["u32"],
        result: "u32",
    },
    __dodo_dodo_bindgen_example_test_empty: { parameters: [], result: "void" },
    __dodo_dodo_bindgen_example_test_fn_ptr: {
        parameters: ["function"],
        result: "function",
    },
    __dodo_dodo_bindgen_example_test_mut: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_numeric: {
        parameters: ["f64"],
        result: "f64",
    },
    __dodo_dodo_bindgen_example_test_path: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_ptr: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_ptr_mut: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_ref: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_slice: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_str: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_string: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_unit: { parameters: [], result: "void" },
    __dodo_dodo_bindgen_example_test_vec: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_RustString_from: {
        parameters: ["buffer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_RustString_into: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_RustString_len: {
        parameters: ["pointer"],
        result: "usize",
    },
    __dodo_dodo_bindgen_RustString_new: { parameters: [], result: "pointer" },
    __dodo_dodo_bindgen_RustString_push: {
        parameters: ["pointer", "buffer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Bytes_len: {
        parameters: ["pointer"],
        result: "usize",
    },
    __dodo_dodo_bindgen_example_Bytes_new: {
        parameters: [],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_Bytes_push: {
        parameters: ["pointer", "u8"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_CustomType_new: {
        parameters: [],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_CustomType_test_mut_self: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_CustomType_test_other_self: {
        parameters: ["pointer", "pointer", "pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_CustomType_test_other_type: {
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_CustomType_test_ref_self: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_CustomType_test_self: {
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_Gate_new: { parameters: [], result: "pointer" },
    __dodo_dodo_bindgen_example_Gate_open: {
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Gate_reset: {
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Gate_reset_async: {
        parameters: ["pointer"],
        result: "void",
        nonblocking: true,
    },
    __dodo_dodo_bindgen_example_Gate_wait: {
        parameters: ["pointer"],
        result: "void",
        nonblocking: true,
    },
    __dodo_js_free: { parameters: ["pointer"], result: "void" },
});

function __dodo_view(view: ArrayBufferView<ArrayBuffer> & { readonly length: number }): BigUint64Array<ArrayBuffer> {
    const ptr = view.length === 0
        ? 0n
        : BigInt(Deno.UnsafePointer.value(Deno.UnsafePointer.of(view)));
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

const __dodo_pinned = new Set<unknown[]>();

export class Bytes extends RustPrototype<Bytes> {
    [Symbol.dispose]() {
        __dodo_dispose(this, symbols.__dodo_dodo_bindgen_example_Bytes_drop);
    }

    len(): bigint {
        using borrow = __dodo_borrow(this);
        const out = symbols.__dodo_dodo_bindgen_example_Bytes_len(borrow.ptr);
        return out! as bigint;
    }

    constructor() {
        super(symbols.__dodo_dodo_bindgen_example_Bytes_new());
    }

    push(arg_0: number) {
        using borrow = __dodo_borrow_mut(this);
        symbols.__dodo_dodo_bindgen_example_Bytes_push(borrow.ptr, arg_0);
    }
}

export class CustomType extends RustPrototype<CustomType> {
    [Symbol.dispose]() {
        __dodo_dispose(this, symbols.__dodo_dodo_bindgen_example_CustomType_drop);
    }

    constructor() {
        super(symbols.__dodo_dodo_bindgen_example_CustomType_new());
    }

    testMutSelf(): RustRefMut<CustomType> {
        using borrow = __dodo_borrow_mut(this);
        const out = symbols.__dodo_dodo_bindgen_example_CustomType_test_mut_self(
            borrow.ptr,
        );
        return out! as RustRefMut<CustomType>;
    }

    testOtherSelf(
        arg_0: CustomType,
        arg_1: RustRefMut<CustomType>,
    ): RustRef<CustomType> {
        using borrow = __dodo_borrow(this);
        const out = symbols.__dodo_dodo_bindgen_example_CustomType_test_other_self(
            borrow.ptr,
            arg_0.take(),
            arg_1,
        );
        return out! as RustRef<CustomType>;
    }

    static testOtherType(arg_0: SomeOtherType) {
        symbols.__dodo_dodo_bindgen_example_CustomType_test_other_type(
            arg_0.take(),
        );
    }

    testRefSelf(): RustRef<CustomType> {
        using borrow = __dodo_borrow(this);
        const out = symbols.__dodo_dodo_bindgen_example_CustomType_test_ref_self(
            borrow.ptr,
        );
        return out! as RustRef<CustomType>;
    }

    testSelf(): CustomType {
        const ptr = this.take();
        const out = symbols.__dodo_dodo_bindgen_example_CustomType_test_self(
            ptr,
        );
        return Reflect.construct(RustPrototype, [out!], CustomType) as CustomType;
    }

    describe(): string { return `CustomType at 0x${Deno.UnsafePointer.value(this.ptr).toString(16)}`; }
}

export class Gate extends RustPrototype<Gate> {
    [Symbol.dispose]() {
        __dodo_dispose(this, symbols.__dodo_dodo_bindgen_example_Gate_drop);
    }

    constructor() {
        super(symbols.__dodo_dodo_bindgen_example_Gate_new());
    }

    open() {
        using borrow = __dodo_borrow(this);
        symbols.__dodo_dodo_bindgen_example_Gate_open(borrow.ptr);
    }

    reset() {
        using borrow = __dodo_borrow_mut(this);
        symbols.__dodo_dodo_bindgen_example_Gate_reset(borrow.ptr);
    }

    async resetAsync(): Promise<void> {
        using borrow = await __dodo_borrow_mut_async(this);
        await symbols.__dodo_dodo_bindgen_example_Gate_reset_async(borrow.ptr);
    }

    async wait(): Promise<void> {
        using borrow = await __dodo_borrow_async(this);
        await symbols.__dodo_dodo_bindgen_example_Gate_wait(borrow.ptr);
    }
}

export class RustString extends RustPrototype<RustString> {
    [Symbol.dispose]() {
        __dodo_dispose(this, symbols.__dodo_dodo_bindgen_RustString_drop);
    }

    static from(arg_0: string): RustString {
        const out = symbols.__dodo_dodo_bindgen_RustString_from(
            __dodo_encode_str(arg_0),
        );
        return Reflect.construct(RustPrototype, [out!], RustString) as RustString;
    }

    into(): string {
        using borrow = __dodo_borrow(this);
        const out = symbols.__dodo_dodo_bindgen_RustString_into(borrow.ptr);
        return __dodo_decode_str(out);
    }

    len(): bigint {
        using borrow = __dodo_borrow(this);
        const out = symbols.__dodo_dodo_bindgen_RustString_len(borrow.ptr);
        return out! as bigint;
    }

    constructor() {
        super(symbols.__dodo_dodo_bindgen_RustString_new());
    }

    push(arg_0: string) {
        using borrow = __dodo_borrow_mut(this);
        symbols.__dodo_dodo_bindgen_RustString_push(
            borrow.ptr,
            __dodo_encode_str(arg_0),
        );
    }

    override toString(): string { return this.into(); }
}

export class SomeOtherType extends RustPrototype<SomeOtherType> {
    [Symbol.dispose]() {
        __dodo_dispose(this, symbols.__dodo_dodo_bindgen_example_SomeOtherType_drop);
    }
}

export async function checksum(
    arg_0: Uint8Array<ArrayBuffer>,
): Promise<bigint> {
    const pin_0 = __dodo_view(arg_0);
    const pinned = [pin_0, arg_0];
    __dodo_pinned.add(pinned);
    try {
        const out = await symbols.__dodo_dodo_bindgen_example_checksum(pin_0);
        return out! as bigint;
    } finally {
        __dodo_pinned.delete(pinned);
    }
}

export function gateDrops(): number {
    const out = symbols.__dodo_dodo_bindgen_example_gate_drops();
    return out! as number;
}

export function greet(arg_0: string): string {
    const out = symbols.__dodo_dodo_bindgen_example_greet(
        __dodo_encode_str(arg_0),
    );
    return __dodo_decode_str(out);
}

export function negate(
    arg_0: BigInt64Array<ArrayBuffer>,
): BigInt64Array<ArrayBuffer> {
    const out = symbols.__dodo_dodo_bindgen_example_negate(__dodo_view(arg_0));
    return __dodo_decode_vec(out, BigInt64Array);
}

export function range(arg_0: number): Uint32Array<ArrayBuffer> {
    const out = symbols.__dodo_dodo_bindgen_example_range(arg_0);
    return __dodo_decode_vec(out, Uint32Array);
}

export function scale(arg_0: Float32Array<ArrayBuffer>, arg_1: number) {
    symbols.__dodo_dodo_bindgen_example_scale(__dodo_view(arg_0), arg_1);
}

export async function shout(arg_0: string): Promise<string> {
    const pin_0 = __dodo_encode_str(arg_0);
    const pinned = [pin_0, arg_0];
    __dodo_pinned.add(pinned);
    try {
        const out = await symbols.__dodo_dodo_bindgen_example_shout(pin_0);
        return __dodo_decode_str(out);
    } finally {
        __dodo_pinned.delete(pinned);
    }
}

export function sum(arg_0: Float64Array<ArrayBuffer>): number {
    const out = symbols.__dodo_dodo_bindgen_example_sum(__dodo_view(arg_0));
    return out! as number;
}

export function test1() {
    symbols.__dodo_dodo_bindgen_example_test_1();
}

export function test2(arg_0: RustString): RustString {
    const out = symbols.__dodo_dodo_bindgen_example_test_2(arg_0.take());
    return Reflect.construct(RustPrototype, [out!], RustString) as RustString;
}

export function testArray(arg_0: RustUnsupportedType): RustUnsupportedType {
    const out = symbols.__dodo_dodo_bindgen_example_test_array(arg_0);
    return out! as RustUnsupportedType;
}

export function testBool(arg_0: boolean): boolean {
    const out = symbols.__dodo_dodo_bindgen_example_test_bool(arg_0);
    return out! as boolean;
}

export function testBox(arg_0: RustBox<number>): RustBox<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_box(arg_0.take());
    return new RustBox<number>(out!) as RustBox<number>;
}

export function testChar(arg_0: string): string {
    const out = symbols.__dodo_dodo_bindgen_example_test_char(
        arg_0.codePointAt(0)!,
    );
    return String.fromCodePoint(out);
}

export function testEmpty() {
    symbols.__dodo_dodo_bindgen_example_test_empty();
}

export function testFnPtr(
    arg_0: RustFnPtr<"extern \"C\" fn(u8) -> u8">,
): RustFnPtr<"extern \"C\" fn(u8) -> u8"> {
    const out = symbols.__dodo_dodo_bindgen_example_test_fn_ptr(arg_0);
    return out! as RustFnPtr<"extern \"C\" fn(u8) -> u8">;
}

export function testMut(arg_0: RustRefMut<number>): RustRefMut<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_mut(arg_0);
    return out! as RustRefMut<number>;
}

export function testNumeric(arg_0: number): number {
    const out = symbols.__dodo_dodo_bindgen_example_test_numeric(arg_0);
    return out! as number;
}

export function testPath(arg_0: RustString): RustString {
    const out = symbols.__dodo_dodo_bindgen_example_test_path(arg_0.take());
    return Reflect.construct(RustPrototype, [out!], RustString) as RustString;
}

export function testPtr(arg_0: RustPtr<number>): RustPtr<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_ptr(arg_0);
    return out! as RustPtr<number>;
}

export function testPtrMut(arg_0: RustPtrMut<number>): RustPtrMut<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_ptr_mut(arg_0);
    return out! as RustPtrMut<number>;
}

export function testRef(arg_0: RustRef<number>): RustRef<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_ref(arg_0);
    return out! as RustRef<number>;
}

export function testSlice(arg_0: RustSlice<number>): RustSlice<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_slice(arg_0.take());
    return new RustSlice<number>(out!) as RustSlice<number>;
}

export function testStr(arg_0: RustStr): RustStr {
    const out = symbols.__dodo_dodo_bindgen_example_test_str(arg_0.take());
    return new RustStr(out!) as RustStr;
}

export function testString(arg_0: RustString): RustString {
    const out = symbols.__dodo_dodo_bindgen_example_test_string(arg_0.take());
    return Reflect.construct(RustPrototype, [out!], RustString) as RustString;
}

export function testUnit() {
    symbols.__dodo_dodo_bindgen_example_test_unit();
}

export function testVec(arg_0: Bytes): Bytes {
    const out = symbols.__dodo_dodo_bindgen_example_test_vec(arg_0.take());
    return Reflect.construct(RustPrototype, [out!], Bytes) as Bytes;
}
