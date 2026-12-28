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

const __dodo_name = /* nix-library: dodo_bindgen_example */ 'dodo_bindgen_example';

const __dodo_interface = {
    __dodo_dodo_bindgen_RustString_drop: {
        name: "__dodo_dodo_bindgen_RustString_drop_94f590d91163ea8d",
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Bytes_drop: {
        name: "__dodo_dodo_bindgen_example_Bytes_drop_7f404e9bfb7bc0a5",
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_CustomType_drop: {
        name: "__dodo_dodo_bindgen_example_CustomType_drop_be31685a489415cf",
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Gate_drop: {
        name: "__dodo_dodo_bindgen_example_Gate_drop_9564a8d1a38f437b",
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_SomeOtherType_drop: {
        name: "__dodo_dodo_bindgen_example_SomeOtherType_drop_2b8761411d971ef6",
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_checksum: {
        name: "__dodo_dodo_bindgen_example_checksum_eda11496ad330309",
        parameters: ["buffer"],
        result: "u64",
        nonblocking: true,
    },
    __dodo_dodo_bindgen_example_gate_drops: {
        name: "__dodo_dodo_bindgen_example_gate_drops_e76d7d6f07c263da",
        parameters: [],
        result: "u32",
    },
    __dodo_dodo_bindgen_example_greet: {
        name: "__dodo_dodo_bindgen_example_greet_8b71da847b0a66c1",
        parameters: ["buffer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_negate: {
        name: "__dodo_dodo_bindgen_example_negate_d7c4ea1800b761d7",
        parameters: ["buffer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_range: {
        name: "__dodo_dodo_bindgen_example_range_dc8a533aa9884ce6",
        parameters: ["u32"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_scale: {
        name: "__dodo_dodo_bindgen_example_scale_8ba67882e934e6ba",
        parameters: ["buffer", "f32"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_shout: {
        name: "__dodo_dodo_bindgen_example_shout_e848d98b177f3a46",
        parameters: ["buffer"],
        result: "pointer",
        nonblocking: true,
    },
    __dodo_dodo_bindgen_example_sum: {
        name: "__dodo_dodo_bindgen_example_sum_69b75ef518efdff0",
        parameters: ["buffer"],
        result: "f64",
    },
    __dodo_dodo_bindgen_example_test_1: {
        name: "__dodo_dodo_bindgen_example_test_1_7b991f200aef69b7",
        parameters: [],
        result: "void",
    },
    __dodo_dodo_bindgen_example_test_2: {
        name: "__dodo_dodo_bindgen_example_test_2_83dd238801cfabc7",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_array: {
        name: "__dodo_dodo_bindgen_example_test_array_95303ded77fa456b",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_bool: {
        name: "__dodo_dodo_bindgen_example_test_bool_b9b67722f3074b6f",
        parameters: ["bool"],
        result: "bool",
    },
    __dodo_dodo_bindgen_example_test_box: {
        name: "__dodo_dodo_bindgen_example_test_box_bd2cd41330d7a2af",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_char: {
        name: "__dodo_dodo_bindgen_example_test_char_50807dee9bf806fb",
        parameters: ["u32"],
        result: "u32",
    },
    __dodo_dodo_bindgen_example_test_empty: {
        name: "__dodo_dodo_bindgen_example_test_empty_7b991f200aef69b7",
        parameters: [],
        result: "void",
    },
    __dodo_dodo_bindgen_example_test_fn_ptr: {
        name: "__dodo_dodo_bindgen_example_test_fn_ptr_b895751a92a71b11",
        parameters: ["function"],
        result: "function",
    },
    __dodo_dodo_bindgen_example_test_mut: {
        name: "__dodo_dodo_bindgen_example_test_mut_3247f85d681e6017",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_numeric: {
        name: "__dodo_dodo_bindgen_example_test_numeric_08e1d798e330fc57",
        parameters: ["f64"],
        result: "f64",
    },
    __dodo_dodo_bindgen_example_test_path: {
        name: "__dodo_dodo_bindgen_example_test_path_f7d95b75a622199d",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_ptr: {
        name: "__dodo_dodo_bindgen_example_test_ptr_706aef67d57c6657",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_ptr_mut: {
        name: "__dodo_dodo_bindgen_example_test_ptr_mut_3aaa760697e8cf6b",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_ref: {
        name: "__dodo_dodo_bindgen_example_test_ref_63ce98e51c6e71d7",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_slice: {
        name: "__dodo_dodo_bindgen_example_test_slice_620c106906c79f23",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_str: {
        name: "__dodo_dodo_bindgen_example_test_str_1be9f6eede300bcb",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_string: {
        name: "__dodo_dodo_bindgen_example_test_string_83dd238801cfabc7",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_test_unit: {
        name: "__dodo_dodo_bindgen_example_test_unit_7b991f200aef69b7",
        parameters: [],
        result: "void",
    },
    __dodo_dodo_bindgen_example_test_vec: {
        name: "__dodo_dodo_bindgen_example_test_vec_8e280684157e12bf",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_RustString_from: {
        name: "__dodo_dodo_bindgen_RustString_from_84636521812b1e8e",
        parameters: ["buffer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_RustString_into: {
        name: "__dodo_dodo_bindgen_RustString_into_8e7b7e552672101f",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_RustString_len: {
        name: "__dodo_dodo_bindgen_RustString_len_8347497182d9be45",
        parameters: ["pointer"],
        result: "usize",
    },
    __dodo_dodo_bindgen_RustString_new: {
        name: "__dodo_dodo_bindgen_RustString_new_e4c88059630bf8d5",
        parameters: [],
        result: "pointer",
    },
    __dodo_dodo_bindgen_RustString_push: {
        name: "__dodo_dodo_bindgen_RustString_push_c640d5122ff6d00f",
        parameters: ["pointer", "buffer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Bytes_len: {
        name: "__dodo_dodo_bindgen_example_Bytes_len_9f6a825806c6d805",
        parameters: ["pointer"],
        result: "usize",
    },
    __dodo_dodo_bindgen_example_Bytes_new: {
        name: "__dodo_dodo_bindgen_example_Bytes_new_2b8005d5bdd262f1",
        parameters: [],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_Bytes_push: {
        name: "__dodo_dodo_bindgen_example_Bytes_push_2fe3874923eeaf92",
        parameters: ["pointer", "u8"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_CustomType_new: {
        name: "__dodo_dodo_bindgen_example_CustomType_new_0a1d743d4811dd06",
        parameters: [],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_CustomType_test_mut_self: {
        name: "__dodo_dodo_bindgen_example_CustomType_test_mut_self_9a4d461d4bacb831",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_CustomType_test_other_self: {
        name: "__dodo_dodo_bindgen_example_CustomType_test_other_self_abcd8fbd730e1b89",
        parameters: ["pointer", "pointer", "pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_CustomType_test_other_type: {
        name: "__dodo_dodo_bindgen_example_CustomType_test_other_type_2b8761411d971ef6",
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_CustomType_test_ref_self: {
        name: "__dodo_dodo_bindgen_example_CustomType_test_ref_self_eb2b09d0ba9fd315",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_CustomType_test_self: {
        name: "__dodo_dodo_bindgen_example_CustomType_test_self_5410e34166eb0577",
        parameters: ["pointer"],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_Gate_new: {
        name: "__dodo_dodo_bindgen_example_Gate_new_0a1d743d4811dd06",
        parameters: [],
        result: "pointer",
    },
    __dodo_dodo_bindgen_example_Gate_open: {
        name: "__dodo_dodo_bindgen_example_Gate_open_dadfa78903c51509",
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Gate_reset: {
        name: "__dodo_dodo_bindgen_example_Gate_reset_a6d0b22c97734233",
        parameters: ["pointer"],
        result: "void",
    },
    __dodo_dodo_bindgen_example_Gate_reset_async: {
        name: "__dodo_dodo_bindgen_example_Gate_reset_async_50890f8a5778bf9a",
        parameters: ["pointer"],
        result: "void",
        nonblocking: true,
    },
    __dodo_dodo_bindgen_example_Gate_wait: {
        name: "__dodo_dodo_bindgen_example_Gate_wait_a0d3d7351b80aab4",
        parameters: ["pointer"],
        result: "void",
        nonblocking: true,
    },
    __dodo_js_free: {
        name: "__dodo_dodo_bindgen_js_array___dodo_js_free_c85fb980e977a375",
        parameters: ["pointer"],
        result: "void",
    },
} as const;

export const symbols = {} as Deno.DynamicLibrary<typeof __dodo_interface>["symbols"];

function __dodo_file_name(name: string, os: string): string {
    switch (os) {
        case "windows":
            return `${name}.dll`;
        case "darwin":
            return `lib${name}.dylib`;
        default:
            return `lib${name}.so`;
    }
}

function __dodo_paths(): string[] {
    if (/^([a-z]:)?[\\/]/i.test(__dodo_name)) {
        return [__dodo_name];
    }
    const file = __dodo_file_name(__dodo_name, Deno.build.os);
    const dir = import.meta.dirname;
    return dir ? [`${dir}/${file}`, file] : [file];
}

function __dodo_load(paths: (string | URL)[]) {
    const meta = import.meta as ImportMeta & { snapshot?: { snapshotting?: boolean } };
    if (meta.snapshot?.snapshotting) {
        throw new Error(
            `cannot load native library "${__dodo_name}" while a snapshot is being created, do not call it at the top level of a module`,
        );
    }
    const tried: string[] = [];
    for (const path of paths) {
        let probe;
        try {
            probe = Deno.dlopen(path, {});
        } catch (error) {
            tried.push(`\n  ${path}: ${error instanceof Error ? error.message : error}`);
            continue;
        }
        try {
            const library = Deno.dlopen(path, __dodo_interface);
            for (const key of Object.keys(__dodo_interface)) {
                Object.defineProperty(symbols, key, { value: Reflect.get(library.symbols, key) });
            }
            return;
        } catch (error) {
            throw new Error(
                `native library "${__dodo_name}" at ${path} does not match its bindings, they are from different versions: ${error instanceof Error ? error.message : error}`,
                { cause: error },
            );
        } finally {
            probe.close();
        }
    }
    throw new Error(`could not load native library "${__dodo_name}", tried:${tried.join("")}`);
}

for (const key of Object.keys(__dodo_interface)) {
    Object.defineProperty(symbols, key, {
        configurable: true,
        enumerable: true,
        get() {
            __dodo_load(__dodo_paths());
            return Reflect.get(symbols, key);
        },
    });
}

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
