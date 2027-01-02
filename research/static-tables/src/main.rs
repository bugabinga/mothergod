#![forbid(unsafe_code)]
mod bits;
mod block;
mod eval;
mod huff;
mod opt;
mod parse;
mod tans;
use block::{Fmt, Seq};
use mothergod::filters::{
    self,
    select::{Candidate, pick},
};
use mothergod::lz::Reach;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

fn parse(d: &[u8], lv: &str, fmt: Fmt) -> (Vec<Seq>, usize) {
    match lv {
        "f14" => parse::fast::<14, { 1 << 14 }>(d),
        "f16" => parse::fast::<16, { 1 << 16 }>(d),
        "f18" => parse::fast::<18, { 1 << 18 }>(d),
        "g4" => parse::lazy(d, 4, 1 << 21, 0),
        "l8" => parse::lazy(d, 8, 1 << 22, 1),
        "l32" => parse::lazy(d, 32, 1 << 23, 2),
        "l128" => parse::lazy(d, 128, 1 << 24, 2),
        "o1" => parse::own(d, Reach::Wide, 1),
        "o3" => parse::own(d, Reach::Far, 3),
        "p32" => opt::parse(d, 32, 1 << 24, 1, fmt),
        "p96" => opt::parse(d, 96, 1 << 24, 2, fmt),
        "p96x3" => opt::parse(d, 96, 1 << 24, 3, fmt),
        _ => panic!("level"),
    }
}

fn encode(d: &[u8], lv: &str, fmt: Fmt, bs: usize) -> Vec<u8> {
    let (mut seqs, trail) = parse(d, lv, fmt);
    let mut out = Vec::new();
    let mut reps = block::Reps::new();
    let (mut pos, mut first, mut i, mut len, mut work) = (0usize, 0usize, 0usize, 0usize, 0usize);
    while i < seqs.len() {
        // A literal run longer than a block: its head closes the block before it.
        while seqs[i].ll as usize > 1 << 17 {
            block::encode_block(d, pos, &seqs[first..i], 1 << 16, fmt, &mut reps, &mut out);
            pos += len + (1 << 16);
            seqs[i].ll -= 1 << 16;
            first = i;
            len = 0;
        }
        len += (seqs[i].ll + seqs[i].ml) as usize;
        work += 3 + seqs[i].ll as usize;
        i += 1;
        if work >= bs || len >= 1 << 22 {
            work = 0;
            block::encode_block(d, pos, &seqs[first..i], 0, fmt, &mut reps, &mut out);
            pos += len;
            first = i;
            len = 0;
        }
    }
    let mut t = trail;
    let mut s = &seqs[first..];
    loop {
        let k = t.min(1 << 17);
        if k > 0 || !s.is_empty() {
            block::encode_block(d, pos, s, k, fmt, &mut reps, &mut out);
        }
        pos += len + k;
        len = 0;
        t -= k;
        s = &[];
        if t == 0 {
            break;
        }
    }
    out
}
fn apply(c: Candidate, d: &[u8]) -> Vec<u8> {
    mothergod::codec::apply_filter(c, d)
}
fn undo(c: Candidate, d: Vec<u8>) -> Vec<u8> {
    match c {
        Candidate::Identity => d,
        Candidate::Delta(s) => filters::delta::decode(&d, s),
        Candidate::Bcj => filters::bcj::decode(&d),
        Candidate::Transpose(s) => filters::transpose::decode(&d, s),
        Candidate::Base64 => filters::base64_unwrap::decode(&d),
        Candidate::Reverse => filters::reverse::decode(&d),
        Candidate::ReverseDelta(s) => filters::reverse::decode(&filters::delta::decode(&d, s)),
    }
}

