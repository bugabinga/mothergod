//! `eval <list> <threads>` and `time <list>`, over `filter-pool.py`'s lists (`research/JOURNAL.md` S2-A233).
//! Filter-choice rules for a 1 MiB `Fast` frame, sizes against every candidate coded whole.
use crate::{apply, block::Fmt, encode, par};
use mothergod::filters::{
    bcj,
    select::{Candidate, pick},
};
use std::{collections::BTreeMap, num::NonZeroUsize, time::Instant};

const LV: &str = "f14";
fn size(d: &[u8]) -> usize {
    encode(d, LV, Fmt::Fast, 64 << 10).len()
}
/// `n` slices of `k` bytes, each near the middle of an equal share of `d`, each starting on a multiple of `k`.
fn mids(d: &[u8], n: usize, k: usize) -> Vec<&[u8]> {
    let n = n.min(d.len() / k).max(1);
    let share = d.len() / n;
    (0..n)
        .map(|i| {
            let a = (i * share + (share - k.min(share)) / 2) / k * k;
            &d[a..(a + k).min(d.len())]
        })
        .collect()
}
/// Order-0 bits a byte with one histogram a column, each column charged the small-sample bias of its histogram.
fn column0(s: &[&[u8]], c: usize) -> f64 {
    let (mut bits, mut n) = (0.0, 0);
    for j in 0..c {
        let mut h = [0u32; 256];
        let mut m = 0;
        for s in s {
            for &b in s[j.min(s.len())..].iter().step_by(c) {
                h[usize::from(b)] += 1;
                m += 1;
            }
        }
        bits +=
            ent0(&h, m) + (h.iter().filter(|&&x| x > 0).count().max(1) - 1) as f64 * 0.721_347_5;
        n += m;
    }
    bits / f64::from(n.max(1))
}
fn ent0(h: &[u32; 256], n: u32) -> f64 {
    let s: f64 = h
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| f64::from(c) * f64::from(c).log2())
        .sum();
    f64::from(n) * f64::from(n.max(1)).log2() - s
}
/// Order-0 bits a byte of each delta stride over the slices; stride 0 is no filter.
fn delta0(s: &[&[u8]], stride: usize) -> f64 {
    let mut h = [0u32; 256];
    let mut n = 0;
    for s in s {
        if stride == 0 {
            for &b in *s {
                h[usize::from(b)] += 1;
            }
            n += s.len();
        } else {
            for (a, b) in s.iter().zip(&s[stride.min(s.len())..]) {
                h[usize::from(b.wrapping_sub(*a))] += 1;
            }
            n += s.len().saturating_sub(stride);
        }
    }
    ent0(&h, n as u32) / n.max(1) as f64
}
fn opcodes(d: &[u8]) -> f64 {
    d.iter().filter(|&&b| b == 0xE8 || b == 0xE9).count() as f64 / d.len().max(1) as f64
}
/// The middle 1 MiB of a file: one frame each, so no file outweighs the pool.
fn mid(f: &[u8]) -> &[u8] {
    let n = f.len().min(1 << 20);
    let a = (f.len() - n) / 2;
    &f[a..a + n]
}
fn nz(s: usize) -> NonZeroUsize {
    NonZeroUsize::new(s).unwrap()
}

