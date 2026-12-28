const NAME = "dodo_bindgen_example";
const MODULE = `lib${NAME}.ts`;
const MARKER = `/* nix-library: ${NAME} */ '${NAME}'`;
const LIB = new URL("./lib/", import.meta.url);

const libraryFile = {
    windows: `${NAME}.dll`,
    darwin: `lib${NAME}.dylib`,
}[Deno.build.os as string] ?? `lib${NAME}.so`;

type Bindings = typeof import("./lib/libdodo_bindgen_example.ts");

class Copy {
    dir = Deno.realPathSync(Deno.makeTempDirSync({ prefix: "dodo-loading-" }));
    module = `${this.dir}/${MODULE}`;
    beside = `${this.dir}/${libraryFile}`;

    constructor(edit: (code: string) => string = (code) => code) {
        Deno.copyFileSync(new URL("rust_type.ts", LIB), `${this.dir}/rust_type.ts`);
        const code = Deno.readTextFileSync(new URL(MODULE, LIB));
        Deno.writeTextFileSync(this.module, edit(code));
    }

    addLibrary(path = this.beside) {
        Deno.copyFileSync(new URL(libraryFile, LIB), path);
        return path;
    }

    async import<T = Bindings>(): Promise<T> {
        return await import(`file://${this.module}`);
    }

    [Symbol.dispose]() {
        Deno.removeSync(this.dir, { recursive: true });
    }
}

function recordDlopen() {
    const paths: string[] = [];
    const dlopen = Deno.dlopen;
    Deno.dlopen = ((path: string | URL, symbols: Deno.ForeignLibraryInterface) => {
        if (!paths.includes(String(path))) paths.push(String(path));
        return dlopen(path, symbols);
    }) as typeof Deno.dlopen;
    return {
        paths,
        [Symbol.dispose]() {
            Deno.dlopen = dlopen;
        },
    };
}

function assertEquals(actual: unknown, expected: unknown) {
    const [a, b] = [JSON.stringify(actual), JSON.stringify(expected)];
    if (a !== b) throw new Error(`expected ${b}, got ${a}`);
}

function assertThrows(use: () => unknown, ...parts: string[]): string {
    let message;
    try {
        use();
    } catch (error) {
        message = (error as Error).message;
    }
    if (message === undefined) throw new Error("expected an error");
    for (const part of parts) {
        if (!message.includes(part)) throw new Error(`expected "${part}" in: ${message}`);
    }
    return message;
}

const replaceMarker = (path: string) => (code: string) => {
    assertEquals(code.split(MARKER).length, 2);
    return code.replace(MARKER, JSON.stringify(path));
};

Deno.test("opens the library on the first call, not on import", async () => {
    using copy = new Copy();
    copy.addLibrary();
    using dlopen = recordDlopen();
    const { testBool, RustString } = await copy.import();
    assertEquals(dlopen.paths, []);
    assertEquals(testBool(false), true);
    assertEquals(dlopen.paths, [copy.beside]);

    dlopen.paths.length = 0;
    assertEquals(testBool(true), false);
    assertEquals(RustString.from("again").into(), "again");
    assertEquals(dlopen.paths, []);
});

Deno.test("absolute path is used as it is", async () => {
    const path = Deno.makeTempFileSync({ prefix: "dodo-store-" });
    try {
        using copy = new Copy(replaceMarker(path));
        copy.addLibrary(path);
        using dlopen = recordDlopen();
        const { testBool } = await copy.import();
        assertEquals(testBool(false), true);
        assertEquals(dlopen.paths, [path]);
    } finally {
        Deno.removeSync(path);
    }
});

Deno.test("absolute path has no fallback", async () => {
    const path = "/nonexistent/lib/libexample.so";
    using copy = new Copy(replaceMarker(path));
    copy.addLibrary();
    using dlopen = recordDlopen();
    const { testBool } = await copy.import();
    assertThrows(() => testBool(false), `native library "${path}"`, `\n  ${path}: `);
    assertEquals(dlopen.paths, [path]);
});

Deno.test("missing library names every path tried", async () => {
    using copy = new Copy();
    using dlopen = recordDlopen();
    const { testBool } = await copy.import();
    assertThrows(
        () => testBool(false),
        `native library "${NAME}"`,
        `\n  ${copy.beside}: `,
        `\n  ${libraryFile}: `,
    );
    assertEquals(dlopen.paths, [copy.beside, libraryFile]);

    copy.addLibrary();
    assertEquals(testBool(false), true);
});

Deno.test({
    name: "system search is the last step",
    ignore: Deno.build.os !== "linux",
    async fn() {
        using copy = new Copy();
        const system = `${copy.dir}/system`;
        Deno.mkdirSync(system);
        copy.addLibrary(`${system}/${libraryFile}`);
        const main = `${copy.dir}/main.ts`;
        Deno.writeTextFileSync(
            main,
            `import { testBool } from "./${MODULE}"; console.log(testBool(false));`,
        );
        const { stdout, stderr } = await new Deno.Command(Deno.execPath(), {
            args: ["run", "--no-config", "--allow-ffi", main],
            env: { LD_LIBRARY_PATH: system },
        }).output();
        const text = new TextDecoder();
        assertEquals([text.decode(stdout), text.decode(stderr)], ["true\n", ""]);
    },
});

Deno.test("refuses to load while a snapshot is being created", async () => {
    using copy = new Copy((code) => `import.meta.snapshot = { snapshotting: true };\n${code}`);
    copy.addLibrary();
    using dlopen = recordDlopen();
    const { testBool } = await copy.import();
    assertThrows(() => testBool(false), NAME, "snapshot is being created");
    assertEquals(dlopen.paths, []);
});

Deno.test("changed signature fails at load", async () => {
    using copy = new Copy((code) => {
        const changed = code.replace(/(name: "__dodo_\w+_greet_)[0-9a-f]{16}"/, '$10123456789abcdef"');
        if (changed === code) throw new Error("greet has no signature hash");
        return changed;
    });
    copy.addLibrary();
    using dlopen = recordDlopen();
    const { testBool } = await copy.import();
    assertThrows(
        () => testBool(false),
        copy.beside,
        "different versions",
        "greet_0123456789abcdef",
    );
    assertEquals(dlopen.paths, [copy.beside]);
});

Deno.test("library file name on each platform", async () => {
    using copy = new Copy((code) => `${code}\nexport { __dodo_file_name };\n`);
    const { __dodo_file_name: fileName } = await copy.import<
        { __dodo_file_name(name: string, os: string): string }
    >();
    assertEquals(fileName("watch", "linux"), "libwatch.so");
    assertEquals(fileName("watch", "darwin"), "libwatch.dylib");
    assertEquals(fileName("watch", "windows"), "watch.dll");
    assertEquals(fileName(NAME, Deno.build.os), libraryFile);
});
