//! One frame's blocks: LZ sequences under static tables.
//! `Fast`: order-0 Huffman literals in four streams, three tANS tables.
//! `Dense`: literals under up to 16 Huffman tables picked by the previous output byte,
//! sequence tables picked by what was just decoded, and a table for a distance's low 4 bits.
use crate::bits::{R, W};
use crate::huff::{self, Table};
use crate::tans::{self, Dec, Enc, N};

#[derive(Clone, Copy, Debug, Default)]
pub struct Seq {
    pub ll: u32,
    pub ml: u32,
    pub dist: u32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fmt {
    Fast,
    Dense,
    Lag,
}

/// Lengths: 16 direct codes, then a bucket with one mantissa bit.
pub fn len_code(v: u32) -> (u8, u32, u8) {
    if v < 16 {
        return (v as u8, 0, 0);
    }
    let b = 31 - v.leading_zeros();
    let half = (v >> (b - 1)) & 1;
    (
        (16 + 2 * (b - 4) + half) as u8,
        v & ((1 << (b - 1)) - 1),
        (b - 1) as u8,
    )
}
fn len_info(c: u8) -> (u32, u8) {
    let c = u32::from(c);
    if c < 16 {
        return (c, 0);
    }
    let b = (c - 16) / 2 + 4;
    if b > 20 {
        return (0, 0);
    }
    ((2 + (c & 1)) << (b - 1), (b - 1) as u8)
}
fn ml_info(c: u8) -> (u32, u8) {
    let (b, e) = len_info(c);
    (b + 2, e)
}
/// 0 to 2 name a repeat slot, 3 distance 1, then a bucket with one mantissa bit.
pub fn of_code(d: u32) -> (u8, u32, u8) {
    if d == 1 {
        return (3, 0, 0);
    }
    let b = 31 - d.leading_zeros();
    let half = (d >> (b - 1)) & 1;
    (
        (3 + 2 * b + half) as u8,
        d & ((1 << (b - 1)) - 1),
        (b - 1) as u8,
    )
}
fn of_info(c: u8) -> (u32, u8) {
    let c = u32::from(c);
    if c < 3 {
        return (c, 0);
    }
    if c < 5 {
        return (4, 0);
    }
    let b = (c - 3) / 2;
    if b > 24 {
        return (4, 0);
    }
    (((2 + ((c - 3) & 1)) << (b - 1)) + 3, (b - 1) as u8)
}
fn low_info(c: u8) -> (u32, u8) {
    (u32::from(c & 15), 0)
}

#[derive(Clone, Copy)]
pub struct Reps(pub [u32; 3]);
impl Reps {
    pub fn new() -> Self {
        Self([1, 4, 8])
    }
    #[inline(always)]
    pub fn front(&mut self, d: u32) {
        self.0 = [d, self.0[0], self.0[1]];
    }
    #[inline(always)]
    pub fn promote(&mut self, s: usize) -> u32 {
        let [a, b, c] = self.0;
        match s {
            0 => a,
            1 => {
                self.0 = [b, a, c];
                b
            }
            _ => {
                self.0 = [c, a, b];
                c
            }
        }
    }
}

pub const LLC: usize = 3;
pub const OFC: usize = 4;
pub const MLC: usize = 4;
#[inline(always)]
pub fn ll_ctx(prev_ml: u32) -> usize {
    if prev_ml < 6 {
        0
    } else if prev_ml < 16 {
        1
    } else {
        2
    }
}
#[inline(always)]
pub fn of_ctx(ll: u32, prev_rep: bool) -> usize {
    usize::from(ll == 0) + 2 * usize::from(prev_rep)
}
#[inline(always)]
pub fn ml_ctx(rep: bool, d: u32) -> usize {
    if rep {
        0
    } else if d < 1 << 8 {
        1
    } else if d < 1 << 14 {
        2
    } else {
        3
    }
}

struct Coded {
    c: [u8; 4],
    x: [(u32, u8); 3],
    k: [usize; 3],
    low: bool,
}

fn put3(o: &mut Vec<u8>, v: usize) {
    o.extend_from_slice(&(v as u32).to_le_bytes()[..3]);
}
fn get3(d: &[u8], p: &mut usize) -> Option<usize> {
    let s = d.get(*p..*p + 3)?;
    *p += 3;
    Some(s[0] as usize | (s[1] as usize) << 8 | (s[2] as usize) << 16)
}

/// `src` is the whole frame's bytes, `start..` what `seqs` then `trail` literals cover.
pub fn encode_block(
    src: &[u8],
    start: usize,
    seqs: &[Seq],
    trail: usize,
    fmt: Fmt,
    reps: &mut Reps,
    out: &mut Vec<u8>,
) {
    let dense = fmt != Fmt::Fast;
    let mut lits = Vec::new();
    let mut at = Vec::new();
    let mut p = start;
    let mut coded = Vec::with_capacity(seqs.len());
    let (mut pml, mut prep) = (0u32, false);
    let mut take = |p: usize, n: usize| {
        for i in p..p + n {
            lits.push(src[i]);
            if dense {
                at.push(i);
            }
        }
    };
    for s in seqs {
        take(p, s.ll as usize);
        p += (s.ll + s.ml) as usize;
        let (lc, lx, lb) = len_code(s.ll);
        let (mc, mx, mb) = len_code(s.ml - 2);
        let slot = reps.0.iter().position(|&d| d == s.dist);
        let (oc, mut ox, mut ob) = match slot {
            Some(i) => {
                reps.promote(i);
                (i as u8, 0, 0)
            }
            None => {
                reps.front(s.dist);
                of_code(s.dist)
            }
        };
        let low = dense && ob >= 6;
        let mut lo = 0;
        if low {
            lo = (ox & 15) as u8;
            ox >>= 4;
            ob -= 4;
        }
        let k = if dense {
            [
                ll_ctx(pml),
                of_ctx(s.ll, prep),
                ml_ctx(slot.is_some(), s.dist),
            ]
        } else {
            [0; 3]
        };
        coded.push(Coded {
            c: [lc, oc, mc, lo],
            x: [(lx, lb), (ox, ob), (mx, mb)],
            k,
            low,
        });
        pml = s.ml;
        prep = slot.is_some();
    }
    take(p, trail);
    p += trail;
    let lagged = |lag: usize| -> Vec<u8> {
        at.iter()
            .map(|&i| if i < lag { 0 } else { src[i - lag] })
            .collect()
    };
    let lit = match fmt {
        Fmt::Fast => encode_lits(&lits),
        _ if lits.is_empty() => Vec::new(),
        Fmt::Dense => encode_ctx_lits(&lits, &lagged(1)),
        Fmt::Lag => (1..=4)
            .map(|lag| {
                let mut o = vec![lag as u8];
                o.extend(encode_ctx_lits(&lits, &lagged(lag)));
                o
            })
            .min_by_key(Vec::len)
            .unwrap(),
    };
    let mut w = W::new();
    if !seqs.is_empty() {
        let (nl, no, nm) = if dense { (LLC, OFC, MLC) } else { (1, 1, 1) };
        let mut hl = vec![[0u32; 64]; nl];
        let mut ho = vec![[0u32; 64]; no];
        let mut hm = vec![[0u32; 64]; nm];
        let mut hw = [0u32; 64];
        for c in &coded {
            hl[c.k[0]][c.c[0] as usize] += 1;
            ho[c.k[1]][c.c[1] as usize] += 1;
            hm[c.k[2]][c.c[2] as usize] += 1;
            if c.low {
                hw[c.c[3] as usize] += 1;
            }
        }
        let mut mk = |h: &tans::Hist| {
            let n = tans::norm(h);
            tans::write_norm(&mut w, &n);
            Enc::new(&n)
        };
        let el: Vec<_> = hl.iter().map(&mut mk).collect();
        let eo: Vec<_> = ho.iter().map(&mut mk).collect();
        let em: Vec<_> = hm.iter().map(&mut mk).collect();
        let ew = dense.then(|| mk(&hw));
        let mut st = [N as u32; 4];
        let mut bits = Vec::with_capacity(coded.len() * 7);
        for c in coded.iter().rev() {
            if c.low {
                st[3] = ew.as_ref().unwrap().step(st[3], c.c[3], &mut bits);
            }
            st[2] = em[c.k[2]].step(st[2], c.c[2], &mut bits);
            st[1] = eo[c.k[1]].step(st[1], c.c[1], &mut bits);
            st[0] = el[c.k[0]].step(st[0], c.c[0], &mut bits);
            for x in c.x.iter().rev() {
                bits.push(*x);
            }
        }
        for s in st.iter().rev() {
            bits.push((s - N as u32, tans::LOG as u8));
        }
        for (v, n) in bits.into_iter().rev() {
            w.put(u64::from(v), u32::from(n));
        }
    }
    let seq = w.finish();
    let n = p - start;
    if lit.len() + seq.len() >= n {
        out.push(0);
        put3(out, n);
        out.extend_from_slice(&src[start..p]);
        return;
    }
    out.push(1 + fmt as u8);
    for v in [n, lits.len(), seqs.len(), lit.len(), seq.len()] {
        put3(out, v);
    }
    out.extend_from_slice(&lit);
    out.extend_from_slice(&seq);
}

fn encode_lits(l: &[u8]) -> Vec<u8> {
    if l.is_empty() {
        return Vec::new();
    }
    let mut h = [0u32; 256];
    for &b in l {
        h[b as usize] += 1;
    }
    let ln = huff::lens(&h);
    let c = huff::codes(&ln);
    let mut w = W::new();
    huff::write_lens(&mut w, &ln);
    let head = w.finish();
    if l.len() < 64 || head.len() + (huff::cost(&h, &ln) / 8) as usize + 9 >= l.len() {
        let mut o = vec![0];
        o.extend_from_slice(l);
        return o;
    }
    let q = l.len().div_ceil(4);
    let mut o = vec![1];
    put3(&mut o, head.len());
    o.extend_from_slice(&head);
    let parts: Vec<Vec<u8>> = l
        .chunks(q)
        .map(|s| {
            let mut w = W::new();
            for &b in s {
                let (v, n) = c[b as usize];
                w.put(u64::from(v), u32::from(n));
            }
            w.finish()
        })
        .collect();
    for p in &parts[..3] {
        put3(&mut o, p.len());
    }
    for p in &parts {
        o.extend_from_slice(p);
    }
    o
}

fn ent(h: &huff::Hist) -> f64 {
    let t: u32 = h.iter().sum();
    if t == 0 {
        return 0.0;
    }
    let t = f64::from(t);
    let mut s = t * t.log2();
    let mut k = 0;
    for &x in h {
        if x > 0 {
            k += 1;
            s -= f64::from(x) * f64::from(x).log2();
        }
    }
    s + 20.0 + 4.0 * f64::from(k)
}

/// Up to 16 tables over the 256 previous bytes, merged while a merge pays for its header.
fn cluster(l: &[u8], ctx: &[u8]) -> (Vec<huff::Hist>, [u8; 256]) {
    let mut h = vec![[0u32; 256]; 256];
    let mut n = [0u32; 256];
    for (&b, &c) in l.iter().zip(ctx) {
        h[c as usize][b as usize] += 1;
        n[c as usize] += 1;
    }
    let mut by: Vec<usize> = (0..256).filter(|&i| n[i] > 0).collect();
    by.sort_by_key(|&i| std::cmp::Reverse(n[i]));
    let mut map = [0u8; 256];
    let mut t: Vec<huff::Hist> = Vec::new();
    let mut e: Vec<f64> = Vec::new();
    let add = |a: &huff::Hist, b: &huff::Hist| {
        let mut o = *a;
        for (x, y) in o.iter_mut().zip(b) {
            *x += y;
        }
        o
    };
    for &c in &by {
        let own = ent(&h[c]);
        let mut best = (own, usize::MAX);
        for (i, x) in t.iter().enumerate() {
            let d = ent(&add(x, &h[c])) - e[i];
            if d < best.0 || best.1 == usize::MAX && t.len() >= 32 {
                best = (d, i);
            }
        }
        if best.1 == usize::MAX {
            map[c] = t.len() as u8;
            t.push(h[c]);
            e.push(own);
        } else {
            let i = best.1;
            t[i] = add(&t[i], &h[c]);
            e[i] = ent(&t[i]);
            map[c] = i as u8;
        }
    }
    loop {
        let mut best = (if t.len() > 16 { f64::INFINITY } else { 0.0 }, 0, 0);
        for i in 0..t.len() {
            for j in i + 1..t.len() {
                let d = ent(&add(&t[i], &t[j])) - e[i] - e[j];
                if d < best.0 {
                    best = (d, i, j);
                }
            }
        }
        let (_, i, j) = best;
        if j == 0 {
            break;
        }
        t[i] = add(&t[i], &t[j]);
        e[i] = ent(&t[i]);
        t.remove(j);
        e.remove(j);
        for m in &mut map {
            if *m as usize == j {
                *m = i as u8;
            } else if *m as usize > j {
                *m -= 1;
            }
        }
    }
    (t, map)
}
fn encode_ctx_lits(l: &[u8], ctx: &[u8]) -> Vec<u8> {
    let (t, map) = cluster(l, ctx);
    let mut w = W::new();
    w.put(t.len() as u64 - 1, 4);
    let mut i = 0;
    while i < 256 {
        let mut r = 1;
        while i + r < 256 && r < 16 && map[i + r] == map[i] {
            r += 1;
        }
        w.put(u64::from(map[i]), 4);
        w.put(r as u64 - 1, 4);
        i += r;
    }
    let c: Vec<_> = t
        .iter()
        .map(|h| {
            let ln = huff::lens(h);
            huff::write_lens(&mut w, &ln);
            huff::codes(&ln)
        })
        .collect();
    for (&b, &p) in l.iter().zip(ctx) {
        let (v, n) = c[map[p as usize] as usize][b as usize];
        w.put(u64::from(v), u32::from(n));
    }
    w.finish()
}

const SLACK: usize = 32;
/// Scratch a decoder reuses across blocks.
pub struct Scratch {
    lits: Vec<u8>,
}
impl Scratch {
    pub fn new() -> Self {
        Self { lits: Vec::new() }
    }
}

pub fn decode_frame(d: &[u8], out: &mut [u8]) -> Option<()> {
    let mut s = Scratch::new();
    let mut reps = Reps::new();
    let (mut p, mut op) = (0, 0);
    while op < out.len() {
        let mode = *d.get(p)?;
        p += 1;
        let n = get3(d, &mut p)?;
        if n > out.len() - op {
            return None;
        }
        if mode == 0 {
            out[op..op + n].copy_from_slice(d.get(p..p + n)?);
            p += n;
            op += n;
            continue;
        }
        let nlit = get3(d, &mut p)?;
        let nseq = get3(d, &mut p)?;
        let ls = get3(d, &mut p)?;
        let ss = get3(d, &mut p)?;
        if nlit > n {
            return None;
        }
        let lit = d.get(p..p + ls)?;
        p += ls;
        let seq = d.get(p..p + ss)?;
        p += ss;
        if mode == 1 {
            decode_lits(lit, nlit, &mut s.lits)?;
            exec_fast(seq, nseq, &s.lits, nlit, out, op, op + n, &mut reps)?;
        } else {
            let (lag, lit) = if mode == 3 {
                match lit.split_first() {
                    Some((&l, r)) => (l as usize, r),
                    None => (1, lit),
                }
            } else {
                (1, lit)
            };
            if !(1..=4).contains(&lag) {
                return None;
            }
            exec_dense(lit, seq, nseq, out, op, op + n, &mut reps, lag)?;
        }
        op += n;
    }
    Some(())
}

fn decode_lits(d: &[u8], n: usize, o: &mut Vec<u8>) -> Option<()> {
    if o.len() < n + SLACK {
        o.resize(n + SLACK, 0);
    }
    if n == 0 {
        return Some(());
    }
    if d[0] == 0 {
        o[..n].copy_from_slice(d.get(1..1 + n)?);
        return Some(());
    }
    let mut p = 1;
    let hl = get3(d, &mut p)?;
    let mut r = R::new();
    let t = huff::table(&huff::read_lens(d.get(p..p + hl)?, &mut r));
    p += hl;
    let (a, b, c) = (get3(d, &mut p)?, get3(d, &mut p)?, get3(d, &mut p)?);
    let (s0, rest) = d.get(p..)?.split_at_checked(a)?;
    let (s1, rest) = rest.split_at_checked(b)?;
    let (s2, s3) = rest.split_at_checked(c)?;
    let q = n.div_ceil(4);
    let (o0, rest) = o[..n].split_at_mut(q);
    let (o1, rest) = rest.split_at_mut_checked(q)?;
    let (o2, o3) = rest.split_at_mut_checked(q)?;
    let mut r = [R::new(); 4];
    let s = [s0, s1, s2, s3];
    let m = o3.len() / 5;
    #[inline(always)]
    fn five(r: &mut R, d: &[u8], t: &Table, o: &mut [u8; 5]) {
        r.refill(d);
        for x in o {
            let e = t[r.peek(huff::MAXL) as usize];
            r.skip(u32::from(e >> 8));
            *x = e as u8;
        }
    }
    let (c0, c1, c2, c3) = (
        o0.as_chunks_mut::<5>().0,
        o1.as_chunks_mut::<5>().0,
        o2.as_chunks_mut::<5>().0,
        o3.as_chunks_mut::<5>().0,
    );
    for (((x0, x1), x2), x3) in c0.iter_mut().zip(c1).zip(c2).zip(c3) {
        five(&mut r[0], s[0], &t, x0);
        five(&mut r[1], s[1], &t, x1);
        five(&mut r[2], s[2], &t, x2);
        five(&mut r[3], s[3], &t, x3);
    }
    for ((o, r), d) in [o0, o1, o2, o3].into_iter().zip(&mut r).zip(s) {
        for x in &mut o[m * 5..] {
            r.refill(d);
            let e = t[r.peek(huff::MAXL) as usize];
            r.skip(u32::from(e >> 8));
            *x = e as u8;
        }
    }
    Some(())
}

#[inline(always)]
fn cp16(o: &mut [u8], from: usize, to: usize) -> Option<()> {
    let v: [u8; 16] = *o.get(from..)?.first_chunk()?;
    *o.get_mut(to..)?.first_chunk_mut()? = v;
    Some(())
}
/// Copies `ml` bytes from `d` back; `end` is the block's end, writes may run 32 past a copy inside it.
#[inline(always)]
fn copy(o: &mut [u8], op: usize, d: usize, ml: usize, end: usize) -> Option<()> {
    if d == 0 || d > op || ml > end - op {
        return None;
    }
    if op + ml + 32 <= o.len() {
        if d >= 16 {
            cp16(o, op - d, op)?;
            let mut k = 16;
            while k < ml {
                cp16(o, op - d + k, op + k)?;
                k += 16;
            }
            return Some(());
        }
        for k in 0..16 {
            o[op + k] = o[op + k - d];
        }
        let period = (16 / d) * d;
        let mut k = 16; // whole periods back, at least 8 bytes behind
        while k < ml {
            let v: [u8; 8] = *o.get(op + k - period..)?.first_chunk()?;
            *o.get_mut(op + k..)?.first_chunk_mut()? = v;
            k += 8;
        }
        return Some(());
    }
    for k in op..op + ml {
        o[k] = o[k - d];
    }
    Some(())
}

#[allow(clippy::too_many_arguments)]
fn exec_fast(
    d: &[u8],
    nseq: usize,
    lits: &[u8],
    nlit: usize,
    o: &mut [u8],
    mut op: usize,
    end: usize,
    reps: &mut Reps,
) -> Option<()> {
    let mut lp = 0;
    if nseq > 0 {
        let mut r = R::new();
        let tl = tans::dec(&tans::read_norm(d, &mut r), len_info);
        let to = tans::dec(&tans::read_norm(d, &mut r), of_info);
        let tm = tans::dec(&tans::read_norm(d, &mut r), ml_info);
        r.refill(d);
        let mut st = [0usize; 4];
        for s in &mut st {
            *s = r.get(tans::LOG) as usize;
        }
        for _ in 0..nseq {
            let (a, b, c) = (
                tl[st[0] & (N - 1)],
                to[st[1] & (N - 1)],
                tm[st[2] & (N - 1)],
            );
            r.refill(d);
            let ll = a.base as usize + r.get(u32::from(a.extra)) as usize;
            let ov = b.base + r.get(u32::from(b.extra)) as u32;
            let ml = c.base as usize + r.get(u32::from(c.extra)) as usize;
            r.refill(d);
            st[0] = usize::from(a.next) + r.get(u32::from(a.nb)) as usize;
            st[1] = usize::from(b.next) + r.get(u32::from(b.nb)) as usize;
            st[2] = usize::from(c.next) + r.get(u32::from(c.nb)) as usize;
            let dist = if ov < 3 {
                reps.promote(ov as usize)
            } else {
                reps.front(ov - 3);
                ov - 3
            };
            if ll > nlit - lp || ll > end - op {
                return None;
            }
            if ll <= 16 && op + 16 <= o.len() {
                *o.get_mut(op..)?.first_chunk_mut::<16>()? = *lits.get(lp..)?.first_chunk()?;
            } else {
                o[op..op + ll].copy_from_slice(&lits[lp..lp + ll]);
            }
            lp += ll;
            op += ll;
            copy(o, op, dist as usize, ml, end)?;
            op += ml;
        }
    }
    if nlit - lp != end - op {
        return None;
    }
    o[op..end].copy_from_slice(&lits[lp..nlit]);
    Some(())
}
fn exec_dense(
    ld: &[u8],
    d: &[u8],
    nseq: usize,
    o: &mut [u8],
    mut op: usize,
    end: usize,
    reps: &mut Reps,
    lag: usize,
) -> Option<()> {
    let mut lr = R::new();
    let mut map = [0u8; 256];
    let mut t: Vec<Table> = Vec::new();
    if !ld.is_empty() {
        lr.refill(ld);
        let nt = lr.get(4) as usize + 1;
        let mut i = 0;
        while i < 256 {
            lr.refill(ld);
            let v = lr.get(4) as u8;
            let r = lr.get(4) as usize + 1;
            for _ in 0..r {
                if i < 256 {
                    map[i] = v;
                    i += 1;
                }
            }
        }
        for _ in 0..nt {
            t.push(huff::table(&huff::read_lens(ld, &mut lr)));
        }
    }
    t.resize(16, [0; 1 << huff::MAXL]);
    let t: &[Table; 16] = t.as_slice().try_into().ok()?;
    let lit = |lr: &mut R, o: &mut [u8], op: usize, n: usize| -> Option<()> {
        if lag > 1 {
            for (k, i) in (op..op + n).enumerate() {
                if k % 5 == 0 {
                    lr.refill(ld);
                }
                let c = if i < lag { 0 } else { o[i - lag] };
                let e = t[(map[c as usize] & 15) as usize][lr.peek(huff::MAXL) as usize];
                lr.skip(u32::from(e >> 8));
                *o.get_mut(i)? = e as u8;
            }
            return Some(());
        }
        let mut prev = if op == 0 { 0 } else { o[op - 1] };
        for c in o.get_mut(op..op + n)?.chunks_mut(5) {
            lr.refill(ld);
            for x in c {
                let e = t[(map[prev as usize] & 15) as usize][lr.peek(huff::MAXL) as usize];
                lr.skip(u32::from(e >> 8));
                prev = e as u8;
                *x = prev;
            }
        }
        Some(())
    };
    if nseq > 0 {
        let mut r = R::new();
        let mut rd = |k: usize, f: fn(u8) -> (u32, u8)| -> Vec<Dec> {
            (0..k)
                .map(|_| tans::dec(&tans::read_norm(d, &mut r), f))
                .collect()
        };
        let tl = rd(LLC, len_info);
        let to = rd(OFC, of_info);
        let tm = rd(MLC, ml_info);
        let tw = rd(1, low_info);
        let tl: &[Dec; LLC] = tl.as_slice().try_into().ok()?;
        let to: &[Dec; OFC] = to.as_slice().try_into().ok()?;
        let tm: &[Dec; MLC] = tm.as_slice().try_into().ok()?;
        let tw = &tw[0];
        r.refill(d);
        let mut st = [0usize; 4];
        for s in &mut st {
            *s = r.get(tans::LOG) as usize;
        }
        let (mut pml, mut prep) = (0u32, false);
        for _ in 0..nseq {
            r.refill(d);
            let a = tl[ll_ctx(pml)][st[0] & (N - 1)];
            let ll = a.base + r.get(u32::from(a.extra)) as u32;
            let b = to[of_ctx(ll, prep)][st[1] & (N - 1)];
            let w = tw[st[3] & (N - 1)];
            let low = b.extra >= 6;
            let ov = if low {
                b.base + ((r.get(u32::from(b.extra) - 4) as u32) << 4) + w.base
            } else {
                b.base + r.get(u32::from(b.extra)) as u32
            };
            let rep = ov < 3;
            let dist = if rep {
                reps.promote(ov as usize)
            } else {
                reps.front(ov - 3);
                ov - 3
            };
            let c = tm[ml_ctx(rep, dist)][st[2] & (N - 1)];
            let ml = c.base + r.get(u32::from(c.extra)) as u32;
            r.refill(d);
            st[0] = usize::from(a.next) + r.get(u32::from(a.nb)) as usize;
            st[1] = usize::from(b.next) + r.get(u32::from(b.nb)) as usize;
            st[2] = usize::from(c.next) + r.get(u32::from(c.nb)) as usize;
            if low {
                st[3] = usize::from(w.next) + r.get(u32::from(w.nb)) as usize;
            }
            if ll as usize > end - op {
                return None;
            }
            lit(&mut lr, o, op, ll as usize)?;
            op += ll as usize;
            copy(o, op, dist as usize, ml as usize, end)?;
            op += ml as usize;
            pml = ml;
            prep = rep;
        }
    }
    lit(&mut lr, o, op, end - op)
}

pub struct Stats {
    pub lag: usize,
    pub lit: Vec<huff::Hist>,
    pub map: [u8; 256],
    pub ll: [tans::Hist; LLC],
    pub of: [tans::Hist; OFC],
    pub ml: [tans::Hist; MLC],
    pub low: [u32; 16],
}
/// What `encode_block` would count over the same sequences.
pub fn stats(
    src: &[u8],
    start: usize,
    seqs: &[Seq],
    trail: usize,
    mut reps: Reps,
    fmt: Fmt,
) -> Stats {
    let dense = fmt != Fmt::Fast;
    let mut lits = Vec::new();
    let mut at = Vec::new();
    let mut p = start;
    let (mut pml, mut prep) = (0u32, false);
    let mut o = Stats {
        lag: 1,
        lit: Vec::new(),
        map: [0; 256],
        ll: [[0; 64]; LLC],
        of: [[0; 64]; OFC],
        ml: [[0; 64]; MLC],
        low: [0; 16],
    };
    let mut take = |p: usize, n: usize| {
        for i in p..p + n {
            lits.push(src[i]);
            at.push(i);
        }
    };
    for s in seqs {
        take(p, s.ll as usize);
        p += (s.ll + s.ml) as usize;
        let slot = reps.0.iter().position(|&d| d == s.dist);
        let (oc, ox, ob) = match slot {
            Some(i) => {
                reps.promote(i);
                (i as u8, 0, 0)
            }
            None => {
                reps.front(s.dist);
                of_code(s.dist)
            }
        };
        if ob >= 6 {
            o.low[(ox & 15) as usize] += 1;
        }
        let k = if dense {
            [
                ll_ctx(pml),
                of_ctx(s.ll, prep),
                ml_ctx(slot.is_some(), s.dist),
            ]
        } else {
            [0; 3]
        };
        o.ll[k[0]][len_code(s.ll).0 as usize] += 1;
        o.of[k[1]][oc as usize] += 1;
        o.ml[k[2]][len_code(s.ml - 2).0 as usize] += 1;
        pml = s.ml;
        prep = slot.is_some();
    }
    take(p, trail);
    if dense && !lits.is_empty() {
        let mut best = f64::INFINITY;
        for lag in 1..=if fmt == Fmt::Lag { 4 } else { 1 } {
            let ctx: Vec<u8> = at
                .iter()
                .map(|&i| if i < lag { 0 } else { src[i - lag] })
                .collect();
            let (t, m) = cluster(&lits, &ctx);
            let c: f64 = t.iter().map(ent).sum();
            if c < best {
                best = c;
                o.lit = t;
                o.map = m;
                o.lag = lag;
            }
        }
    } else {
        let mut h = [0u32; 256];
        for &b in &lits {
            h[b as usize] += 1;
        }
        o.lit = vec![h];
    }
    o
}
