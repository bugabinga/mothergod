# Changelog

All notable changes to this project are documented here. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning follows
[SemVer](https://semver.org/) once released.

## [Unreleased]

mothergod is a general-purpose lossless compressor, built for compression
ratio rather than speed.

Each release carries one archive per platform: Linux x86-64
(`x86_64-unknown-linux-gnu`), macOS on Apple silicon (`aarch64-apple-darwin`)
and Windows x86-64 (`x86_64-pc-windows-msvc`). Beside each sits a `.sha256`
file; download both into one directory and run `sha256sum -c` on it
(`shasum -a 256 -c` on macOS). Building from source is in the
[README](https://github.com/bugabinga/mothergod#try-it).

- Smaller files than `zstd -19`, on the held-out final corpora
  ([`bench/corpus.toml`](https://github.com/bugabinga/mothergod/blob/main/bench/corpus.toml),
  pinned by URL and SHA-256): it beats both `zstd -19` and `xz -9e` in
  aggregate on Canterbury (1.353 bits/byte vs 1.470 and 1.404), and beats
  `zstd -19` and trails `xz -9e` in aggregate on Silesia (1.985 vs 1.997 and
  1.829). Per-file tables and the reproduction command:
  [`docs/benchmarks/`](https://github.com/bugabinga/mothergod/tree/main/docs/benchmarks).
- Faster when asked: against the default `-3`, on Silesia, `-2` writes 10.6%
  more bytes and encodes about 3x faster, and `-1` writes 19.5% more and
  encodes about 4x faster.
- Damage is an error, never wrong bytes: a bit flip anywhere in a frame fails
  its CRC-32 before any of it is written, and truncated or hostile input gets
  an error, never a crash. The `format:` and `Trust:` entries below carry the
  details.

The sections below list every change since the project began. "Changed" and
"Fixed" compare against earlier builds from source, not against an earlier
release.

### Added

- cli, library: `-1` and `-2` trade size for encode speed, as measured above,
  `-3` being the default and what the compressor always wrote. A digit that
  names no level, and any digit beside `-d` or `-t`, is refused. The library
  takes the same choice as `mothergod::Level`, through `compress_level`,
  `copy_encode_level` and
  `write::Encoder::with_level`. Every level writes frames the one decoder
  reads, so nothing about decoding changes (#1709).
- site: mothergod.dev/status's "Is it tested?" panel shows the mutation
  score from a monthly `cargo-mutants` sweep of the whole crate, the share
  of deliberately planted bugs the tests catch, so a reader sees how much
  of the code the tests check and not only how much they reach. Until a
  sweep finishes, the tile reads "not yet measured" (#1615).
- codec: `compress` reaches 2 MiB back instead of 1 MiB on input over 1 MiB
  when that shrinks the frame, so repeats between 1 and 2 MiB apart now
  match: up to 2.4% smaller on Silesia text (`reymont`, `dickens`), nothing
  lost where it does not help, because the encoder keeps the 1 MiB frame when
  the 2 MiB one is not smaller. Encode takes 1.3x to 1.5x as long on those
  files; decode is unchanged. `FORMAT_VERSION` 16 to 17, ADR-0075 (#1423).
- codec: `compress` reaches up to 16 MiB back on input over 2 MiB when that
  shrinks the frame, so repeats anywhere in a 16 MiB block now match: Silesia
  is 1.44% smaller in total, up to 3.5% on `webster` and 2.0% on `nci`, and
  no file grows, because the encoder keeps the narrower frame when the far
  one is not smaller. Encode takes 1.3x to 1.6x as long on those files;
  decode time is unchanged, and streaming decode of such a frame holds up to
  16 MiB. `FORMAT_VERSION` 17 to 18, ADR-0078 (#1790).
- cli, library: `-4` (`Level::Extreme`) writes smaller files than `-3` on
  data a context model predicts well: it also codes every byte through one
  context-mixing model and keeps that frame where it is smaller. As the
  model stands after the three `-4` entries under Changed, `-4` is 23.0%
  smaller than `-3` on the Silesia corpus and 22.2% smaller on Canterbury,
  smaller than any level of `gzip`, `zstd` or `xz` on both. The price is a
  slower encode and a far slower decode of the frames it changes; each
  finals report times both beside every level of the three, on one
  machine. A
  decoder refuses such a frame past 16 MiB of output, which caps a hostile
  one's decode at about 270 s on a 4-core AMD EPYC 7763 runner, under the
  840 s a hostile `-3` frame takes at its 256 MiB cap on the same runner.
  `-1` to `-3` write what they wrote.
  `FORMAT_VERSION` 18 to 19, ADR-0079 (#1825).
- site: mothergod.dev/decisions renders the ADR series from `docs/adr/`,
  status first, each superseded decision linked to the one that replaced
  it, searchable in the browser, so a reader learns what is decided today
  without cloning the repository (#1229).
- library: `mothergod::write::Encoder` wraps any `std::io::Write` and
  compresses what is written through it, so a `tar` builder, `io::copy` or an
  HTTP body can write into a compressor without the caller collecting the whole
  input first. It buffers one 16 MiB block and writes one frame per block,
  encoding up to two blocks at once on two cores (#1322); `finish` writes the last frame and returns the writer. Written
  without `flush`, its stream is byte for byte what `copy_encode` writes, and
  a failing writer ends the encoder instead of leaving a stream that skips a
  block (#979).
- library: `mothergod::read::Decoder` wraps any `std::io::Read` and yields the
  decompressed bytes, so a stream drops into `io::copy`, a `BufReader` or a
  `tar` builder without the caller buffering the compressed file. It holds one
  frame at a time, up to 16 MiB for a stream `compress` or `copy_encode` wrote
  and up to twice that in buffer capacity, and checks the frame's check value before returning any of its bytes, so a
  damaged frame yields nothing (#979).
- cli: `mothergod` takes the grammar gzip, xz and zstd share: it compresses,
  `-d` (`--decompress`) decompresses, `-c` (`--stdout`) writes to stdout and
  leaves the file alone, `-` names stdin, `--` ends options, and any number of
  files are processed in turn, each failure reported without stopping the rest
  (#983, ADR-0066). `mothergod -dc x.mgdc | tar x` works as it does with the
  genre's tools. With no file it reads stdin and writes stdout; with a file it
  writes `<file>.mgdc` and back. Nothing overwrites an existing file or deletes
  its input, and a file output keeps its input's modification time and, on
  Unix, its permission bits, as gzip, bzip2 and xz do (#1040). Decompression
  writes as it decodes but reads the compressed file whole first, so its
  memory grows with the compressed size (#978). Compressing to stdout refuses
  a terminal, so a forgotten redirect does not fill the screen with binary
  (#1039). A reader that closes stdout early (`| head`) ends it silently with
  status 141, as gzip does.
- cli: `-t` (`--test`) decodes each input and writes nothing, so a silent exit 0
  says a `.mgdc` file is intact and exit 1 names the ones that are not, without
  creating a file or needing the suffix (#983).
- cli: `-v` (`--verbose`) says on stderr, per input, how many bytes went in and
  came out and, for a compression, the result as a share of the input, so a
  user sees what a run did without touching the data on stdout (#983).
- cli: `-q` (`--quiet`) cancels `-v`'s report when it comes later, as it does
  in gzip, xz and zstd, so a script that wraps `mothergod -v` can silence it by
  appending the flag; errors are always reported (#983).
- cli: `-f` (`--force`) overwrites an existing output file instead of refusing
  it, replacing the file rather than truncating it, so a hard link to the
  input is never cut under the read; `-k` (`--keep`) is accepted and changes
  nothing, because the input is always kept (#983).
- format: concatenated frames decode to their payloads back to back, as
  `cat a.gz b.gz | gunzip` does, and bytes after the last frame are an error
  instead of being dropped in silence with exit status 0 (#978, ADR-0067).
  The price is 8 bytes on each compressed frame, which now says where it
  ends. A caller's `decompress_bounded` limit below 256 MiB caps the whole
  stream's output, not each frame's, and `decompress` holds the compressed
  frames of a stream to 256 MiB of output together; `decompress_to_writer`
  and the CLI stream past that at constant memory.
- format: a bit flip anywhere in a frame is an error, never wrong bytes with
  exit status 0 (#1020, ADR-0068). Each frame ends in a CRC-32 of the bytes
  before it, as gzip and xz carry, and a mismatch is `Error::BadChecksum`,
  reported before any of the frame is decoded, so a damaged frame writes
  nothing. The price is 4 bytes on each frame and one pass over it at decode,
  measured at 380 MB/s, where `Lz` decode of Rust source runs at 11 MB/s.
- compress: the encoder also tries the input reversed and then differenced at
  the stride the reversed bytes rank first, so fixed-width little-endian
  records are coded most-significant byte first. On the `sqlite_like_records`
  generator, 50,000 bytes: 20,864 to 20,292 bytes, 2.7% smaller; on the first
  64 KiB of a PIE binary's `.rela.dyn` relocation section, 7.5% smaller; no
  other benchmark case moves. Encode takes 6 to 14% longer on the benchmark
  cases, one more trial encode where a stride ranks; decode cost does not
  measurably change (#1222, ADR-0073). Format change: `FORMAT_VERSION` 16,
  files written by 15 do not decode.
- compress: the encoder also tries the input in reverse byte order, so a
  block coded better backwards is stored that way. On the sealed
  `access_log` generator, 50,000 bytes: 5,377 to 5,340 bytes, 0.69% smaller;
  on `interleaved_audio16`, 0.05% smaller; no other benchmark case moves.
  Encode takes 24 to 31% longer on the benchmark cases, because every input
  pays one more trial encode; decode cost does not measurably change
  (#1123, ADR-0072). Format change: `FORMAT_VERSION` 15, files written by 14
  do not decode.
- compress: an input that is entirely standard base64 (one unbroken line, RFC
  4648 alphabet, canonical padding) is decoded before it is coded and
  re-wrapped on decode, so the model sees the bytes underneath. On
  `base64_wrapped`, a text payload base64-encoded, 50,000 bytes: 0.532 to 0.395
  bits/byte, and no other benchmark case moves. Line-wrapped base64 (MIME,
  PEM) and base64 inside a larger file are not covered (#1206, ADR-0071).
  Format change: `FORMAT_VERSION` 14, files written by 13 do not decode.
- compress: an input is cut into 16 MiB blocks, one frame each, so peak
  encode memory stays under 1 GiB however long the input: 256 MiB of zeros
  took 11 GB and did not finish in 300 s, and now takes 946 MB and 6 minutes
  (#1094, #978). Inputs of at most 16 MiB compress to the same bytes as
  before. On the four Silesia files over 16 MiB the output changes by +0.11% in
  total (webster +0.44%, mozilla -0.06%): each block restarts the
  model.
- library: `mothergod::copy_encode(reader, writer)` compresses everything a
  `Read` yields into a `Write`, one 16 MiB block and one frame at a time (two
  blocks encode at once on two cores), so its memory is bounded by the block
  and not by the input (#978). The CLI
  compresses through it, so a file or pipe of any length compresses in under
  1 GiB. Up to 256 MiB the bytes equal `compress`'s. Past it, `compress`
  stores the input, plus a few bytes, so that `decompress` reads back every
  frame it writes (#1086); `copy_encode` compresses, and
  `decompress_to_writer` and the CLI read the result back, while
  `decompress` rejects it as `TooLarge`.
- library: `mothergod::Error` and `WriteError` convert into `std::io::Error`,
  so `?` works in a function returning `io::Result` without a `map_err`
  (#1081). A truncated frame is `UnexpectedEof`, an allocator failure is
  `OutOfMemory`, every other failure is `InvalidData`; the conversion boxes
  nothing, so a decode error cannot abort under memory pressure.
- library: `decompress`, `decompress_bounded` and `decompress_to_writer` state
  their decode time bound beside the memory bound: output times the dearest
  method's per-byte rate, so a few kilobytes of hostile `-4` input cost
  minutes of CPU, and `decompress_bounded`'s `max_len` is the lever on both
  (#2133).
- library: `mothergod::MAX_CONCURRENT_DECODES` names the most frames one
  decode runs at once, the multiple a caller's memory budget scales by, and
  the benchmark reports' machine line names a decode's threads from it
  (#2289).
- cli: `--help` and `--version` (or `-h` and `-V`) are the rest of the
  interface beside the levels, with no tuning knobs (#1036).
  `--version` prints the frame format version the build reads, the one fact
  a bug report or packaging script needs to say which files decode (#977).
- Library crate (`mothergod::compress`/`decompress`, plus
  `decompress_bounded`, `decompress_to_writer`, `decodes_incrementally`, and
  the `filters` module): a documented public API with a crate-root doctest;
  internal modules stay `pub` for the sibling `bench` crate's own use but are
  hidden from docs.rs.
- Codec: a filter bank (delta, transpose, x86 BCJ) feeding an optimal-parse
  LZ with in-DP repeat offsets and a six-expert context-mixing adaptive
  range coder, blended in the logit domain and SSE-calibrated. Zero
  runtime dependencies.
- Bitstream format at `FORMAT_VERSION` 31, specified in
  [`docs/format/SPEC.md`](docs/format/SPEC.md). Until 1.0 a version a
  release has written is retired only after a later release that still
  reads it and writes its successor, named here, so you can re-compress
  first; from 1.0 on, no version is ever retired (ADR-0050).
- Format versions below 31 no longer decode: no release ever wrote them, and
  before the first release each version bump retires its predecessor
  (ADR-0063). Frames from a source build older than this one must be
  re-compressed.
- Trust: a frame of incompressible data cut short is now an error with
  exit status 1 instead of a silent prefix with exit status 0; the price
  is 8 bytes on such a frame (#1019).
- Trust: the decoder answers truncation, corruption, and any other
  adversarial input with an `Err`, never a panic or unbounded allocation,
  verified by a fuzzed, mutation-tested, and allocation-torture-swept test
  suite, with region coverage measured weekly and trended on the status
  page ([`docs/TESTING.md`](docs/TESTING.md)).
- Status page: the SIMPLICITY scorecard's public API surface (item count
  visible on docs.rs, with a trend once a second reading exists), the other
  half of the metric alongside the existing `src/` line counts. `cargo x
  doc` keeps the published count honest against what rustdoc actually
  built (`docs/api-surface.txt`).
- `site/404.html`: mothergod.dev's soft-404 (#753 item 3) is a real page
  now, carrying the same site nav as every other page so a broken or
  mistyped link still offers a way to the three real pages instead of a
  silent copy of the homepage.
- Status page: names, per corpus, the fastest gzip, zstd or xz level that
  compresses at least as well as mothergod and the best-compressing level
  that is at least as fast, with their bits/byte and encode MB/s and the
  date the pair last moved, so a reader sees what mothergod's ratio costs
  in speed against the level they would otherwise pick (#1340).
- Benchmarks: each finals report ends its frontier section with the
  default level's encode and decode MB/s as a share of `xz -9e`'s in the
  same run, so how far mothergod sits from xz's speed is printed, not
  divided by hand (#1921).
- Status page: shows, per corpus, the default level's encode and decode
  shares of `xz -9e`'s speed beside the bar release 0.1 waits on, each
  marked as meeting it or below it, with the date the shares last
  moved, so whether the release's speed condition holds is read, not
  computed (#1921).
- Benchmarks: the frontier tables in `docs/benchmarks/` put `bzip2 -9` and
  `brotli -q 11` beside every gzip, zstd and xz level, so a reader sees the
  tool that wrote Silesia smaller and faster than `-1` and `-2` in the
  reading that prompted it (#2274).
- Benchmarks: the frontier tables also put `bzip3 -b 16` beside the field,
  so a reader sees the tool that wrote Silesia 3.1% under `xz -9e`'s size
  at 8.6x `-3`'s encode rate in the reading that prompted it (#2274).
- Benchmarks: the frontier tables also put `kanzi -l 8` and `-l 9` beside the
  field, so a reader sees the tool nearest `-4`: its `-l 9` wrote Silesia
  0.78% larger than `-4` does, at many times the encode rate, in the reading
  that prompted it (#2396).

### Changed

- perf: the default level decompresses several times faster, Silesia at 55
  MB/s up to 453 and Canterbury at 52 up to 162 on one 4-core Intel Xeon
  6975P-C, and writes 3.9% and 1.2% fewer bytes on them. Some inputs grow:
  local files of 64 KiB to 512 KiB averaged 0.9% to 1.7% larger than the
  previous `-3` wrote them, Base64 and JSON records more. Input up to 64 KiB
  never grows. `-4` tries the new method too, so its file is never larger
  than `-3`'s; that takes 11% more encode time on Silesia, where the new
  method timed by itself is about 130 s of a 1,323 s run, and 4% more on
  Canterbury, 27.1 s up to 28.1, on one 4-core Intel Xeon 6973P-C. A file an
  earlier build wrote no longer decodes and must be re-compressed.
  `FORMAT_VERSION` 30 to 31, ADR-0095 (#2401).
- perf: input that does not compress decompresses 2.5x faster, 268 MB of
  random bytes in 4 MiB frames 0.90 s down to 0.36 s through `mothergod -d` on
  one AMD EPYC 7763, because each frame's CRC-32 is checked sixteen bytes at a
  time. Input that compresses gains less: 32 frames of Rust source written at
  `-1` decode in 6% less time on four cores, one frame alone in under 3%
  less. Every output byte and the format are unchanged (#2398).
- perf: `-4` compresses input of 4 MiB or more faster, all of Silesia
  2,988 s down to 1,277 s of wall time (2.34x) on one 4-core Intel Xeon
  6975P-C, because it fully codes only the filters whose sample codes
  within 0.1% of the best one. Output grows by 0.015% on Silesia (`xml`
  +0.87%, `mr` +0.13%, the other ten files unchanged). Smaller input,
  decoding and the format are unchanged (#2297).
- perf: the library's `decompress` and `decompress_bounded` decode input
  over 16 MiB faster, the four such Silesia files together 1.7x at the
  default level on one 4-core AMD EPYC 7763 (`mozilla` 2.18 to 2.20 s down
  to 1.24 to 1.27 s), because a stream's 16 MiB frames decode side by side,
  up to four at once. The cost is memory: each concurrent frame holds its
  own model, so a `-4` stream peaks up to about 380 MB higher, reached at
  four full 16 MiB frames: 206,140 to 576,556 KiB on Silesia `mozilla`'s
  three full frames followed by `webster`'s first, on one 4-core Intel Xeon
  6975P-C, where that stream decodes 2.6x faster (320 s down to 124 s).
  Four is the cap, so a longer stream raises the peak no further. Output
  and errors are unchanged (#2270).
- perf: `mothergod -d` and `decompress_to_writer` decode input over 16 MiB
  faster, 64 MiB of system binaries at the default level 2.35 s down to
  0.96 s on one 4-core Intel Xeon Platinum 8573C, because while the first
  of each four 16 MiB frames streams, the three after it decode beside it.
  The cost is memory: those three frames' outputs and models are held
  until their turn to be written, 36,476 to 86,224 KiB peak on that input,
  and about 124 MiB more per frame at `-4`. A frame declaring over 16 MiB
  never decodes ahead, so no input raises that. Output and errors are unchanged, and an
  input of up to 16 MiB starts no thread (#2288).
- perf: compressing a short input takes less time, 180 bytes at the default
  level 694 to 703 us down to 400 to 406 us on one Intel Xeon Platinum 8573C,
  because the filter shortlist prices each pair count once instead of once
  per candidate. Every output byte is unchanged on the 4,616 inputs tried
  (#2239).
- perf: `-4` encodes and decodes faster, a 1 MiB slice of Silesia `xml`
  56.1 s down to 46.2 s to encode and 13.3 s down to 10.9 s to decode, user
  CPU on one AMD EPYC 7763, because its five calibration tables find a
  probability's bin pair once per bit instead of ten times. Every output
  byte is unchanged (#2238).
- perf: compressing a short input takes less time, 180 bytes at the default
  level 984 to 1002 us down to 765 to 770 us on one AMD EPYC 7763, because
  the parse prices the count every symbol starts at once per table instead
  of once per entry. Every output byte is unchanged (#2237).
- perf: decompressing a small `-3` frame takes less time, a 180-byte frame
  190 to 33 us and compressing it 1197 to 880 us on one Intel Xeon
  Platinum 8573C, because the two lookup tables every literal model reads
  are built once per process instead of once per model. A frame of 1.7 MB
  decodes in the same time and every output byte is unchanged (#2233).
- codec: a `-3` frame that codes tokens is 6 or 7 bytes smaller, `LICENSE` 681 to 675
  bytes (-0.9%), because each range-coded stream ends on the shortest tail
  that decodes the same instead of four flush bytes. `-4` frames, stored
  frames and decoding are unchanged; the format version stays 26 (#2137).
- perf: `-4` takes 15% less time to compress and 10% less to decompress on four 1 MiB
  Silesia slices (413.9 to 351.1 s and 82.3 to 74.4 s of user time, two rounds,
  one AMD EPYC 9V74), at the same size to the byte, because the logistic mixer's
  logarithm reads a table instead of summing a 14-term series. A file an earlier
  build wrote no longer decodes and must be re-compressed. `FORMAT_VERSION` 26 to 27,
  ADR-0091 (#2246).
- perf: `-4` takes 3 to 4% less time to compress and about 4% less to decompress on
  two 512 KiB samples (text and a program binary, user seconds, one AMD EPYC 7763),
  at the same size to the byte, because the mixer's exponential reads a table
  instead of summing a series. A file an earlier build wrote no longer decodes
  and must be re-compressed. `FORMAT_VERSION` 27 to 28, ADR-0092 (#2253).
- perf: `-4` takes 32% less time to compress and 34 to 35% less to decompress on
  two 512 KiB samples (text and a program binary, user seconds, one Intel Xeon
  Platinum 8573C), at the same size to the byte, because the mixer's logit reads
  an interpolated table instead of a divide and a logarithm. A file an earlier
  build wrote no longer decodes and must be re-compressed. `FORMAT_VERSION` 28
  to 29, ADR-0093 (#2254).
- perf: `-4` takes about 15% less time to decompress (`baseline_gate pair
  --level 4` on the speed gate's cases, one AMD EPYC 9V45) and 13 to 17% less to
  compress (two 256 to 512 KiB samples, user seconds), because its literal input
  is the integer walk `-3` already codes literals with. Output grows by up to about
  0.75% on text and program code, and by 0.17% on seven 1 MiB Silesia slices. A
  file an earlier build wrote no longer decodes and must be re-compressed.
  `FORMAT_VERSION` 29 to 30, ADR-0094 (#2261).
- perf: decompressing `-3` output takes less time, `head decode time
  -25.1%` on the speed gate's cases on one AMD EPYC 7763
  (`baseline_gate pair`), because each literal bit mixes two experts with
  no calibration stage. Silesia's output grows 0.42% (1.977 to 1.985
  bits/byte), still under `zstd -19`'s 1.997. A file an earlier build
  wrote no longer decodes and must be re-compressed. `FORMAT_VERSION` 25
  to 26, ADR-0089 (#2190).
- perf: decompressing `-3` output takes less time, Silesia's `samba` 0.67
  to 0.59 s and `xml` 0.073 to 0.060 s on one Intel Xeon 6975P-C, and those
  two files shrink 0.50% and 0.84%, because every token's flag, length,
  distance bucket and repeat slot codes as binary decisions through the
  division-free coder the literals use. A file an earlier build wrote no
  longer decodes and must be re-compressed. `FORMAT_VERSION` 24 to 25,
  ADR-0088 (#2168).
- perf: `-3` compresses on average 16% faster by wall time (5% to 31% per
  file) on the eight Silesia files under 10 MB, one AMD EPYC 9V45 run each,
  because the match finder compares eight bytes at a time. The output is
  byte for byte what it was (#2167).
- perf: decompressing `-3` output takes less time where matches are
  frequent, Silesia's `samba` 0.97 to 0.85 s on one AMD EPYC 7763, because
  the low bits of each match's distance and length are read straight from
  a stream of their own instead of through the range coder. Each `Lz`
  frame grows 8 or 9 bytes. A file an earlier build wrote no longer
  decodes and must be re-compressed. `FORMAT_VERSION` 23 to 24, ADR-0087
  (#2166).
- cli, library: decompressing `-3` output takes 3.3x to 5.4x less time on the
  files read (an 890 KB executable 0.381 to 0.071 s, an 808 KB text file 0.171
  to 0.047 s), because every literal now decodes through a three-expert
  integer model and a division-free coder, and ratio falls 0.022 bits/byte on
  average over `bench/`'s 11 synthetic training cases and 0.125 on the two
  held-out ones. Source and prose grow 0.3% to 0.75% and a 1 KB file 3.5%,
  and `x86_dense_code` grows 0.007 bits/byte, because that model has no
  order-0 or word expert; the finals read both corpora next. `-1` to `-3`
  write the new frames, `-4` frames that carry `Cm` change only their version
  byte and check value. A file an earlier build wrote no longer decodes and
  must be re-compressed. `FORMAT_VERSION` 22 to 23, ADR-0085 (#2134).
- perf: decompressing data that repeats itself takes less time, about 10%
  on Silesia's `xml`, and none on mostly-literal text such as `dickens`;
  every level writes the bytes it wrote (#2029).
- perf: decoding a `-3` frame takes about 8% less time on `bench/`'s 11
  synthetic training cases, and every level writes the bytes it wrote
  (#1970).
- Benchmarks: each finals report times `-4` in a frontier section of its
  own, beside its own run of every gzip, zstd and xz level, so the default
  level's rows and its speed shares can be measured without waiting on the
  pass's longest row, about 190 of 261 minutes on Silesia (#1926).
- cli, library: `-4` writes smaller context-mixing frames on records,
  sampled audio, text and machine code, because its model also reads what
  followed the last one to three bytes before, the position within a
  record, and how much context its orders hold: 0.014 bits/byte smaller on
  average over `bench/`'s 11 synthetic training cases and 0.053 to 0.075 on
  the two held-out ones, while three low-order cases grow by up to 4 bytes
  of 50,000. Decoding such a frame takes about 29% longer.
  `-1` to `-3` write what they wrote. A file an earlier build wrote no
  longer decodes and must be re-compressed. `FORMAT_VERSION` 21 to 22,
  ADR-0083 (#1912).
- cli, library: `-4` writes smaller context-mixing frames on records,
  sampled audio and text, because its model also reads the bytes a record
  above, sparse byte columns and four calibration tables: 0.082 bits/byte
  smaller on average over `bench/`'s 11 synthetic training cases and 0.061
  to 0.079 on the two held-out ones, and no case grows. Decoding such a
  frame takes about 80% longer.
  `-1` to `-3` write what they wrote. A file an earlier build wrote no
  longer decodes and must be re-compressed. `FORMAT_VERSION` 20 to 21,
  ADR-0082 (#1909).
- cli, library: `-4` writes smaller context-mixing frames on text and
  structured data, because its model also reads order 2, the current word
  and the word before it: 0.011 bits/byte smaller on average over `bench/`'s
  11 synthetic training cases and 0.026 on both held-out ones. Decoding
  such a frame takes about 18% longer.
  `-1` to `-3` write what they wrote. A file an earlier build wrote no
  longer decodes and must be re-compressed. `FORMAT_VERSION` 19 to 20,
  ADR-0081 (#1905).
- encode: input between 2 and 16 MiB on two or more cores runs the 16 MiB
  reach trial beside the 2 MiB one instead of after it, so Silesia `dickens`
  compresses 14% to 15% faster (62 s to 53 s, 58 s to 50 s) and the first
  16 MiB of `webster` 13% to 26% faster (86 to 103 s down to 75 to 76 s) on
  a 4-core runner, with output bytes unchanged and peak memory under 1 GiB.
  A stream past 16 MiB is unchanged, because its earlier blocks encode one
  trial at a time (#1884).
- encode: a file over 1 MiB on two or more cores starts the 2 MiB reach trial
  on the thread that would otherwise wait for the other filter trials, so
  Silesia `reymont` compresses 23% faster (251 s to 194 s) and `dickens` 8%
  (326 s to 299 s) on a 4-core runner, with output bytes unchanged and peak
  memory under 1 GiB (#1448).
- encode: the optimal parse holds 21 bytes of state per input byte, down
  from 41, so a 16 MiB block peaks at 364 MiB instead of 684 MiB and
  Silesia `dickens` at 355 MiB instead of 549 MiB, with output bytes
  unchanged and encode time within +4% on 16 MiB of zeros (#1341).
- encode: on two or more cores a file or stream past 16 MiB encodes two
  blocks at once, so Silesia `mozilla` compresses in 261 s instead of 358 s
  (1.37 times faster, 4-core runner) with output bytes unchanged; peak memory
  there is 859 MiB against 509 MiB serial, and 256 MiB of zeros peaks at 758 MiB,
  both under the 1 GiB bound. A one-core machine encodes serially as before
  (#1322).
- encode: on two or more cores a file of one block, up to 16 MiB, runs its
  filter trials on two threads, so Silesia `dickens` compresses in 49 s
  instead of 89 s (1.81 times faster, 4-core runner) and the first 16 MiB
  minus one byte of `webster` in 80 s instead of 137 s, with output bytes
  unchanged; peak memory there is 531 MiB and 857 MiB against 313 MiB and 500 MiB
  serial, under the 1 GiB bound (#1322).
- encode: peak memory falls by 12% to 18% on Silesia (`mozilla` from 617 to
  509 MiB, `dickens` from 355 to 312 MiB) because the optimal parse frees
  each round's token list before the next round allocates; output bytes are
  unchanged and 16 MiB of zeros stays at 364 MiB (#1382).
- Status page: the "Is it tested?" panel's fuzz CPU-hours and crasher count are
  cumulative since the ledger's first entry (2026-09-02) instead of a
  trailing 90-day window, because each entry is now a row of a table that
  outlives the artifact retention (#1077).
- crate: the published package holds `src/`, `tests/` (minus the
  repository-only `claims.rs` and `mutants.toml`), the one research file
  the unit tests embed, the README, LICENSE and CHANGELOG, 90 files
  instead of 374, and its own `cargo test` passes (#1021, #1024).
- codec: `-3` encodes blocks of 4 MiB or more about 38% faster on Silesia
  (eight files under 10 MB, 290 s to 179 s wall on 4 cores), because it
  parses a 1 MiB sample of each filter candidate and runs the full search on
  the best one alone. Output is up to 0.6% larger where the sample picks the
  wrong filter (`osdb`; 0.08% over those eight files) and identical on five of
  them. Decode, `-1`, `-2` and `-4` are unchanged (#2170).
- perf: `-3` compresses a file of 4 MiB to 16 MiB on two or more cores about
  11% faster by wall time (eight Silesia files under 10 MB, 197 s to 175 s
  and 204 s to 182 s in two runs on a 4-core runner), because its 16 MiB
  reach trial starts beside the first trial instead of after it. The output
  is byte for byte what it was, and peak memory does not grow (#2174).
- perf: `-3` compresses input over 2 MiB about 29% faster by wall time (all
  twelve Silesia files, 535 s to 382 s and 533 s to 374 s in two runs on a
  4-core runner), because it tries a 16 MiB reach alone instead of a 2 MiB
  and a 16 MiB one. Silesia's output is byte for byte what it was; an input
  whose repeats all sit 1 to 2 MiB back can grow by a few hundred bytes
  (#2175).
- perf: `-3` compresses about 5% to 9% faster by wall time (all twelve
  Silesia files, 341 s to 311 s and 321 s to 306 s in two runs on a 4-core
  runner), because its match finder fetches a tree node's two children in
  one memory access, beside the input bytes it compares. The output is byte
  for byte what it was (#2180).
- perf: `-3` compresses about 41% faster by wall time (all twelve Silesia
  files, 427 s to 250 s and 417 s to 246 s in two runs on a 4-core runner),
  because its three parse rounds share one match search instead of each
  repeating it. The output is byte for byte what it was. `-2` encodes up to
  4.4% slower (`samba`; 1.4% over the four Silesia files timed) (#2181).
- perf: `-3` compresses about 24% faster by wall time and 0.04% smaller (all
  twelve Silesia files, 238 s to 181 s and 242 s to 186 s in two runs on a
  4-core runner; 52,595,180 bytes to 52,572,869), because the parse's first
  price guess reads the match search its rounds already run instead of a
  second search of its own. `-2` gains on both counts too (four Silesia
  files, 27 s to 18 s, 1.2% smaller); `-1` and decode are unchanged (#2192).
- perf: `-3` compresses Canterbury about 32% faster by wall time (3.66 s to
  2.49 s on a 4-core runner; `kennedy.xls`, a spreadsheet, 2.4 s to 1.2 s)
  and Silesia about 9% faster (151 s to 137 s), because the match search
  stops 40 candidates deep instead of 640 in input of many near-equal
  records. Silesia grows 0.05% (52,572,869 bytes to 52,597,154) and
  Canterbury shrinks 31 bytes. `-2` output changes too: Silesia grows
  0.04% (58,153,165 bytes to 58,177,263) and compresses about 10% faster
  in one run (51 s to 46 s). Decode is unchanged (#2200).
- perf: `-4` compresses 6% to 12% faster by wall time (Silesia `xml`, `sao`
  and `mr`, 130 s to 122 s, 297 s to 260 s and 379 s to 355 s on a 4-core
  runner), because the match search it runs beside its context-mixing pass
  got faster. Output size is unchanged on those three files and on the
  train cases at 4 MiB (#2209).

### Fixed

- bench: a per-file MB/s in the `docs/benchmarks/` finals reports no
  longer rests on one stalled timing: each file at the default level is
  timed in three passes over the corpus and keeps its quickest encode and
  decode. One stall on a CI runner had read Canterbury's aggregate decode
  at 7.690 MB/s against 31.211 the pass before (#2329).
- library: a memory-starved process gets `Error::OutOfMemory` instead of an
  abort when it decodes an `Lz` frame, the default method since version 23,
  whose literal model built two tables infallibly (#2143).
- bench: a rate in a `docs/benchmarks/` frontier table no longer rests on
  one stalled timing: a row more than 2x slower to encode, or 1.5x slower
  to decode, than the faster adjacent level of its tool is timed again and
  keeps the quicker time, and so is `bzip2 -9` or `brotli -q 11`, the one
  level of its tool, which no neighbour can clear. Canterbury's `xz -5` had
  read a 5.1 MB/s decode beside neighbours at 55 to 68 (#2069, #2295).
- library: `decodes_incrementally` answers for a frame the encoder chose a
  2 MiB reach for, where it returned `Err(Corrupt)` for a frame `decompress`
  accepts, so a streaming caller no longer rejects large text frames up front
  (#1554).
- bench: the encode and decode MB/s in `docs/benchmarks/` reports are timed
  one file at a time, so a figure compares between files; the old run
  timed 12 threads on 4 cores, and `dickens` read 0.022 MB/s against 0.104
  alone. The published figures are regenerated the same way: Canterbury
  encodes at 0.235 MB/s, up from 0.129, and Silesia at 0.188, up from 0.040,
  on one CI machine; bits per byte are unchanged (#1321, #1324).
- compress: the same input compresses to the same bytes on every run;
  the transpose column score summed in a per-process hash order, so a
  near-tie between column counts could pick a different filter from one run
  to the next (#1242).
- cli: a stderr that cannot take a message (`2>/dev/full`, a closed
  descriptor) no longer aborts the run with exit 101 after the output is
  complete; the message is dropped and the exit status stays what the
  conversion earned (#1161).
- cli: `--help` and `--version` on a stdout that cannot take them
  (`>/dev/full`) exit 1 with `mothergod: writing stdout: ...` instead of
  panicking with exit 101; a closed pipe exits 141 silently, as compression
  already does (#1167).
- `read::Decoder`, `decompress`: an `Lz` frame whose header declares a
  payload longer than a `Stored` frame of the same output holds is `Corrupt`
  as soon as its header is read, so `Decoder::with_max_len(src, 1 << 20)` no
  longer buffers hundreds of MiB of a hostile source for a frame that
  declares 10 bytes of output. No frame `compress` wrote is affected (#1137,
  ADR-0069).
- `decompress`: a memory-starved process gets `Error::OutOfMemory` instead of
  an abort when it decodes a stored (incompressible) frame, the one decode
  allocation that was not fallible (#1130).
