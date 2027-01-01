//! FSE-shaped table ANS over small alphabets. Encoded backwards, read forwards.
use crate::bits::{R, W};
pub const LOG: u32 = 9;
pub const N: usize = 1 << LOG;
pub const A: usize = 64;
pub type Hist = [u32; A];
pub fn norm(h: &Hist) -> [u16; A] {
    let t: u64 = h.iter().map(|&x| u64::from(x)).sum();
    let mut o = [0u16; A];
    if t == 0 {
        return o;
    }
    let mut s = 0i32;
    for i in 0..A {
        if h[i] > 0 {
            o[i] = ((u64::from(h[i]) * N as u64 + t / 2) / t).max(1) as u16;
            s += i32::from(o[i]);
        }
    }
    while s != N as i32 {
        let up = s < N as i32;
        let best = (0..A)
            .filter(|&i| h[i] > 0 && (up || o[i] > 1))
            .min_by(|&a, &b| {
                let c = |i: usize| {
                    let n = f64::from(o[i]);
                    let m = if up { n + 1.0 } else { n - 1.0 };
                    f64::from(h[i]) * (n / m).log2()
                };
                c(a).total_cmp(&c(b))
            })
            .unwrap();
        if up {
            o[best] += 1;
            s += 1
        } else {
            o[best] -= 1;
            s -= 1
        }
    }
    o
}
fn spread(n: &[u16; A]) -> [u8; N] {
    let mut t = [0u8; N];
    let step = (N >> 1) + (N >> 3) + 3;
    let mut p = 0;
    for s in 0..A {
        for _ in 0..n[s] {
            t[p] = s as u8;
            p = (p + step) & (N - 1);
        }
    }
    t
}
#[derive(Clone, Copy, Default)]
pub struct D {
    pub base: u32,
    pub next: u16,
    pub nb: u8,
    pub extra: u8,
}
pub type Dec = [D; N];
/// `info(symbol)` gives the value's base and raw bit count, folded into the entry.
pub fn dec(n: &[u16; A], info: fn(u8) -> (u32, u8)) -> Dec {
    let t = spread(n);
    let mut c = *n;
    let mut o = [D::default(); N];
    for i in 0..N {
        let s = t[i];
        let x = u32::from(c[s as usize]);
        if x == 0 {
            continue;
        }
        c[s as usize] += 1;
        let nb = LOG - (31 - x.leading_zeros());
        let (base, extra) = info(s);
        o[i] = D {
            base,
            extra,
            nb: nb as u8,
            next: ((x << nb) - N as u32) as u16,
        };
    }
    o
}
pub struct Enc {
    st: Vec<u16>,
    off: [u32; A],
    n: [u16; A],
}
impl Enc {
    pub fn new(n: &[u16; A]) -> Self {
        let t = spread(n);
        let mut st = vec![0u16; N];
        let mut off = [0u32; A];
        let mut s = 0;
        for i in 0..A {
            off[i] = s;
            s += u32::from(n[i]);
        }
        let mut k = off;
        if s > 0 {
            for i in 0..N {
                let y = t[i] as usize;
                st[k[y] as usize] = (N + i) as u16;
                k[y] += 1;
            }
        }
        Self { st, off, n: *n }
    }
    /// Pushes `(bits, count)` and returns the next state, `N..2N`.
    #[inline]
    pub fn step(&self, x: u32, s: u8, out: &mut Vec<(u32, u8)>) -> u32 {
        let f = u32::from(self.n[s as usize]);
        let mut nb = (31 - x.leading_zeros()).saturating_sub(31 - f.leading_zeros());
        if (x >> nb) < f {
            nb -= 1;
        }
        out.push((x & ((1 << nb) - 1), nb as u8));
        u32::from(self.st[(self.off[s as usize] + (x >> nb) - f) as usize])
    }
}
pub fn write_norm(w: &mut W, n: &[u16; A]) {
    let last = (0..A).rev().find(|&i| n[i] > 0).map_or(0, |i| i + 1);
    w.put(last as u64, 7);
    for &x in &n[..last] {
        let v = u32::from(x) + 1;
        let b = 31 - v.leading_zeros();
        w.put(u64::from(b), 4);
        w.put(u64::from(v - (1 << b)), b);
    }
}
pub fn read_norm(d: &[u8], r: &mut R) -> [u16; A] {
    let mut n = [0u16; A];
    r.refill(d);
    let last = (r.get(7) as usize).min(A);
    let mut left = N as u32;
    for x in &mut n[..last] {
        r.refill(d);
        let b = (r.get(4) as u32).min(10);
        let v = ((1u32 << b) + r.get(b) as u32 - 1).min(left);
        left -= v;
        *x = v as u16;
    }
    n
}