#[derive(Clone, Copy, Debug)]
pub struct Rule {
    strides: &'static [usize],
    columns: &'static [usize],
    probe: usize,
    col_margin: f64,
    sample: usize,
    block: usize,
    keep: f64,
}
const S: usize = 4032;
const ALL: &[usize] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 36, 40, 44, 48, 56, 64, 72, 80, 88, 96,
];
const FEW: &[usize] = &[1, 2, 3, 4, 6, 8, 12, 16, 24, 32];
const COLS: &[usize] = &[2, 3, 4, 7, 8, 12, 14, 16, 24, 28, 32, 56, 64, 96];
const COL8: &[usize] = &[2, 4, 8, 12, 16, 24, 32];
/// Fixed on the tuning half, before the check half was read.
pub const R: Rule = Rule {
    strides: FEW,
    columns: &[],
    probe: 4,
    col_margin: 0.0,
    sample: 8,
    block: 64,
    keep: 1.0,
};
pub const RULES: &[(&str, Rule)] = &[("fixed", R)];
/// At most `Identity`, one delta, one transpose and `Bcj`.
fn short(d: &[u8], r: Rule) -> Vec<Candidate> {
    let p = mids(d, r.probe, S);
    let id = delta0(&p, 0);
    let (e, s) = r
        .strides
        .iter()
        .map(|&s| (delta0(&p, s), s))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    let mut c = vec![Candidate::Identity];
    if e < id {
        c.push(Candidate::Delta(nz(s)));
    }
    if let Some((e, s)) = r
        .columns
        .iter()
        .map(|&s| (column0(&p, s), s))
        .min_by(|a, b| a.0.total_cmp(&b.0))
    {
        if e < id - r.col_margin {
            c.push(Candidate::Transpose(nz(s)));
        }
    }
    if p.iter().map(|s| opcodes(s)).sum::<f64>() / p.len() as f64 > 1.0 / 400.0 {
        c.push(Candidate::Bcj);
    }
    c
}
pub fn choose(d: &[u8], r: Rule) -> Candidate {
    let c = short(d, r);
    if c.len() == 1 {
        return c[0];
    }
    let s = mids(d, r.sample, S).concat();
    let size = |d: &[u8]| encode(d, LV, Fmt::Fast, r.block << 10).len() as f64;
    let id = size(&s);
    let (b, v) = c[1..]
        .iter()
        .map(|&c| (c, size(&apply(c, &s))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    if v < id * r.keep {
        b
    } else {
        Candidate::Identity
    }
}
fn kind(c: Candidate) -> &'static str {
    match c {
        Candidate::Identity => "Identity",
        Candidate::Delta(_) => "Delta",
        Candidate::Bcj => "Bcj",
        Candidate::Transpose(_) => "Transpose",
        Candidate::Base64 => "Base64",
        Candidate::Reverse => "Reverse",
        Candidate::ReverseDelta(_) => "ReverseDelta",
    }
}
struct Row {
    file: usize,
    id: usize,
    all: (usize, Candidate),
    no_rev: usize,
    rules: Vec<(usize, Candidate)>,
}
pub fn run(list: &str, w: usize) {
    let t = Instant::now();
    let _ = bcj::encode(&[]);
    let names: Vec<String> = std::fs::read_to_string(list)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let files: Vec<Vec<u8>> = names.iter().map(|f| std::fs::read(f).unwrap()).collect();
    let fr: Vec<(usize, &[u8])> = files.iter().enumerate().map(|(i, f)| (i, mid(f))).collect();
    // The shortlists of the shipped picker cost more than everything else here: kept beside the list.
    let cache = format!("{list}.picks");
    let picks: Vec<Vec<Candidate>> = match std::fs::read(&cache) {
        Ok(b) => b
            .split(|&x| x == 255)
            .take(fr.len())
            .map(|l| {
                l.chunks(2)
                    .map(|c| Candidate::from_header_bytes([c[0], c[1]]).unwrap())
                    .collect()
            })
            .collect(),
        Err(_) => {
            let v = par(fr.len(), w, |i| pick(fr[i].1));
            std::fs::write(
                &cache,
                v.iter()
                    .flat_map(|l| l.iter().flat_map(|c| c.to_header_bytes()).chain([255]))
                    .collect::<Vec<u8>>(),
            )
            .unwrap();
            v
        }
    };
    let rows = par(fr.len(), w, |i| {
        let (file, d) = fr[i];
        let mut m: BTreeMap<[u8; 2], usize> = BTreeMap::new();
        let mut get = |c: Candidate| {
            *m.entry(c.to_header_bytes()).or_insert_with(|| {
                if c == Candidate::Identity {
                    size(d)
                } else {
                    size(&apply(c, d))
                }
            })
        };
        let id = get(Candidate::Identity);
        let p = picks[i].clone();
        let rules: Vec<_> = RULES
            .iter()
            .map(|r| {
                let c = choose(d, r.1);
                (get(c), c)
            })
            .collect();
        let all = p
            .iter()
            .map(|&c| (get(c), c))
            .chain(rules.iter().copied())
            .min_by_key(|x| x.0)
            .unwrap();
        let no_rev = p
            .iter()
            .filter(|c| {
                !matches!(
                    c,
                    Candidate::Reverse | Candidate::ReverseDelta(_) | Candidate::Base64
                )
            })
            .map(|&c| get(c))
            .chain(rules.iter().map(|x| x.0))
            .min()
            .unwrap();
        Row {
            file,
            id,
            all,
            no_rev,
            rules,
        }
    });
    let sum = |f: &dyn Fn(&Row) -> usize| rows.iter().map(f).sum::<usize>();
    let (id, all) = (sum(&|r| r.id), sum(&|r| r.no_rev));
    if std::env::args().nth(4).is_some() {
        let n = RULES.iter().position(|r| r.0 == "fixed").unwrap();
        let mut v: Vec<&Row> = rows.iter().filter(|r| r.id > r.no_rev + 1000).collect();
        v.sort_by_key(|r| std::cmp::Reverse(r.id - r.no_rev));
        for r in v.iter().take(25) {
            println!(
                "{:>8} best {:>8} {:?}  base {:>8} {:?} {}",
                r.id, r.no_rev, r.all.1, r.rules[n].0, r.rules[n].1, names[r.file]
            );
        }
    }
    println!(
        "{} files {} frames {} bytes",
        names.len(),
        rows.len(),
        fr.iter().map(|x| x.1.len()).sum::<usize>()
    );
    println!(
        "identity {id}  without reversals/base64 {all} ({:+.3}%)  every candidate {}",
        100.0 * (all as f64 / id as f64 - 1.0),
        sum(&|r| r.all.0)
    );
    let mut g: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for r in &rows {
        let e = g.entry(kind(r.all.1)).or_default();
        e.0 += 1;
        e.1 += r.id - r.all.0;
    }
    println!("winners (frames, bytes saved): {g:?}");
    for (k, (n, _)) in RULES.iter().enumerate() {
        let s = sum(&|r| r.rules[k].0);
        let mut by: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
        for r in &rows {
            let e = by.entry(r.file).or_default();
            e.0 += r.id;
            e.1 += r.rules[k].0;
        }
        let worst = by
            .iter()
            .map(|(f, v)| (v.1 as f64 / v.0 as f64 - 1.0, *f))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        println!(
            "{n:<20} {s} vs identity {:+.3}%  of the gain {:.3}  worst file vs identity {:+.2}% {}",
            100.0 * (s as f64 / id as f64 - 1.0),
            (id - s.min(id)) as f64 / (id - all).max(1) as f64,
            100.0 * worst.0,
            names[worst.1]
        );
    }
    let boot = |v: &[&Row], f: &dyn Fn(&Row) -> usize| {
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut o: Vec<f64> = (0..2000)
            .map(|_| {
                let (mut a, mut b) = (0usize, 0usize);
                for _ in 0..v.len() {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    let r = v[(x % v.len() as u64) as usize];
                    a += r.id;
                    b += f(r);
                }
                100.0 * (b as f64 / a as f64 - 1.0)
            })
            .collect();
        o.sort_by(f64::total_cmp);
        (o[50], o[1949])
    };
    let mut part = |n: &str, t: &dyn Fn(&Row) -> bool| {
        let v: Vec<&Row> = rows.iter().filter(|r| t(r)).collect();
        if v.is_empty() {
            return;
        }
        let s = |f: &dyn Fn(&Row) -> usize| v.iter().map(|r| f(r)).sum::<usize>();
        let (i, c, b) = (s(&|r| r.id), s(&|r| r.rules[0].0), s(&|r| r.all.0));
        let ci = boot(&v, &|r| r.rules[0].0);
        println!(
            "{n:<14} n {:>5} none {i:>10} fixed {c:>10} {:+.3}% [{:+.3}, {:+.3}] every {b:>10} {:+.3}%  grew {} shrank {}",
            v.len(),
            100.0 * (c as f64 / i as f64 - 1.0),
            ci.0,
            ci.1,
            100.0 * (b as f64 / i as f64 - 1.0),
            v.iter().filter(|r| r.rules[0].0 > r.id).count(),
            v.iter().filter(|r| r.rules[0].0 < r.id).count()
        );
    };
    part("all", &|_| true);
    for k in 16..=20 {
        part(&format!("{} KiB", 1 << (k - 10)), &|r| {
            fr[r.file].1.len().ilog2() == k
        });
    }
    part("dotnet", &|r| names[r.file].contains("/dotnet/"));
    part("not dotnet", &|r| !names[r.file].contains("/dotnet/"));
    for k in ["Delta", "Bcj"] {
        part(k, &|r| kind(r.rules[0].1) == k);
    }
    if std::env::args().nth(4).is_some() {
        for name in ["fixed"] {
            let n = RULES.iter().position(|r| r.0 == name).unwrap();
            let mut v: Vec<&Row> = rows.iter().collect();
            v.sort_by_key(|r| std::cmp::Reverse(r.rules[n].0 - r.no_rev));
            println!(
                "-- {name}: wrong filter costs {} by choosing Identity, {} by choosing another",
                rows.iter()
                    .filter(|r| r.rules[n].1 == Candidate::Identity)
                    .map(|r| r.rules[n].0 - r.no_rev)
                    .sum::<usize>(),
                rows.iter()
                    .filter(|r| r.rules[n].1 != Candidate::Identity)
                    .map(|r| r.rules[n].0 - r.no_rev)
                    .sum::<usize>()
            );
            for r in v.iter().take(12) {
                println!(
                    "{:>7} len {:>8} identity {:>7} best {:>7} {:?}  chose {:>7} {:?} {}",
                    r.rules[n].0 - r.no_rev,
                    fr[r.file].1.len(),
                    r.id,
                    r.no_rev,
                    r.all.1,
                    r.rules[n].0,
                    r.rules[n].1,
                    &names[r.file][names[r.file].len().saturating_sub(50)..]
                );
            }
        }
    }
    println!("eval {:.1}s", t.elapsed().as_secs_f64());
}
/// Seconds on one thread, quickest of three: the filter-off encode of every frame, `pick`, and each rule's choice alone.
pub fn time(list: &str) {
    let files: Vec<Vec<u8>> = std::fs::read_to_string(list)
        .unwrap()
        .lines()
        .map(|f| std::fs::read(f).unwrap())
        .collect();
    let fr: Vec<&[u8]> = files.iter().map(|f| mid(f)).collect();
    let best = |f: &dyn Fn(&[u8]) -> usize| {
        (0..3)
            .map(|_| {
                let t = Instant::now();
                let mut x = 0;
                for d in &fr {
                    x += std::hint::black_box(f(std::hint::black_box(d)));
                }
                std::hint::black_box(x);
                t.elapsed().as_secs_f64()
            })
            .fold(f64::INFINITY, f64::min)
    };
    let e = best(&|d| size(d));
    println!(
        "encode {e:.3}s  pick {:.3} of it",
        best(&|d| pick(d).len()) / e
    );
    for (n, r) in RULES {
        println!(
            "{n:<20} shortlist {:.3}  choice {:.3} of the encode",
            best(&|d| short(d, *r).len()) / e,
            best(&|d| usize::from(choose(d, *r).to_header_bytes()[0])) / e
        );
    }
}
