pub use dodo_bindgen::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Condvar, Mutex};

#[dodo_bindgen]
fn test_1() {
    println!("Hello, world!");
}

#[dodo_bindgen]
fn test_2(string: String) -> String {
    format!("{} to Rust!", string)
}

#[dodo_bindgen]
fn test_empty() {}

#[dodo_bindgen]
fn test_unit(_arg0: ()) -> () {}

#[dodo_bindgen]
fn test_numeric(arg0: f64) -> f64 {
    arg0
}

#[dodo_bindgen]
fn test_bool(arg0: bool) -> bool {
    !arg0 && true
}

#[dodo_bindgen]
fn test_char(arg0: char) -> char {
    arg0
}

#[dodo_bindgen]
fn test_ptr(arg0: *const u8) -> *const u8 {
    arg0
}

#[dodo_bindgen]
fn test_ptr_mut(arg0: *mut u8) -> *mut u8 {
    arg0
}

#[dodo_bindgen]
fn test_ref(arg0: &u8) -> &u8 {
    arg0
}

#[dodo_bindgen]
fn test_mut(arg0: &mut u8) -> &mut u8 {
    arg0
}

#[dodo_bindgen]
fn test_box(arg0: Box<u8>) -> Box<u8> {
    arg0
}

#[dodo_bindgen]
fn test_fn_ptr(arg0: extern "C" fn(u8) -> u8) -> extern "C" fn(u8) -> u8 {
    arg0
}

#[dodo_bindgen]
fn test_str(arg0: &str) -> &str {
    arg0
}

#[dodo_bindgen]
fn test_string(arg0: String) -> String {
    arg0
}

#[dodo_bindgen]
fn test_slice(arg0: &mut [u8]) -> &mut [u8] {
    arg0
}

#[dodo_bindgen]
fn test_array(arg0: [u8; 8]) -> [u8; 8] {
    arg0
}

#[dodo_bindgen]
fn test_vec(arg0: Vec<u8>) -> Vec<u8> {
    arg0
}

// [!TODO] provide way to supress these kinds of warnings
#[dodo_bindgen]
fn test_path(arg0: std::string::String) -> std::string::String {
    arg0
}

#[dodo_bindgen(foreign, name = "Bytes")]
impl Vec<u8> {
    fn new() -> Self {
        Vec::new()
    }

    fn push(&mut self, byte: u8) {
        self.push(byte);
    }

    fn len(&self) -> usize {
        self.len()
    }
}

#[dodo_bindgen]
fn greet(name: JsStr) -> JsString {
    format!("Hello, {name}!").into()
}

#[dodo_bindgen(non_blocking)]
fn shout(text: JsString) -> JsString {
    text.to_uppercase().into()
}

#[dodo_bindgen]
fn sum(values: JsSlice<f64>) -> f64 {
    values.iter().sum()
}

#[dodo_bindgen]
fn scale(mut values: JsSliceMut<f32>, factor: f32) {
    for value in values.iter_mut() {
        *value *= factor;
    }
}

#[dodo_bindgen]
fn range(len: u32) -> JsVec<u32> {
    (0..len).collect()
}

#[dodo_bindgen]
fn negate(values: JsVec<i64>) -> JsVec<i64> {
    values.iter().map(|value| -value).collect()
}

#[dodo_bindgen(non_blocking)]
fn checksum(bytes: JsSlice<u8>) -> u64 {
    bytes.iter().map(|&byte| byte as u64).sum()
}

#[dodo_bindgen]
struct CustomType {}

#[dodo_bindgen(
    ts = "describe(): string { return `CustomType at 0x${Deno.UnsafePointer.value(this.ptr).toString(16)}`; }"
)]
impl CustomType {
    fn new() -> Self {
        CustomType {}
    }

    unsafe fn test_self(self) -> Self {
        self
    }

    fn test_ref_self(&self) -> &Self {
        self
    }

    fn test_mut_self(&mut self) -> &mut Self {
        self
    }

    fn test_other_self(&self, _arg1: Self, _arg2: &mut CustomType) -> &Self {
        self
    }

    fn test_other_type(_arg0: SomeOtherType) {}
}

#[dodo_bindgen]
struct SomeOtherType {}

static GATE_DROPS: AtomicU32 = AtomicU32::new(0);

#[dodo_bindgen]
struct Gate {
    open: Mutex<bool>,
    opened: Condvar,
}

#[dodo_bindgen]
impl Gate {
    fn new() -> Self {
        Gate {
            open: Mutex::new(false),
            opened: Condvar::new(),
        }
    }

    #[dodo_bindgen(non_blocking)]
    fn wait(&self) {
        let open = self.open.lock().unwrap();
        drop(self.opened.wait_while(open, |open| !*open).unwrap());
    }

    fn open(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }

    fn reset(&mut self) {
        *self.open.get_mut().unwrap() = false;
    }

    #[dodo_bindgen(non_blocking)]
    fn reset_async(&mut self) {
        self.reset();
    }
}

impl Drop for Gate {
    fn drop(&mut self) {
        GATE_DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

#[dodo_bindgen]
fn gate_drops() -> u32 {
    GATE_DROPS.load(Ordering::SeqCst)
}
