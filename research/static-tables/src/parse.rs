//! Encoder-side parses: a one-probe hash parse, a lazy hash-chain parse, and the crate's own.
use crate::block::{Reps, Seq};
use mothergod::lz::{Reach, Token};

#[inline(always)]
fn rd4(d: &[u8], i: usize) -> u32 {
    d[i..]
        .first_chunk::<4>()
        .map_or(0, |c| u32::from_le_bytes(*c))
}
#[inline(always)]
fn rd8(d: &[u8], i: usize) -> u64 {
    d[i..]
        .first_chunk::<8>()
        .map_or(0, |c| u64::from_le_bytes(*c))
}
#[inline(always)]
fn common(d: &[u8], a: usize, b: usize, lim: usize) -> usize {
    let n = lim - b;
    let (x, y) = (&d[a..a + n], &d[b..b + n]);
    let mut k = 0;
    while let (Some(p), Some(q)) = (x[k..].first_chunk::<8>(), y[k..].first_chunk::<8>()) {
        let v = u64::from_le_bytes(*p) ^ u64::from_le_bytes(*q);
        if v != 0 {
            return k + (v.trailing_zeros() >> 3) as usize;
        }
        k += 8;
    }
    while k < n && x[k] == y[k] {
        k += 1;
    }
    k
}
const MAXM: usize = 65535;

/// zstd's `fast` shape: one 5-byte hash probe a position, a repeat probe one ahead, steps that grow on misses.
pub fn fast<const LOG: u32, const SIZE: usize>(d: &[u8]) -> (Vec<Seq>, usize) {
    let mut t: Box<[u32; SIZE]> = vec![0u32; SIZE].into_boxed_slice().try_into().unwrap();
    let hash =
        |v: u64| ((v << 24).wrapping_mul(889_523_592_379) >> (64 - LOG)) as usize & (SIZE - 1);
    let mut out = Vec::with_capacity(d.len() / 16);
    let n = d.len();
    if n < 16 {
        return (out, n);
    }
    let stop = n - 12;
    let (mut i, mut anchor, mut rep) = (1usize, 0usize, 1usize);
    while i < stop {
        let v = rd8(d, i);
        let h = hash(v);
        let c = t[h] as usize;
        t[h] = i as u32;
        let (s, m, l);
        if i + 1 > rep && rd4(d, i + 1) == rd4(d, i + 1 - rep) {
            s = i + 1;
            m = s - rep;
            l = 4 + common(d, m + 4, s + 4, n.min(s + MAXM));
        } else if c > 0 && rd4(d, c) == v as u32 {
            let (mut a, mut b) = (c, i);
            let f = 4 + common(d, c + 4, i + 4, n.min(i + MAXM - 64));
            let mut back = 0;
            while b > anchor && a > 0 && back < 60 && d[a - 1] == d[b - 1] {
                a -= 1;
                b -= 1;
                back += 1;
            }
            s = b;
            m = a;
            l = f + back;
        } else {
            i += 1 + ((i - anchor) >> 7);
            continue;
        }
        rep = s - m;
        out.push(Seq {
            ll: (s - anchor) as u32,
            ml: l as u32,
            dist: rep as u32,
        });
        i = s + l;
        anchor = i;
        if i < stop {
            let k = i - 2;
            t[hash(rd8(d, k))] = k as u32;
        }
    }
    (out, n - anchor)
}

/// Hash chains, `depth` candidates, and a lazy choice priced as zstd's `lazy2` does.
pub fn lazy(d: &[u8], depth: usize, window: usize, steps: usize) -> (Vec<Seq>, usize) {
    const HL: u32 = 17;
    let n = d.len();
    let mut out = Vec::with_capacity(n / 12);
    if n < 16 {
        return (out, n);
    }
    let mut head = vec![0u32; 1 << HL];
    let mut prev = vec![0u32; n + 1];
    let stop = n - 12;
    let mut ins = 0usize;
    let (mut i, mut anchor) = (0usize, 0usize);
    let mut reps = Reps::new();
    let hash = |i: usize| (rd4(d, i).wrapping_mul(2_654_435_761) >> (32 - HL)) as usize;
    let gain = |l: usize, o: usize| {
        if l == 0 {
            i64::MIN
        } else {
            4 * l as i64 - i64::from(usize::BITS - o.leading_zeros())
        }
    };
    let mut find = |i: usize, reps: &Reps| -> (usize, usize, i64) {
        while ins <= i {
            let h = hash(ins);
            prev[ins] = head[h];
            head[h] = ins as u32 + 1;
            ins += 1;
        }
        let lim = n.min(i + MAXM);
        let mut b = (0, 0, i64::MIN);
        for &r in &reps.0 {
            let r = r as usize;
            if r <= i && rd4(d, i - r) & 0xFF_FFFF == rd4(d, i) & 0xFF_FFFF {
                let l = common(d, i - r, i, lim);
                let g = gain(l, 1);
                if l >= 3 && g > b.2 {
                    b = (l, r, g);
                }
            }
        }
        let mut c = prev[i] as usize;
        let mut k = 0;
        let mut bl = 3;
        while c > 0 && k < depth {
            let p = c - 1;
            if i - p > window {
                break;
            }
            if i + bl < n && d[p + bl] == d[i + bl] && rd4(d, p) == rd4(d, i) {
                let l = common(d, p, i, lim);
                if l > bl {
                    bl = l;
                    let g = gain(l, i - p);
                    if g > b.2 {
                        b = (l, i - p, g);
                    }
                    if l > 512 {
                        break;
                    }
                }
            }
            c = prev[p] as usize;
            k += 1;
        }
        b
    };
    while i < stop {
        let mut b = find(i, &reps);
        if b.0 == 0 {
            i += 1 + ((i - anchor) >> 8);
            continue;
        }
        let mut s = i;
        let mut k = 1;
        while k <= steps && b.0 < 256 && s + k < stop {
            let c = find(s + k, &reps);
            if c.0 > 0 && c.2 > b.2 + 4 * k as i64 {
                b = c;
                s += k;
                k = 1;
            } else {
                k += 1;
            }
        }
        let (mut l, o) = (b.0, b.1);
        while s > anchor && s > o && l < MAXM && d[s - 1] == d[s - 1 - o] {
            s -= 1;
            l += 1;
        }
        match reps.0.iter().position(|&x| x as usize == o) {
            Some(k) => {
                reps.promote(k);
            }
            None => reps.front(o as u32),
        }
        out.push(Seq {
            ll: (s - anchor) as u32,
            ml: l as u32,
            dist: o as u32,
        });
        i = s + l;
        anchor = i;
    }
    (out, n - anchor)
}

/// The crate's priced parse, its tokens folded into sequences.
pub fn own(d: &[u8], reach: Reach, rounds: usize) -> (Vec<Seq>, usize) {
    let mut out = Vec::new();
    let mut ll = 0;
    let mut reps = Reps::new();
    for t in mothergod::lz::parse_rounds(d, reach, rounds) {
        match t {
            Token::Literal(_) => ll += 1,
            Token::Match { len, distance } => {
                reps.front(distance.get());
                out.push(Seq {
                    ll,
                    ml: len,
                    dist: distance.get(),
                });
                ll = 0;
            }
            Token::Rep { len, slot } => {
                let dist = reps.promote(slot as usize);
                out.push(Seq { ll, ml: len, dist });
                ll = 0;
            }
        }
    }
    (out, ll as usize)
}
