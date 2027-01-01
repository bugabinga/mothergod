//! Length-limited canonical Huffman, one-lookup decode.
use crate::bits::{R, W};
pub const MAXL: u32 = 11;
pub type Lens = [u8; 256];
pub type Hist = [u32; 256];
pub fn lens(h: &Hist) -> Lens {
    let mut l = [0u8; 256];
    let mut syms: Vec<usize> = (0..256).filter(|&i| h[i] > 0).collect();
    if syms.is_empty() {
        return l;
    }
    if syms.len() == 1 {
        l[syms[0]] = 1;
        return l;
    }
    syms.sort_by_key(|&i| h[i]);
    let n = syms.len();
    let mut w: Vec<u64> = syms.iter().map(|&i| u64::from(h[i])).collect();
    let mut parent = vec![0usize; 2 * n - 1];
    let (mut a, mut b) = (0, n);
    for k in n..2 * n - 1 {
        let mut s = 0;
        for _ in 0..2 {
            let take = if a < n && (b >= k || w[a] <= w[b]) {
                a += 1;
                a - 1
            } else {
                b += 1;
                b - 1
            };
            parent[take] = k;
            s += w[take];
        }
        w.push(s);
    }
    let mut depth = vec![0u32; 2 * n - 1];
    for k in (0..2 * n - 2).rev() {
        depth[k] = depth[parent[k]] + 1;
    }
    for i in 0..n {
        l[syms[i]] = depth[i].min(MAXL) as u8;
    }
    let full = 1i64 << MAXL;
    let mut k: i64 = syms.iter().map(|&i| full >> l[i]).sum();
    while k > full {
        let i = *syms
            .iter()
            .filter(|&&i| u32::from(l[i]) < MAXL)
            .max_by_key(|&&i| (l[i], std::cmp::Reverse(h[i])))
            .unwrap();
        k -= full >> (l[i] + 1);
        l[i] += 1;
    }
    for &i in syms.iter().rev() {
        while l[i] > 1 && k + (full >> l[i]) <= full {
            k += full >> l[i];
            l[i] -= 1;
        }
    }
    l
}
pub fn cost(h: &Hist, l: &Lens) -> u64 {
    (0..256).map(|i| u64::from(h[i]) * u64::from(l[i])).sum()
}
pub fn codes(l: &Lens) -> [(u16, u8); 256] {
    let mut c = [0u32; 16];
    for &x in l {
        c[x as usize] += 1;
    }
    c[0] = 0;
    let mut f = [0u32; 16];
    let mut code = 0;
    for b in 1..16 {
        code = (code + c[b - 1]) << 1;
        f[b] = code;
    }
    let mut o = [(0, 0); 256];
    for s in 0..256 {
        let n = l[s];
        if n > 0 {
            let c = f[n as usize];
            f[n as usize] += 1;
            o[s] = ((c as u16).reverse_bits() >> (16 - n), n);
        }
    }
    o
}
/// Entry: symbol in the low byte, length above it. Fixed size so a masked index needs no check.
pub type Table = [u16; 1 << MAXL];
pub fn table(l: &Lens) -> Table {
    let c = codes(l);
    let mut t = [0u16; 1 << MAXL];
    for s in 0..256 {
        let (code, n) = c[s];
        if n > 0 {
            let mut i = code as usize;
            while i < 1 << MAXL {
                t[i] = s as u16 | u16::from(n) << 8;
                i += 1 << n;
            }
        }
    }
    t
}
/// Lengths as nibbles; 12 and 14 are zero runs, 13 repeats the last length.
pub fn write_lens(w: &mut W, l: &Lens) {
    let mut i = 0;
    while i < 256 {
        let mut r = 1;
        while i + r < 256 && l[i + r] == l[i] {
            r += 1;
        }
        if l[i] == 0 && r >= 19 {
            let k = (r - 19).min(255);
            w.put(14, 4);
            w.put(k as u64, 8);
            i += k + 19;
        } else if l[i] == 0 && r >= 3 {
            let k = (r - 3).min(15);
            w.put(12, 4);
            w.put(k as u64, 4);
            i += k + 3;
        } else if i > 0 && l[i] == l[i - 1] && r >= 3 {
            let k = (r - 3).min(3);
            w.put(13, 4);
            w.put(k as u64, 2);
            i += k + 3;
        } else {
            w.put(u64::from(l[i]), 4);
            i += 1;
        }
    }
}
pub fn read_lens(d: &[u8], r: &mut R) -> Lens {
    let mut l = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        r.refill(d);
        let (v, n) = match r.get(4) {
            14 => (0, 19 + r.get(8) as usize),
            12 => (0, 3 + r.get(4) as usize),
            13 => (if i > 0 { l[i - 1] } else { 0 }, 3 + r.get(2) as usize),
            v => (v as u8, 1),
        };
        for _ in 0..n {
            if i < 256 {
                l[i] = v;
                i += 1;
            }
        }
    }
    l
}
pub fn lens_bits(l: &Lens) -> u64 {
    let mut w = W::new();
    write_lens(&mut w, l);
    w.finish().len() as u64 * 8
}
