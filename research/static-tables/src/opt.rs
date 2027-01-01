//! A forward DP parse priced by the static tables themselves: statistics of the
//! previous pass over the same 256 KiB become the prices of the next.
use crate::block::{self, Fmt, LLC, MLC, OFC, Reps, Seq};

const NONE: u32 = u32::MAX;
const PB: usize = 1 << 18;
const NICE: usize = 384;

struct Bt {
    head: Vec<u32>,
    head3: Vec<u32>,
    link: Vec<[u32; 2]>,
}
impl Bt {
    /// Every match at `i` longer than all nearer-visited ones, lengths ascending.
    fn find(&mut self, d: &[u8], i: usize, depth: usize, window: usize, out: &mut Vec<(u32, u32)>) {
        let n = d.len();
        if i + 8 > n {
            return;
        }
        let v = u32::from_le_bytes(*d[i..].first_chunk().unwrap());
        let h3 = ((v << 8).wrapping_mul(506_832_829) >> 16) as usize;
        let c3 = self.head3[h3];
        self.head3[h3] = i as u32;
        let h = (v.wrapping_mul(2_654_435_761) >> 14) as usize;
        let mut cur = self.head[h];
        self.head[h] = i as u32;
        let lim = n.min(i + NICE);
        let mut best = 2;
        if c3 != NONE && i - (c3 as usize) < 1 << 15 {
            let l = common(d, c3 as usize, i, 0, lim);
            if l == 3 {
                out.push((3, i as u32 - c3));
                best = 3;
            }
        }
        let (mut lo, mut hi) = ((i, 1usize), (i, 0usize));
        let (mut cl, mut ch) = (0, 0);
        let mut k = 0;
        // `lo` and `hi` are the open link each chain hangs its next node on.
        let (mut less, mut more) = (NONE, NONE);
        let mut first = [true, true];
        while cur != NONE && k < depth {
            let c = cur as usize;
            if i - c > window {
                break;
            }
            let l = common(d, c, i, cl.min(ch), lim);
            if l > best {
                best = l;
                out.push((l as u32, (i - c) as u32));
            }
            let ch_links = self.link[c];
            if i + l >= lim {
                // equal as far as compared: take its place in the tree
                let (a, b) = (ch_links[0], ch_links[1]);
                if first[0] {
                    less = a;
                    first[0] = false;
                } else {
                    self.link[lo.0][lo.1] = a;
                }
                if first[1] {
                    more = b;
                    first[1] = false;
                } else {
                    self.link[hi.0][hi.1] = b;
                }
                self.link[i] = [less, more];
                return;
            }
            if d[c + l] < d[i + l] {
                if first[0] {
                    less = cur;
                    first[0] = false;
                } else {
                    self.link[lo.0][lo.1] = cur;
                }
                lo = (c, 1);
                cl = l;
                cur = ch_links[1];
            } else {
                if first[1] {
                    more = cur;
                    first[1] = false;
                } else {
                    self.link[hi.0][hi.1] = cur;
                }
                hi = (c, 0);
                ch = l;
                cur = ch_links[0];
            }
            k += 1;
        }
        if !first[0] {
            self.link[lo.0][lo.1] = NONE;
        }
        if !first[1] {
            self.link[hi.0][hi.1] = NONE;
        }
        self.link[i] = [less, more];
    }
}
#[inline(always)]
fn common(d: &[u8], a: usize, b: usize, from: usize, lim: usize) -> usize {
    let n = lim - b;
    let (x, y) = (&d[a..a + n], &d[b..b + n]);
    let mut k = from.min(n);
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

struct Prices {
    lit: Vec<[f32; 256]>,
    map: [u8; 256],
    ll: [[f32; 64]; LLC],
    of: [[f32; 64]; OFC],
    ml: [[f32; 64]; MLC],
    low: [f32; 16],
    dense: bool,
    lag: usize,
}
impl Prices {
    fn of(d: &[u8], start: usize, seqs: &[Seq], trail: usize, reps: Reps, fmt: Fmt) -> Self {
        let s = block::stats(d, start, seqs, trail, reps, fmt);
        let dense = fmt != Fmt::Fast;
        fn p<const N: usize>(h: &[u32; N]) -> [f32; N] {
            let t: f32 = h.iter().map(|&x| x as f32 + 0.3).sum();
            let mut o = [0.0; N];
            for (o, &x) in o.iter_mut().zip(h) {
                *o = (t / (x as f32 + 0.3)).log2().min(16.0);
            }
            o
        }
        let used = |h: &[u32; 64]| p(h);
        Self {
            lit: s
                .lit
                .iter()
                .map(|h| {
                    let t: u32 = h.iter().sum();
                    let mut o = [0.0f32; 256];
                    for (o, &x) in o.iter_mut().zip(h) {
                        *o = ((t as f32 + 4.0) / (x as f32 + 0.25))
                            .log2()
                            .clamp(0.9, 11.5);
                    }
                    o
                })
                .collect(),
            map: s.map,
            ll: s.ll.map(|h| used(&h)),
            of: s.of.map(|h| used(&h)),
            ml: s.ml.map(|h| used(&h)),
            low: p(&s.low),
            dense,
            lag: s.lag,
        }
    }
    #[inline(always)]
    fn lit(&self, prev: u8, b: u8) -> f32 {
        self.lit[if self.dense {
            self.map[prev as usize] as usize
        } else {
            0
        }][b as usize]
    }
    #[inline(always)]
    fn ll(&self, k: usize, v: u32) -> f32 {
        let (c, _, e) = block::len_code(v);
        self.ll[k][c as usize] + f32::from(e)
    }
    #[inline(always)]
    fn ml(&self, k: usize, v: u32) -> f32 {
        let (c, _, e) = block::len_code(v - 2);
        self.ml[k][c as usize] + f32::from(e)
    }
    #[inline(always)]
    fn dist(&self, k: usize, v: u32) -> f32 {
        let (c, x, e) = block::of_code(v);
        if self.dense && e >= 6 {
            self.of[k][c as usize] + f32::from(e - 4) + self.low[(x & 15) as usize]
        } else {
            self.of[k][c as usize] + f32::from(e)
        }
    }
}

#[derive(Clone, Copy)]
struct Node {
    cost: f32,
    ll: u32,
    len: u32,
    dist: u32,
    pml: u32,
    prep: bool,
    reps: Reps,
}

pub fn parse(d: &[u8], depth: usize, window: usize, passes: usize, fmt: Fmt) -> (Vec<Seq>, usize) {
    let dense = fmt != Fmt::Fast;
    let n = d.len();
    let mut out: Vec<Seq> = Vec::new();
    let mut bt = Bt {
        head: vec![NONE; 1 << 18],
        head3: vec![NONE; 1 << 16],
        link: vec![[NONE; 2]; n],
    };
    let (mut reps, mut carry) = (Reps::new(), 0u32);
    let (mut pml, mut prep) = (0u32, false);
    let mut prices: Option<Prices> = None;
    let mut ms: Vec<(u32, u32)> = Vec::new();
    let mut at: Vec<u32> = Vec::new();
    let mut start = 0;
    let blank = Node {
        cost: f32::INFINITY,
        ll: 0,
        len: 0,
        dist: 0,
        pml: 0,
        prep: false,
        reps,
    };
    let mut nodes: Vec<Node> = Vec::new();
    while start < n {
        let end = n.min(start + PB);
        let m = end - start;
        ms.clear();
        at.clear();
        for i in start..end {
            at.push(ms.len() as u32);
            bt.find(d, i, depth, window, &mut ms);
        }
        at.push(ms.len() as u32);
        let mut cur = Vec::new();
        let mut tail = 0;
        if prices.is_none() {
            let (s, t) = crate::parse::lazy(&d[start..end], 16, 1 << 20, 1);
            prices = Some(Prices::of(d, start, &s, t, reps, fmt));
        }
        for _ in 0..passes {
            let p = prices.as_ref().unwrap();
            nodes.clear();
            nodes.resize(m + 1, blank);
            let k0 = if dense { block::ll_ctx(pml) } else { 0 };
            nodes[0] = Node {
                cost: p.ll(k0, carry),
                ll: carry,
                len: 0,
                dist: 0,
                pml,
                prep,
                reps,
            };
            let mut i = 0;
            while i < m {
                let c = nodes[i];
                if c.cost == f32::INFINITY {
                    i += 1;
                    continue;
                }
                let pos = start + i;
                let kl = if dense { block::ll_ctx(c.pml) } else { 0 };
                let lc = c.cost
                    + p.lit(if pos < p.lag { 0 } else { d[pos - p.lag] }, d[pos])
                    + p.ll(kl, c.ll + 1)
                    - p.ll(kl, c.ll);
                if lc < nodes[i + 1].cost {
                    nodes[i + 1] = Node {
                        cost: lc,
                        ll: c.ll + 1,
                        len: 0,
                        ..c
                    };
                }
                let ko = if dense {
                    block::of_ctx(c.ll, c.prep)
                } else {
                    0
                };
                let room = m - i;
                let mut relax = |from: usize, to: usize, dist: u32, slot: Option<usize>| {
                    let base = c.cost
                        + match slot {
                            Some(s) => p.of[ko][s],
                            None => p.dist(ko, dist),
                        };
                    let km = if dense {
                        block::ml_ctx(slot.is_some(), dist)
                    } else {
                        0
                    };
                    let mut r = c.reps;
                    match slot {
                        Some(s) => {
                            r.promote(s);
                        }
                        None => r.front(dist),
                    }
                    let mut go = |l: usize| {
                        let c2 = base
                            + p.ml(km, l as u32)
                            + p.ll(if dense { block::ll_ctx(l as u32) } else { 0 }, 0);
                        if c2 < nodes[i + l].cost {
                            nodes[i + l] = Node {
                                cost: c2,
                                ll: 0,
                                len: l as u32,
                                dist,
                                pml: l as u32,
                                prep: slot.is_some(),
                                reps: r,
                            };
                        }
                    };
                    if to > 128 {
                        go(to);
                        for l in from..from.max(20) {
                            go(l);
                        }
                    } else {
                        for l in from..=to {
                            go(l);
                        }
                    }
                };
                let mut top = 0;
                for s in 0..3 {
                    let dist = c.reps.0[s] as usize;
                    if dist > pos || dist == 0 || (s > 0 && c.reps.0[..s].contains(&c.reps.0[s])) {
                        continue;
                    }
                    let l = common(d, pos - dist, pos, 0, end.min(pos + 65000));
                    if l >= 2 {
                        relax(2, l.min(room), dist as u32, Some(s));
                        top = top.max(l);
                    }
                }
                let mut from = 2;
                for &(l, dist) in &ms[at[i] as usize..at[i + 1] as usize] {
                    let mut l = l as usize;
                    if l >= NICE {
                        l = common(d, pos - dist as usize, pos, l, end.min(pos + 65000));
                    }
                    let l = l.min(room);
                    if l <= from {
                        continue;
                    }
                    let slot = c.reps.0.iter().position(|&r| r == dist);
                    if slot.is_none() {
                        relax(from + 1, l, dist, None);
                    }
                    from = l;
                    top = top.max(l);
                }
                // Inside a long match only its end is worth a visit.
                i += if top >= NICE { top.min(room) } else { 1 };
            }
            cur.clear();
            let mut e = m;
            tail = nodes[m].ll as usize;
            let mut first = carry as usize;
            if nodes[m].len == 0 {
                e -= (nodes[m].ll as usize).min(m);
            }
            let mut path = Vec::new();
            while e > 0 {
                let x = nodes[e];
                path.push((e, x));
                let b = e - x.len as usize;
                let y = nodes[b];
                e = if y.len == 0 {
                    b - (y.ll as usize).min(b)
                } else {
                    b
                };
            }
            let mut pos = 0;
            for (e, x) in path.into_iter().rev() {
                let b = e - x.len as usize;
                cur.push(Seq {
                    ll: (b - pos + first) as u32,
                    ml: x.len,
                    dist: x.dist,
                });
                first = 0;
                pos = e;
            }
            if cur.is_empty() {
                tail = m + carry as usize;
            }
            let mut view = cur.clone();
            if let Some(s) = view.first_mut() {
                s.ll -= carry;
            }
            prices = Some(Prices::of(
                d,
                start,
                &view,
                if cur.is_empty() { m } else { tail },
                reps,
                fmt,
            ));
        }
        let l = nodes[m];
        for s in &cur {
            match reps.0.iter().position(|&r| r == s.dist) {
                Some(k) => {
                    reps.promote(k);
                }
                None => reps.front(s.dist),
            }
        }
        carry = tail as u32;
        pml = l.pml;
        prep = l.prep;
        out.append(&mut cur);
        start = end;
    }
    (out, carry as usize)
}
