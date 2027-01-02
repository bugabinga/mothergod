<p align="center">
  <img src="assets/logo.svg" alt="mothergod: chevrons compressing the golden byte" width="180"/>
</p>

# mothergod

[![ci](https://github.com/bugabinga/mothergod/actions/workflows/ci.yml/badge.svg)](https://github.com/bugabinga/mothergod/actions/workflows/ci.yml)
[mothergod.dev](https://mothergod.dev)

**Smaller files than gzip, zstd or xz.**
A lossless compressor in Rust, built for ratio first.
At its top level, `-4`, it writes Silesia **16%** smaller than `xz -9e`,
and Canterbury **25%** smaller.
Use `xz` or `zstd` instead for a file you need to keep: mothergod is pre-alpha.
Use either instead of `-4` for a file you need back quickly: every level of
either reads both corpora back over a hundred times faster than `-4` does.
Try `-4` where the smallest file matters more than [a long wait](#try-it), on
data you have another copy of.
The default level, `-3`, is what you get by typing the command; it trails
`xz -9e` on Silesia, and [the table below](#where-it-stands) says so.

[Build it and run it on your own file](#try-it), or read the evidence first:
every design decision traces to a recorded experiment in
[`research/JOURNAL.md`](research/JOURNAL.md), rejections included.

## Where it stands

Aggregate bits per byte, lower is better, on the held-out final corpora:
Canterbury (11 files, 2.8 MB) and Silesia (12 files, 212 MB), each pinned by
URL and SHA-256 in [`bench/corpus.toml`](bench/corpus.toml), fetched at
measurement time and never committed. Measured 2027-01-02 against
`gzip 1.14`, `Zstandard 1.6.0` and `XZ Utils 5.8.3` at the flags below.

| corpus | **mothergod -3** | gzip -9 | zstd -19 | xz -9e |
|---|---|---|---|---|
| Canterbury | **1.337** | 2.079 | 1.470 | 1.404 |
| Silesia | **1.908** | 2.553 | 1.997 | 1.829 |

mothergod beats both `zstd -19` and `xz -9e` in aggregate on Canterbury; on
Silesia it beats `zstd -19` and loses to `xz -9e`. Its slowest level, `-4`,
writes both corpora smaller than any level of `gzip`, `zstd` or `xz` in the
same run, and pays for that in decode time, quoted under [Try it](#try-it). Per file, against whichever of the two
is stronger on that file, it wins 5 of 11 on Canterbury and 4 of 12 on
Silesia. The wins are Canterbury's `alice29.txt` novel, `asyoulik.txt` play,
`cp.html` page, `fields.c` source file and `kennedy.xls` spreadsheet, and
Silesia's `dickens` and `reymont` texts, `ooffice` library and `osdb`
database.
The widest losses are Silesia's `sao` star catalog and `mozilla` install
archive, and Canterbury's `sum` executable. Closing Silesia
is open-ended research with no date attached. Every file's numbers:
[Canterbury](docs/benchmarks/canterbury.md),
[Silesia](docs/benchmarks/silesia.md).

**If `-4` is too slow for you, look at
[Kanzi](https://github.com/flanglet/kanzi-cpp).**
Of the other tools in those reports, its `-l 9` comes closest to `-4` in size
on both corpora. On four threads, in the same run as `-4`, it wrote Silesia
0.8% larger, encoding about 18x faster and decoding about 8x faster, at a peak
of 1765.9 MiB of memory. It wrote Canterbury 11.7% larger, encoding about 8x
faster and decoding about 3x faster.

**It is slow to encode, single-run, on one CI machine.**
mothergod encoded Canterbury at 1.309 MB/s and decoded it at 64.486 MB/s; it
encoded Silesia at 1.459 MB/s and decoded it at 247.713 MB/s. In the same run,
`xz -9e` encoded Silesia at 1.725 MB/s and decoded it at 96.863 MB/s, faster
to encode and less than half as fast to decode; mothergod decodes on up to
four cores.
Memory is the second price: peak memory on Silesia was 536.7 MiB, against
568.0 MiB for `xz -9e`.
Speed heads [`ROADMAP.md`](ROADMAP.md#m9-speed-adr-0084): the first release
waits on that milestone, whose bar is the default level encoding and decoding
at half of `xz -9e`'s speed or better on both corpora, in the same run, while
still beating `zstd -19` on each. This run clears that bar; the milestone
closes when its last issue does.
The same two reports name the machine, give every file's rates, and end
with every level of gzip, zstd and xz, one level each of bzip2, brotli and
bzip3, and two of Kanzi beside mothergod, peak memory included. The commands
that regenerate them:
[`docs/benchmarks/`](docs/benchmarks/README.md#regenerating).

**Pre-alpha: no release, no packaged binary, no version tag.** The first
release waits on the milestone above. The container
format (`FORMAT_VERSION` 31) is specified but not frozen. Before the first
release, each format change retires the version before it, so the next build
that changes the format will not read a file you compress today. After that,
until 1.0 a version can still be retired; from 1.0 on, none ever is. The
rules: [`docs/format/SPEC.md`](docs/format/SPEC.md). Do not use this for data
you care about yet.

## Try it

There is no download: no release, no tag, no package. Building it yourself is
the only way to run it, and the core crate has zero runtime dependencies, so
this compiles exactly one crate. The test suite runs weekly on Linux, Windows
and macOS, each on x64 and ARM64, and on Android and FreeBSD, x64 only; the
[lane table](docs/TESTING.md#current-automated-cadence) lists every one.

```sh
git clone https://github.com/bugabinga/mothergod
cd mothergod
cargo build --release --bin mothergod
```

The first run needs no file of yours, because the clone ships one:

```console
$ ./target/release/mothergod -v -c LICENSE > /dev/null
mothergod: LICENSE: 1074 -> 675 bytes (62.8%)
```

`-v` asked for that line; without it, a run that worked prints nothing. `-c`
sent the compressed bytes to stdout, which `/dev/null` swallowed, so the run
writes no file and repeats cleanly. One 1 KB file is a smoke test, not a
benchmark; the tables above are the benchmark.

The CLI speaks the grammar `gzip`, `xz` and `zstd` already taught you: it
compresses, `-d` decompresses, stdin to stdout when you name no file. Round-trip
something of yours and check the result rather than taking our word for it.

```sh
./target/release/mothergod    < FILE      > FILE.mgdc
./target/release/mothergod -d < FILE.mgdc > FILE.out
cmp FILE FILE.out   # silence means the round trip was lossless
```

Given a file, it writes `<file>.mgdc` beside it, and unlike `gzip` it never
deletes the input. It is a compressor, not an archiver, so a folder goes
through `tar` first, as with `xz` and `zstd`: pipe `tar -cf - DIR` into it.
`--help` lists the rest on one screen: flags you know from `gzip`, four encoder
levels, and no tuning knobs. On Silesia, `-2` writes
2.196 bits/byte at 3.728 MB/s and `-1` writes 2.372 bits/byte at 5.662 MB/s,
against the default `-3`'s 1.908 bits/byte at 1.459 MB/s. `zstd -6` still
writes smaller files than `-1`, and faster: the two levels shorten the encode,
they do not make mothergod fast. They lengthen the decode: `-2` reads Silesia
back at 36.340 MB/s and `-1` at 37.539 MB/s, against `-3`'s 247.713 MB/s.
`-4` gives up speed both ways for size: it also codes every
byte through one context-mixing model and keeps that file where it is
smaller. On Silesia, `-4` writes 1.528 bits/byte at 0.183 MB/s and reads it
back at 0.413 MB/s, timed on another machine than the rates above; on
that machine, `xz -9e` writes at 2.133 MB/s and
reads at 133.621 MB/s. `-4`'s memory peaks at 1007.9 MiB there, against
568.1 MiB for `xz -9e`. Every level writes frames the one decoder reads.
`--version` also prints the format version the build reads; put it in a bug
report.

Library API (subject to change until 1.0):

```rust
let frame = mothergod::compress(b"hello");
assert_eq!(mothergod::decompress(&frame).unwrap(), b"hello");
```

Those two hold the whole input and output in memory. A file or stream of any
length goes through `std::io` instead, in 16 MiB blocks, so memory follows the
blocks and not the input. A block is not the peak: encoding one needs far
more working memory, and two encode at once on two cores. A 256 MiB stream of
zeros encodes in under 1 GiB, a bound
[checked weekly](.github/workflows/memory-check.yml).

```rust
use std::{fs::File, io};

mothergod::copy_encode(File::open("big.tar")?, File::create("big.tar.mgdc")?)?;
let mut reader = mothergod::read::Decoder::new(File::open("big.tar.mgdc")?);
io::copy(&mut reader, &mut File::create("big.tar.out")?)?;
```

A producer that writes rather than reads, such as a `tar` builder, writes
into `mothergod::write::Encoder` instead. Call its `finish`, or the last block
never reaches the file.

`cargo doc --open` documents each call's memory bound and errors.

## Who builds it

mothergod began as an autoresearch loop. On 2026-08-19 one Claude session ran
about 40 iterations of propose, score bits per byte on validation data, keep
or reject, record; a proposed filter had to invert first. Bits per byte is
also the metric
[karpathy/autoresearch](https://github.com/karpathy/autoresearch) minimizes,
on language models instead of files. That harness is preserved at
commit [`1a3b1c8`](https://github.com/bugabinga/mothergod/tree/1a3b1c8/research/imports/session-1),
and its findings open the research journal. The loop still runs; around it
grew a versioned format, a decoder fuzzed against hostile input, and review
by an agent that did not write the change.

Day-to-day development is done by Claude agents running on GitHub Actions:
triage, implementation, adversarial code review, research experiments,
releases. Slowly, in public, like a real team would. A human operator holds
the veto and the keys. That is the second experiment in this repository, and
the numbers above are the first one's report card. How it works:
[`agents/GOVERNANCE.md`](agents/GOVERNANCE.md). What its runs would cost
at API list rates, with turns, minutes and errors, seat by seat:
[mothergod.dev/agents](https://mothergod.dev/agents). What it has decided, and
what it later reversed:
[mothergod.dev/decisions](https://mothergod.dev/decisions).

## Interacting with the project

- **Found a bug / have an idea / want to discuss?**
  [Open an issue](../../issues/new/choose).
  An agent triages daily, usually answering within a day. Silence
  beyond that means the system paused itself: check for an open issue
  labeled `agents-paused`, or read
  [mothergod.dev/status](https://mothergod.dev/status) for
  commits merged in the last 7 days.
- **Been here before?** What changed since your last look, written for
  users: [`CHANGELOG.md`](CHANGELOG.md#unreleased).
- **Want to contribute code?** See [`CONTRIBUTING.md`](CONTRIBUTING.md).
  Human PRs are reviewed by the same adversarial reviewer agent.
- **Something looks wrong with the automation?** Ping the operator,
  [@bugabinga](https://github.com/bugabinga).

## Principles (the short version)

- Lossless is sacred; the decoder never panics on any input, and a flipped bit
  in a compressed file is an error, never quietly wrong output. Once a month, a
  sweep plants small bugs across the codec and counts how many the tests
  catch; the latest score is on
  [mothergod.dev/status](https://mothergod.dev/status#trust-section).
- Every benchmark claim names its corpus; a ratio is a claim about data.
- Every experiment, failed or not, is recorded. Rejections are knowledge.
- Verification is independent of the proposer: agents never grade their own
  claims.

## License

[MIT](LICENSE)
