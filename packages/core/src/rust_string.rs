use crate::{JsStr, JsString, dodo_bindgen};

#[dodo_bindgen(
    foreign,
    name = "RustString",
    ts = "override toString(): string { return this.into(); }"
)]
impl String {
    fn new() -> Self {
        String::new()
    }

    fn from(value: JsStr) -> Self {
        value.0.to_owned()
    }

    fn into(&self) -> JsString {
        JsString(self.clone())
    }

    fn push(&mut self, value: JsStr) {
        self.push_str(&value);
    }

    fn len(&self) -> usize {
        self.len()
    }
}
