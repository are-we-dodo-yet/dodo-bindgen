import {
    Bytes,
    checksum,
    CustomType,
    Gate,
    gateDrops,
    greet,
    range,
    RustString,
    scale,
    shout,
    sum,
    test2,
    testBool,
    testVec,
} from "./lib/libdodo_bindgen_example.ts";

Deno.test("test_bool", () => {
    console.log("this will be true: ", testBool(false));
})


Deno.test("test_string", () => {
    const hello_string = test2(RustString.from("Hello from Deno"));
    console.log(hello_string.into());
})

function expectError(name: string, use: () => unknown) {
    try {
        use();
    } catch (error) {
        if (error instanceof Error && error.constructor.name === name) return;
        throw error;
    }
    throw new Error(`expected ${name}`);
}

Deno.test("moved value throws", () => {
    const custom = new CustomType();
    using moved = custom.testSelf();
    console.log(moved.describe());
    for (const use of [() => custom.testSelf(), () => custom.testRefSelf(), () => custom.testMutSelf()]) {
        expectError("ValueMovedError", use);
    }
})

Deno.test("async borrows", async () => {
    const drops = gateDrops();
    const gate = new Gate();
    const waiting = gate.wait();
    let reset = false;
    const resetting = gate.resetAsync().then(() => reset = true);
    expectError("BorrowError", () => gate.reset());
    expectError("BorrowError", () => gate.take());

    await new Promise((resolve) => setTimeout(resolve, 20));
    if (reset) throw new Error("resetAsync ran while wait was still borrowing");

    gate.open();
    gate[Symbol.dispose]();
    if (gateDrops() !== drops) throw new Error("gate dropped while borrowed");
    expectError("ValueMovedError", () => gate.open());

    await Promise.all([waiting, resetting]);
    if (!reset) throw new Error("queued resetAsync did not run");
    if (gateDrops() !== drops + 1) throw new Error("deferred drop did not run");
    expectError("ValueMovedError", () => gate.take());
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
    using echoed = testVec(bytes);
    console.log("bytes:", echoed.len());
})
