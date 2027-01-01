//! LSB-first bit IO.
pub struct W {
    pub out: Vec<u8>,
    acc: u64,
    n: u32,
}
impl W {
    pub fn new() -> Self {
        Self {
            out: Vec::new(),
            acc: 0,
            n: 0,
        }
    }
    #[inline]
    pub fn put(&mut self, v: u64, n: u32) {
        self.acc |= v << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    pub fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push(self.acc as u8);
        }
        self.out
    }
}
#[derive(Clone, Copy)]
pub struct R {
    pos: usize,
    acc: u64,
    n: u32,
}
impl R {
    pub fn new() -> Self {
        Self {
            pos: 0,
            acc: 0,
            n: 0,
        }
    }
    /// At least 56 bits afterwards. Past the end of `d` it feeds zeros.
    #[inline(always)]
    pub fn refill(&mut self, d: &[u8]) {
        let w = match d[self.pos.min(d.len())..].first_chunk::<8>() {
            Some(s) => u64::from_le_bytes(*s),
            None => tail(d, self.pos),
        };
        self.acc |= w << self.n;
        self.pos += ((63 - self.n) >> 3) as usize;
        self.n |= 56;
    }
    #[inline(always)]
    pub fn peek(&self, n: u32) -> u64 {
        self.acc & ((1u64 << n) - 1)
    }
    #[inline(always)]
    pub fn skip(&mut self, n: u32) {
        self.acc >>= n;
        self.n = self.n.wrapping_sub(n);
    }
    #[inline(always)]
    pub fn get(&mut self, n: u32) -> u64 {
        let v = self.peek(n);
        self.skip(n);
        v
    }
}
#[cold]
#[inline(never)]
fn tail(d: &[u8], pos: usize) -> u64 {
    let mut b = [0u8; 8];
    for (i, x) in b.iter_mut().enumerate() {
        *x = d.get(pos + i).copied().unwrap_or(0);
    }
    u64::from_le_bytes(b)
}
