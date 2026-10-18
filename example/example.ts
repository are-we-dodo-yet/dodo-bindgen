import { Bytes, CustomType, greet, RustString, shout, test_2, test_bool, test_vec } from "./dist/libdodo_bindgen_example.ts";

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

Deno.test("foreign class from user crate", () => {
    const bytes = Bytes.new();
    bytes.push(1);
    bytes.push(2);
    using echoed = test_vec(bytes);
    console.log("bytes:", echoed.len());
})
