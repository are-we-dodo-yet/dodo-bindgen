// deno-fmt-ignore-file
// deno-lint-ignore-file ban-unused-ignore no-unused-vars

/**
 * Collection of types for representing Rust primitives and base classes/types
 * for extending these types
 */

class ValueMovedError extends Error {
    constructor() {
        super("attempted to access a pointer value after it was moved. https://doc.rust-lang.org/error_codes/E0382.html");
    }
}

class BorrowError extends Error {
    constructor() {
        super("attempted to move or mutably borrow a value while it is borrowed. https://doc.rust-lang.org/error_codes/E0502.html");
    }
}

type RustPrimitive = number | bigint | boolean | void;

type DodoBorrow<T> = {
    readonly ptr: Deno.PointerObject<RustPrototype<T>>;
    [Symbol.dispose](): void;
};

let __dodo_borrow: <T>(value: RustPrototype<T>) => DodoBorrow<T>;
let __dodo_borrow_mut: <T>(value: RustPrototype<T>) => DodoBorrow<T>;
let __dodo_borrow_async: <T>(value: RustPrototype<T>) => Promise<DodoBorrow<T>>;
let __dodo_borrow_mut_async: <T>(value: RustPrototype<T>) => Promise<DodoBorrow<T>>;
let __dodo_take_async: <T>(value: RustPrototype<T>) => Promise<Deno.PointerObject<RustPrototype<T>>>;
let __dodo_dispose: <T>(value: RustPrototype<T>, drop: (ptr: Deno.PointerObject) => void) => void;

/**
 * A base class for representing complex types such as String, str, Vec,and
 * user-defined types
 */
abstract class RustPrototype<T = unknown> {
    protected ptr: Deno.PointerValue<RustPrototype<T>> = null;
    #shared = 0;
    #exclusive = false;
    #waiters: {
        exclusive: boolean;
        resolve: (borrow: DodoBorrow<T>) => void;
        reject: (error: Error) => void;
    }[] = [];
    #drop: ((ptr: Deno.PointerObject) => void) | null = null;

    constructor(ptr: Deno.PointerValue) {
        this.ptr = ptr! as Deno.PointerObject<RustPrototype<T>>;
    }

    /**
     * Consumes the pointer and empties the contents of this object, making it
     * unusable. Any succeeding calls to this method will throw an error.
     */
    take() {
        this.#check();
        if (this.#shared || this.#exclusive || this.#waiters.length) {
            throw new BorrowError();
        }
        return this.#move();
    }

    #check() {
        if (!this.ptr || this.#drop) {
            throw new ValueMovedError();
        }
    }

    #move() {
        const ptr = this.ptr!;
        this.ptr = null;
        Object.freeze(this);
        return ptr;
    }

    #compatible(exclusive: boolean) {
        return exclusive ? !this.#shared && !this.#exclusive : !this.#exclusive;
    }

    #grant(exclusive: boolean): DodoBorrow<T> {
        if (exclusive) {
            this.#exclusive = true;
        } else {
            this.#shared++;
        }
        return {
            ptr: this.ptr!,
            [Symbol.dispose]: () => this.#release(exclusive),
        };
    }

    #release(exclusive: boolean) {
        if (exclusive) {
            this.#exclusive = false;
        } else {
            this.#shared--;
        }
        this.#pump();
    }

    #pump() {
        while (this.#waiters.length && this.#compatible(this.#waiters[0].exclusive)) {
            const waiter = this.#waiters.shift()!;
            waiter.resolve(this.#grant(waiter.exclusive));
        }
        if (this.#drop && !this.#shared && !this.#exclusive && !this.#waiters.length) {
            const drop = this.#drop;
            this.#drop = null;
            drop(this.#move());
        }
    }

    #borrow(exclusive: boolean) {
        this.#check();
        if (!this.#compatible(exclusive)) {
            throw new BorrowError();
        }
        return this.#grant(exclusive);
    }

    async #acquire(exclusive: boolean) {
        this.#check();
        if (!this.#waiters.length && this.#compatible(exclusive)) {
            return this.#grant(exclusive);
        }
        return await new Promise<DodoBorrow<T>>((resolve, reject) => {
            this.#waiters.push({ exclusive, resolve, reject });
        });
    }

    static {
        __dodo_borrow = <T>(value: RustPrototype<T>) => value.#borrow(false);
        __dodo_borrow_mut = <T>(value: RustPrototype<T>) => value.#borrow(true);
        __dodo_borrow_async = <T>(value: RustPrototype<T>) => value.#acquire(false);
        __dodo_borrow_mut_async = <T>(value: RustPrototype<T>) => value.#acquire(true);
        __dodo_take_async = async <T>(value: RustPrototype<T>) => {
            await value.#acquire(true);
            value.#exclusive = false;
            value.#drop = null;
            for (const waiter of value.#waiters.splice(0)) {
                waiter.reject(new ValueMovedError());
            }
            return value.#move();
        };
        __dodo_dispose = <T>(value: RustPrototype<T>, drop: (ptr: Deno.PointerObject) => void) => {
            if (!value.ptr || value.#drop) {
                return;
            }
            value.#drop = drop;
            value.#pump();
        };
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

export type {
    RustFnPtr,
    RustPtr,
    RustPtrMut,
    RustRef,
    RustRefMut,
    RustUnsupportedType,
};
export {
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
};
