// deno-lint-ignore-file

/**
 * Collection of types for representing Rust primitives and base classes/types
 * for extending these types
 */

class ValueMovedError extends Error {
    constructor() {
        super("attempted to access a pointer value after it was moved. https://doc.rust-lang.org/error_codes/E0382.html");
    }
}

type RustPrimitive = number | bigint | boolean | void;

/**
 * A base class for representing complex types such as String, str, Vec,and
 * user-defined types
 */
abstract class RustPrototype<T = unknown> {
    protected ptr: Deno.PointerValue<RustPrototype<T>> = null;

    constructor(ptr: Deno.PointerValue) {
        this.ptr = ptr! as Deno.PointerObject<RustPrototype<T>>;
    }

    /**
     * Consumes the pointer and empties the contents of this object, making it
     * unusable. Any succeeding calls to this method will throw an error.
     */
    take() {
        if (this.ptr) {
            const ptr = this.ptr;
            this.ptr = null;
            Object.freeze(this);
            return ptr;
        } else {
            throw new ValueMovedError();
        }
    }

    protected borrowPtr() {
        if (this.ptr) {
            return this.ptr;
        } else {
            throw new ValueMovedError();
        }
    }
}

type RustFnPtr<T extends string | null = null> = Deno.PointerObject<RustFnPtr<T>>;
type RustPtr<T extends RustType | unknown = unknown> = Deno.PointerObject<RustPtr<T>>;
type RustPtrMut<T extends RustType | unknown = unknown> = Deno.PointerObject<RustPtrMut<T>>;
type RustRef<T extends RustType | unknown = unknown> = Deno.PointerObject<RustRef<T>>;
type RustRefMut<T extends RustType | unknown = unknown> = Deno.PointerObject<RustRefMut<T>>;

type RustReferenceType = RustFnPtr | RustPtr | RustRef | RustPtrMut | RustRefMut ;

type RustUnsupportedType = Deno.PointerObject<RustUnsupportedType>;

/**
 * A base representation of possible Rust types. Use this type when extending
 * upon opaque pointer objects with generic parameters
 * (i.e. `RustBox<T extends RustType>`)
 */
type RustType =
    | RustPrimitive // numeric types
    | RustPrototype // containers, smart pointers, user-defined types
    | RustReferenceType // reference types
    | RustUnsupportedType; // fallback unknown type

class RustBox<T extends RustType> extends RustPrototype<RustBox<T>> {}
class RustStr extends RustPrototype<RustStr> {}
class RustSlice<T extends RustType> extends RustPrototype<RustSlice<T>> {}
class RustVec<T extends RustType> extends RustPrototype<RustVec<T>> {}
class RustTuple<T extends RustType[]> extends RustPrototype<RustTuple<T>> {}
export type { RustFnPtr, RustPtr, RustPtrMut, RustRef, RustRefMut, RustUnsupportedType };
export { RustBox, RustPrototype, RustSlice, RustStr };
