import type {
    RustFnPtr,
    RustPtr,
    RustPtrMut,
    RustRef,
    RustRefMut,
    RustUnsupportedType,
} from "./rust_type.ts";
import { RustBox, RustPrototype, RustSlice, RustStr } from "./rust_type.ts";

const __dodo_lib = new URL(
    `./dodo_bindgen_example.${Deno.build.target}.${
        ({ windows: "dll", darwin: "dylib" } as Record<string, string>)[Deno.build.os] ?? "so"
    }`,
    import.meta.url,
);
export const { symbols } = Deno.dlopen(__dodo_lib, {
    __dodo_dodo_bindgen_RustString_drop: { parameters: ["pointer"], result: "void" },
    __dodo_dodo_bindgen_example_Bytes_drop: { parameters: ["pointer"], result: "void" },
    __dodo_dodo_bindgen_example_CustomType_drop: { parameters: ["pointer"], result: "void" },
    __dodo_dodo_bindgen_example_SomeOtherType_drop: { parameters: ["pointer"], result: "void" },
    __dodo_dodo_bindgen_example_checksum: {
        parameters: ["buffer"],
        result: "u64",
        nonblocking: true,
    },
    __dodo_dodo_bindgen_example_greet: { parameters: ["buffer"], result: "pointer" },
    __dodo_dodo_bindgen_example_negate: { parameters: ["buffer"], result: "pointer" },
    __dodo_dodo_bindgen_example_range: { parameters: ["u32"], result: "pointer" },
    __dodo_dodo_bindgen_example_scale: { parameters: ["buffer", "f32"], result: "void" },
    __dodo_dodo_bindgen_example_shout: {
        parameters: ["buffer"],
        result: "pointer",
        nonblocking: true,
    },
    __dodo_dodo_bindgen_example_sum: { parameters: ["buffer"], result: "f64" },
    __dodo_dodo_bindgen_example_test_1: { parameters: [], result: "void" },
    __dodo_dodo_bindgen_example_test_2: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_array: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_bool: { parameters: ["bool"], result: "bool" },
    __dodo_dodo_bindgen_example_test_box: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_char: { parameters: ["u32"], result: "u32" },
    __dodo_dodo_bindgen_example_test_empty: { parameters: [], result: "void" },
    __dodo_dodo_bindgen_example_test_fn_ptr: { parameters: ["function"], result: "function" },
    __dodo_dodo_bindgen_example_test_mut: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_numeric: { parameters: ["f64"], result: "f64" },
    __dodo_dodo_bindgen_example_test_path: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_ptr: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_ptr_mut: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_ref: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_slice: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_str: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_string: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_example_test_unit: { parameters: [], result: "void" },
    __dodo_dodo_bindgen_example_test_vec: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_RustString_from: { parameters: ["buffer"], result: "pointer" },
    __dodo_dodo_bindgen_RustString_into: { parameters: ["pointer"], result: "pointer" },
    __dodo_dodo_bindgen_RustString_len: { parameters: ["pointer"], result: "usize" },
    __dodo_dodo_bindgen_RustString_new: { parameters: [], result: "pointer" },
    __dodo_dodo_bindgen_RustString_push: { parameters: ["pointer", "buffer"], result: "void" },
    __dodo_dodo_bindgen_example_Bytes_len: { parameters: ["pointer"], result: "usize" },
    __dodo_dodo_bindgen_example_Bytes_new: { parameters: [], result: "pointer" },
    __dodo_dodo_bindgen_example_Bytes_push: { parameters: ["pointer", "u8"], result: "void" },
    __dodo_dodo_bindgen_example_CustomType_new: { parameters: [], result: "pointer" },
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
    __dodo_js_free: { parameters: ["pointer"], result: "void" },
});

function __dodo_view(
    view: ArrayBufferView<ArrayBuffer> & { readonly length: number },
): BigUint64Array<ArrayBuffer> {
    const ptr = view.length === 0
        ? 0n
        : BigInt(Deno.UnsafePointer.value(Deno.UnsafePointer.of(view)));
    return new BigUint64Array([ptr, BigInt(view.length)]);
}

