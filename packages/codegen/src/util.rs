const INDENT: &str = "    ";
const LINE_WIDTH: usize = 80;

#[derive(Debug, Default)]
pub struct Printer {
    out: String,
    depth: usize,
}

impl Printer {
    pub fn line(&mut self, text: impl AsRef<str>) {
        self.out.push_str(&INDENT.repeat(self.depth));
        self.out.push_str(text.as_ref());
        self.out.push('\n');
    }

    pub fn indented(&mut self, body: impl FnOnce(&mut Self)) {
        self.depth += 1;
        body(self);
        self.depth -= 1;
    }

    pub fn separate(&mut self) {
        if !self.out.is_empty() && !self.out.ends_with("{\n") {
            self.out.push('\n');
        }
    }

    pub fn list(&mut self, prefix: &str, items: &[String], suffix: &str) {
        let pad = if prefix.ends_with('{') { " " } else { "" };
        let line = format!("{prefix}{pad}{}{pad}{suffix}", items.join(", "));
        if items.is_empty() || self.depth * INDENT.len() + line.len() <= LINE_WIDTH {
            self.line(line);
            return;
        }
        self.line(prefix);
        self.indented(|printer| {
            for item in items {
                printer.line(format!("{item},"));
            }
        });
        self.line(suffix);
    }

    pub fn finish(self) -> String {
        self.out
    }
}