struct Frame {
    body: Vec<u8>,
    filter: Candidate,
    flen: usize,
}
/// The filter whose sample of four 256 KiB slices codes smallest under this format's lazy parse.
fn choose(d: &[u8], fmt: Fmt) -> Candidate {
    let c = pick(d);
    if c.len() == 1 {
        return c[0];
    }
    let k = 1 << 18;
    let s: Vec<&[u8]> = if d.len() <= 4 * k {
        vec![d]
    } else {
        (0..4)
            .map(|i| {
                let a = (d.len() - k) / 3 * i;
                &d[a..a + k]
            })
            .collect()
    };
    c.into_iter()
        .filter(|c| *c != Candidate::Base64 || fmt == Fmt::Lag && d.len() <= 4 * k)
        .min_by_key(|&c| {
            s.iter()
                .map(|s| encode(&apply(c, s), "l32", fmt, 1 << 18).len())
                .sum::<usize>()
        })
        .unwrap()
}
fn par<T: Send, F: Fn(usize) -> T + Sync>(n: usize, w: usize, f: F) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut o = Vec::new();
        loop {
            let i = next.fetch_add(1, Relaxed);
            if i >= n {
                return o;
            }
            o.push((i, f(i)));
        }
    };
    let mut all: Vec<(usize, T)> = if w.min(n) <= 1 {
        work()
    } else {
        std::thread::scope(|s| {
            let h: Vec<_> = (0..w.min(n)).map(|_| s.spawn(work)).collect();
            h.into_iter().flat_map(|h| h.join().unwrap()).collect()
        })
    };
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

/// One process as the field's tools run: `c <level> <fmt> <filter> <chunk KiB> <block KiB> <threads>` or `d <threads>`, stdin to stdout.
fn cli(a: &[String]) {
    use std::io::{Read, Write};
    let mut d = Vec::new();
    std::io::stdin().lock().read_to_end(&mut d).unwrap();
    let mut so = std::io::stdout().lock();
    if a[0] == "c" {
        let fmt = if a[2] == "dense" {
            Fmt::Dense
        } else if a[2] == "lag" {
            Fmt::Lag
        } else {
            Fmt::Fast
        };
        let (ck, bs, w): (usize, usize, usize) = (
            a[4].parse::<usize>().unwrap() << 10,
            a[5].parse::<usize>().unwrap() << 10,
            a[6].parse().unwrap(),
        );
        let cs: Vec<&[u8]> = d.chunks(ck).collect();
        let fr = par(cs.len(), w, |i| {
            let c = if a[3] == "s" {
                eval::choose(cs[i], eval::R)
            } else if a[3] == "y" {
                choose(cs[i], fmt)
            } else {
                Candidate::Identity
            };
            let x;
            let b: &[u8] = if c == Candidate::Identity {
                cs[i]
            } else {
                x = apply(c, cs[i]);
                &x
            };
            let body = encode(b, &a[1], fmt, bs);
            let mut h = Vec::with_capacity(14);
            for v in [cs[i].len(), b.len(), body.len()] {
                h.extend_from_slice(&(v as u32).to_le_bytes());
            }
            h.extend_from_slice(&c.to_header_bytes());
            (h, body)
        });
        for (h, b) in fr {
            so.write_all(&h).unwrap();
            so.write_all(&b).unwrap();
        }
    } else {
        let w = a[1].parse().unwrap();
        let mut p = 0;
        let mut fs = Vec::new();
        let mut total = 0;
        while p < d.len() {
            let g = |k: usize| u32::from_le_bytes(d[p + k..p + k + 4].try_into().unwrap()) as usize;
            let (o, f, b) = (g(0), g(4), g(8));
            let c = Candidate::from_header_bytes([d[p + 12], d[p + 13]]).unwrap();
            fs.push((f, c, &d[p + 14..p + 14 + b]));
            total += o;
            p += 14 + b;
            fs.last_mut().unwrap().0 = f;
            lens_push(o);
        }
        let ls = LENS.with(|l| l.take());
        let mut out = vec![0u8; total];
        let mut rest = &mut out[..];
        let mut parts = Vec::new();
        for l in ls {
            let (x, y) = rest.split_at_mut(l);
            parts.push(std::sync::Mutex::new(x));
            rest = y;
        }
        par(fs.len(), w, |i| {
            let mut o = parts[i].lock().unwrap();
            let (f, c, b) = fs[i];
            if c == Candidate::Identity {
                block::decode_frame(b, &mut o).unwrap();
            } else {
                let mut t = vec![0u8; f];
                block::decode_frame(b, &mut t).unwrap();
                o.copy_from_slice(&undo(c, t));
            }
        });
        drop(parts);
        so.write_all(&out).unwrap();
    }
}
thread_local! { static LENS: std::cell::Cell<Vec<usize>> = const { std::cell::Cell::new(Vec::new()) }; }
fn lens_push(v: usize) {
    LENS.with(|l| {
        let mut x = l.take();
        x.push(v);
        l.set(x);
    });
}

