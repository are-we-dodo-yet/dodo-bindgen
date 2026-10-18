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
} from "./dist/libdodo_bindgen_example.ts";

Deno.test("test_bool", () => {
    console.log("this will be true: ", test_bool(false));
})


Deno.test("test_string", () => {
    const hello_string = test_2(RustString.from("Hello from Deno"));
    console.log(hello_string.into());
})

Deno.test("js strings", async () => {
    console.log(greet("Deno"));
    console.log(await shout("non-blocking"));
})

Deno.test("dispose and ts hook", () => {
    using custom = CustomType.new();
    console.log(custom.describe());
    using string = RustString.new();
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
    const bytes = Bytes.new();
    bytes.push(1);
    bytes.push(2);
    using echoed = test_vec(bytes);
    console.log("bytes:", echoed.len());
})