function __dodo_decode_vec<T extends ArrayBufferView<ArrayBuffer>>(
    raw: Deno.PointerValue,
    ctor: new(length: number) => T,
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
        if (this.ptr) symbols.__dodo_dodo_bindgen_example_Bytes_drop(this.take());
    }
    len(): bigint {
        const out = symbols.__dodo_dodo_bindgen_example_Bytes_len(this.borrowPtr());
        return out! as bigint;
    }
    constructor() {
        super(symbols.__dodo_dodo_bindgen_example_Bytes_new());
    }
    push(arg_0: number) {
        const ptr = this.borrowPtr();
        this.ptr = null;
        symbols.__dodo_dodo_bindgen_example_Bytes_push(ptr, arg_0);
        this.ptr = ptr;
    }
}
export class CustomType extends RustPrototype<CustomType> {
    [Symbol.dispose]() {
        if (this.ptr) symbols.__dodo_dodo_bindgen_example_CustomType_drop(this.take());
    }
    constructor() {
        super(symbols.__dodo_dodo_bindgen_example_CustomType_new());
    }
    test_mut_self(): RustRefMut<CustomType> {
        const ptr = this.borrowPtr();
        this.ptr = null;
        const out = symbols.__dodo_dodo_bindgen_example_CustomType_test_mut_self(ptr);
        this.ptr = ptr;
        return out! as RustRefMut<CustomType>;
    }
    test_other_self(arg_0: CustomType, arg_1: RustRefMut<CustomType>): RustRef<CustomType> {
        const out = symbols.__dodo_dodo_bindgen_example_CustomType_test_other_self(
            this.borrowPtr(),
            arg_0.take(),
            arg_1,
        );
        return out! as RustRef<CustomType>;
    }
    static test_other_type(arg_0: SomeOtherType) {
        symbols.__dodo_dodo_bindgen_example_CustomType_test_other_type(arg_0.take());
    }
    test_ref_self(): RustRef<CustomType> {
        const out = symbols.__dodo_dodo_bindgen_example_CustomType_test_ref_self(this.borrowPtr());
        return out! as RustRef<CustomType>;
    }
    test_self(): CustomType {
        const ptr = this.take();
        const out = symbols.__dodo_dodo_bindgen_example_CustomType_test_self(ptr);
        return Reflect.construct(RustPrototype, [out!], CustomType) as CustomType;
    }
    describe(): string {
        return `CustomType at 0x${Deno.UnsafePointer.value(this.ptr).toString(16)}`;
    }
}
export class RustString extends RustPrototype<RustString> {
    [Symbol.dispose]() {
        if (this.ptr) symbols.__dodo_dodo_bindgen_RustString_drop(this.take());
    }
    static from(arg_0: string): RustString {
        const out = symbols.__dodo_dodo_bindgen_RustString_from(__dodo_encode_str(arg_0));
        return Reflect.construct(RustPrototype, [out!], RustString) as RustString;
    }
    into(): string {
        const out = symbols.__dodo_dodo_bindgen_RustString_into(this.borrowPtr());
        return __dodo_decode_str(out);
    }
    len(): bigint {
        const out = symbols.__dodo_dodo_bindgen_RustString_len(this.borrowPtr());
        return out! as bigint;
    }
    constructor() {
        super(symbols.__dodo_dodo_bindgen_RustString_new());
    }
    push(arg_0: string) {
        const ptr = this.borrowPtr();
        this.ptr = null;
        symbols.__dodo_dodo_bindgen_RustString_push(ptr, __dodo_encode_str(arg_0));
        this.ptr = ptr;
    }
    override toString(): string {
        return this.into();
    }
}
export class SomeOtherType extends RustPrototype<SomeOtherType> {
    [Symbol.dispose]() {
        if (this.ptr) symbols.__dodo_dodo_bindgen_example_SomeOtherType_drop(this.take());
    }
}
export async function checksum(arg_0: Uint8Array<ArrayBuffer>): Promise<bigint> {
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
export function greet(arg_0: string): string {
    const out = symbols.__dodo_dodo_bindgen_example_greet(__dodo_encode_str(arg_0));
    return __dodo_decode_str(out);
}
export function negate(arg_0: BigInt64Array<ArrayBuffer>): BigInt64Array<ArrayBuffer> {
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
export function test_1() {
    symbols.__dodo_dodo_bindgen_example_test_1();
}
export function test_2(arg_0: RustString): RustString {
    const out = symbols.__dodo_dodo_bindgen_example_test_2(arg_0.take());
    return Reflect.construct(RustPrototype, [out!], RustString) as RustString;
}
export function test_array(arg_0: RustUnsupportedType): RustUnsupportedType {
    const out = symbols.__dodo_dodo_bindgen_example_test_array(arg_0);
    return out! as RustUnsupportedType;
}
export function test_bool(arg_0: boolean): boolean {
    const out = symbols.__dodo_dodo_bindgen_example_test_bool(arg_0);
    return out! as boolean;
}
export function test_box(arg_0: RustBox<number>): RustBox<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_box(arg_0.take());
    return new RustBox<number>(out!) as RustBox<number>;
}
export function test_char(arg_0: string): string {
    const out = symbols.__dodo_dodo_bindgen_example_test_char(arg_0.codePointAt(0)!);
    return String.fromCodePoint(out);
}
export function test_empty() {
    symbols.__dodo_dodo_bindgen_example_test_empty();
}
export function test_fn_ptr(
    arg_0: RustFnPtr<"extern \"C\" fn(u8) -> u8">,
): RustFnPtr<"extern \"C\" fn(u8) -> u8"> {
    const out = symbols.__dodo_dodo_bindgen_example_test_fn_ptr(arg_0);
    return out! as RustFnPtr<"extern \"C\" fn(u8) -> u8">;
}
export function test_mut(arg_0: RustRefMut<number>): RustRefMut<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_mut(arg_0);
    return out! as RustRefMut<number>;
}
export function test_numeric(arg_0: number): number {
    const out = symbols.__dodo_dodo_bindgen_example_test_numeric(arg_0);
    return out! as number;
}
export function test_path(arg_0: RustString): RustString {
    const out = symbols.__dodo_dodo_bindgen_example_test_path(arg_0.take());
    return Reflect.construct(RustPrototype, [out!], RustString) as RustString;
}
export function test_ptr(arg_0: RustPtr<number>): RustPtr<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_ptr(arg_0);
    return out! as RustPtr<number>;
}
export function test_ptr_mut(arg_0: RustPtrMut<number>): RustPtrMut<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_ptr_mut(arg_0);
    return out! as RustPtrMut<number>;
}
export function test_ref(arg_0: RustRef<number>): RustRef<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_ref(arg_0);
    return out! as RustRef<number>;
}
export function test_slice(arg_0: RustSlice<number>): RustSlice<number> {
    const out = symbols.__dodo_dodo_bindgen_example_test_slice(arg_0.take());
    return new RustSlice<number>(out!) as RustSlice<number>;
}
export function test_str(arg_0: RustStr): RustStr {
    const out = symbols.__dodo_dodo_bindgen_example_test_str(arg_0.take());
    return new RustStr(out!) as RustStr;
}
export function test_string(arg_0: RustString): RustString {
    const out = symbols.__dodo_dodo_bindgen_example_test_string(arg_0.take());
    return Reflect.construct(RustPrototype, [out!], RustString) as RustString;
}
export function test_unit() {
    symbols.__dodo_dodo_bindgen_example_test_unit();
}
export function test_vec(arg_0: Bytes): Bytes {
    const out = symbols.__dodo_dodo_bindgen_example_test_vec(arg_0.take());
    return Reflect.construct(RustPrototype, [out!], Bytes) as Bytes;
}