/// proto <level> <fast|dense> <filter y|n> <chunk KiB> <block KiB> <threads> <decode rounds> <file>...
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "eval" {
        return eval::run(&a[1], a[2].parse().unwrap());
    }
    if a[0] == "time" {
        return eval::time(&a[1]);
    }
    if a[0] == "c" || a[0] == "d" {
        return cli(&a);
    }
    let fmt = if a[1] == "dense" {
        Fmt::Dense
    } else if a[1] == "lag" {
        Fmt::Lag
    } else {
        Fmt::Fast
    };
    let (filt, ck, bs, w, rounds): (bool, usize, usize, usize, usize) = (
        a[2] == "y",
        a[3].parse::<usize>().unwrap() << 10,
        a[4].parse::<usize>().unwrap() << 10,
        a[5].parse().unwrap(),
        a[6].parse().unwrap(),
    );
    let (mut tn, mut tb, mut te, mut td) = (0usize, 0usize, 0.0, 0.0);
    for f in &a[7..] {
        let d = std::fs::read(f).unwrap();
        let cs: Vec<&[u8]> = d.chunks(ck).collect();
        let t = Instant::now();
        let fr: Vec<Frame> = par(cs.len(), w, |i| {
            let c = if filt {
                choose(cs[i], fmt)
            } else {
                Candidate::Identity
            };
            if c == Candidate::Identity {
                Frame {
                    body: encode(cs[i], &a[0], fmt, bs),
                    filter: c,
                    flen: cs[i].len(),
                }
            } else {
                let x = apply(c, cs[i]);
                Frame {
                    body: encode(&x, &a[0], fmt, bs),
                    filter: c,
                    flen: x.len(),
                }
            }
        });
        let enc = t.elapsed().as_secs_f64();
        let bytes: usize = fr.iter().map(|x| x.body.len() + 12).sum();
        let mut dec = f64::INFINITY;
        let mut out = vec![0u8; d.len()];
        for _ in 0..rounds {
            out.fill(1);
            let t = Instant::now();
            let parts: Vec<std::sync::Mutex<&mut [u8]>> =
                out.chunks_mut(ck).map(std::sync::Mutex::new).collect();
            par(cs.len(), w, |i| {
                let mut o = parts[i].lock().unwrap();
                if fr[i].filter == Candidate::Identity {
                    block::decode_frame(&fr[i].body, &mut o).unwrap();
                } else {
                    let mut b = vec![0u8; fr[i].flen];
                    block::decode_frame(&fr[i].body, &mut b).unwrap();
                    o.copy_from_slice(&undo(fr[i].filter, b));
                }
            });
            dec = dec.min(t.elapsed().as_secs_f64());
        }
        if rounds > 0 {
            assert!(out == d, "round trip {f}");
        }
        let fl: Vec<String> = fr
            .iter()
            .map(|x| format!("{:?}", x.filter))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        println!(
            "{:<10} {:>10} {:.6} enc {:8.3} dec {:8.1}  {}",
            f.rsplit('/').next().unwrap(),
            bytes,
            bytes as f64 * 8.0 / d.len() as f64,
            d.len() as f64 / 1e6 / enc,
            d.len() as f64 / 1e6 / dec,
            fl.join(",")
        );
        tn += d.len();
        tb += bytes;
        te += enc;
        td += dec;
    }
    println!(
        "TOTAL {} {:.6} enc {:.3} dec {:.1}",
        tb,
        tb as f64 * 8.0 / tn as f64,
        tn as f64 / 1e6 / te,
        tn as f64 / 1e6 / td
    );
}
