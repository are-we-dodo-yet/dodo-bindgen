import {
    Bytes,
    checksum,
    CustomType,
    greet,
    range,
    RustString,
    scale,
    shout,
    sum,
    test_2,
    test_bool,
    test_vec,
} from "./lib/libdodo_bindgen_example.ts";

Deno.test("test_bool", () => {
    console.log("this will be true: ", test_bool(false));
})


Deno.test("test_string", () => {
    const hello_string = test_2(RustString.from("Hello from Deno"));
    console.log(hello_string.into());
})

Deno.test("moved value throws", () => {
    const custom = new CustomType();
    using moved = custom.test_self();
    console.log(moved.describe());
    for (const use of [() => custom.test_self(), () => custom.test_ref_self(), () => custom.test_mut_self()]) {
        try {
            use();
        } catch (error) {
            if (error instanceof Error && error.constructor.name === "ValueMovedError") continue;
            throw error;
        }
        throw new Error("expected ValueMovedError");
    }
})

Deno.test("js strings", async () => {
    console.log(greet("Deno"));
    console.log(await shout("non-blocking"));
})

Deno.test("dispose and ts hook", () => {
    using custom = new CustomType();
    console.log(custom.describe());
    using string = new RustString();
    string.push("pushed");
    console.log(`${string}`);
})

Deno.test("typed arrays", async () => {
    console.log("sum:", sum(new Float64Array([1, 2, 3.5])));
    const values = new Float32Array([1, 2, 3]);
    scale(values, 2);
    console.log("scaled in place:", values);
    console.log("range:", range(4));
    console.log("checksum:", await checksum(new Uint8Array([1, 2, 3])));
})

Deno.test("foreign class from user crate", () => {
    const bytes = new Bytes();
    bytes.push(1);
    bytes.push(2);
    using echoed = test_vec(bytes);
    console.log("bytes:", echoed.len());
})
