const CAPACITY: usize = 32768;

#[derive(Clone, Copy)]
pub struct MetaBuf {
    pub bytes: [u8; CAPACITY],
    pub len: usize,
}

impl MetaBuf {
    pub const fn new() -> Self {
        Self {
            bytes: [0; CAPACITY],
            len: 0,
        }
    }

    pub const fn u8(mut self, value: u8) -> Self {
        assert!(self.len < CAPACITY, "dodo-bindgen metadata buffer overflow");
        self.bytes[self.len] = value;
        self.len += 1;
        self
    }

    pub const fn u16(self, value: u16) -> Self {
        let [a, b] = value.to_le_bytes();
        self.u8(a).u8(b)
    }

    pub const fn u32(self, value: u32) -> Self {
        let [a, b, c, d] = value.to_le_bytes();
        self.u8(a).u8(b).u8(c).u8(d)
    }

    pub const fn bool(self, value: bool) -> Self {
        self.u8(value as u8)
    }

    const fn extend(mut self, bytes: &[u8]) -> Self {
        assert!(
            self.len + bytes.len() <= CAPACITY,
            "dodo-bindgen metadata buffer overflow"
        );
        let mut i = 0;
        while i < bytes.len() {
            self.bytes[self.len + i] = bytes[i];
            i += 1;
        }
        self.len += bytes.len();
        self
    }

    pub const fn str(self, value: &str) -> Self {
        let bytes = value.as_bytes();
        assert!(
            bytes.len() <= u16::MAX as usize,
            "dodo-bindgen metadata string too long"
        );
        self.u16(bytes.len() as u16).extend(bytes)
    }

    pub const fn strs(mut self, parts: &[&str]) -> Self {
        let mut len = 0;
        let mut i = 0;
        while i < parts.len() {
            len += parts[i].len();
            i += 1;
        }
        assert!(
            len <= u16::MAX as usize,
            "dodo-bindgen metadata string too long"
        );
        self = self.u16(len as u16);
        let mut i = 0;
        while i < parts.len() {
            self = self.extend(parts[i].as_bytes());
            i += 1;
        }
        self
    }

    pub const fn concat(self, other: MetaBuf) -> Self {
        let (bytes, _) = other.bytes.split_at(other.len);
        self.extend(bytes)
    }

    pub const fn into_array<const N: usize>(self) -> [u8; N] {
        assert!(N == self.len, "dodo-bindgen metadata length mismatch");
        let mut out = [0; N];
        let mut i = 0;
        while i < N {
            out[i] = self.bytes[i];
            i += 1;
        }
        out
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

impl Default for MetaBuf {
    fn default() -> Self {
        Self::new()
    }
}
