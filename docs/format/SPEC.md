# mothergod bitstream format

Status: **normative, versioned** (ADR-0050). This document describes the
current code; code and spec change in the same PR, and evolution adds a
version via a `FORMAT_VERSION` bump. A version is retired only by its own
ADR: one no release has written goes at once, decode path and fixture
included; one a release has written goes only after a later release that
still reads it and writes its successor has shipped and `CHANGELOG.md`
has named the retirement, so a user can re-compress first. Until the
first release, a `FORMAT_VERSION` bump retires its predecessor in the
same PR, so the decoder reads exactly one version (ADR-0063). From the
first version a 1.0 build writes, no version is ever retired.

## Frame layout

```
offset  size  field
0       4     magic: 0x4D 0x47 0x44 0x43 ("MGDC")
4       1     format version (currently 31)
5       1     method byte
6       ...   payload (method-defined)
end-4   4     check value: CRC-32 of every byte before it, u32 LE
```

A decoder MUST reject: input shorter than 6 bytes (`Truncated`), wrong magic
(`BadMagic`), version greater than it supports (`UnsupportedVersion`),
unknown method (`UnknownMethod`). A frame of every method additionally
requires exactly the current format version: every earlier version was
retired outright under ADR-0050, no release ever having written one
(ADR-0063), so a decoder rejects a frame naming any other version as
`UnsupportedVersion` before it reads the payload. Version history: 1 named
a different `Lz` payload layout (ADR-0026, superseded by ADR-0028); 2
added the 2-byte filter selector; 3 coded each literal as SSE-calibrated
binary decisions (ADR-0038); 4 added the column expert for `Transpose`
frames (ADR-0046); 5 through 7 moved other candidates to a logit-domain
mixer, a learned-baseline rate schedule and stretch-domain SSE bins
(ADR-0052, ADR-0054, ADR-0055); 8 split the length model by token kind
(ADR-0057); 9 split the offset model by match length (ADR-0058); 10 added
the length residual trees (ADR-0061); 11 gave the `Stored` payload a
declared length (ADR-0065); 12 gave the `Lz` payload a declared coded
length, so a frame's end is knowable and frames chain into a stream
(ADR-0067); 13 closed each frame with a check value (ADR-0068); 14 added
the base64 filter and derived a frame's output length from its filtered
length (ADR-0071); 15 added the reverse filter (ADR-0072); 16 added
reverse then delta (ADR-0073); 17 declared the match reach in the selector
(ADR-0075); 18 added the far reach, a 2-bit reach field with an offset
alphabet of its own (ADR-0078); 19 added the `Cm` method (ADR-0079); 20
gave its model order 2 and two word contexts (ADR-0081); 21 gave it record
and sparse contexts and a calibration stage (ADR-0082); 22 gave it
indirect, record-position and order-8 contexts and a seen-order mixer
selector (ADR-0083); 23 coded every `Lz` literal through the class (b) walk
into a literal stream of its own and dropped the column expert (ADR-0085);
24 wrote every raw bit into a raw bit stream of its own (ADR-0087); 25 coded
the token symbols as binary decisions over the binary range coder (ADR-0088);
26 dropped the literal walk's calibration stage and alignment expert
(ADR-0089); 27 replaced the `Cm` model's `ln` with a bucket table and a short
series, which moves every probability in the last bits (ADR-0091); 28 replaced
`exp` with a table of 64 steps per binade and a cubic residual, which does the
same (ADR-0092); 29 replaced `stretch`'s divide and `ln` with a table of 128
nodes per binade and a linear interpolation, which moves every probability by
up to 8e-6 in the logit domain (ADR-0093); 30 gave the `Cm` model the `Lz`
literal model's walk as its literal input in place of the six-expert
floating-point model (ADR-0094); 31 added the `StaticTables` method
(ADR-0095).

## Check value (ADR-0068)

Every frame ends in the CRC-32 of the frame's bytes from the magic through
the last payload byte, as a `u32` LE. The CRC is CRC-32/ISO-HDLC, the one
gzip, zlib and xz use: reflected polynomial `0xEDB88320`, initial value and
final XOR `0xFFFFFFFF`, and `"123456789"` checks to `0xCBF43926`. It is
always present, for every method, and never optional.

The check value follows the payload's extent, which the method names (the
`Stored` data length, the coded length of every other method), so a decoder
finds it without decoding. A decoder MUST verify it before it decodes the payload or writes
any byte of the frame, and MUST reject a mismatch as `BadChecksum`. A frame
with fewer bytes than its extent and check value need is `Truncated`. The
parse errors that locate the check value (version, method, extent) come
first, so a flip of those fields may surface as them.

The value detects corruption; it is not authentication. Anyone can compute
it for forged bytes, so no decoder bound may rely on it (invariants below).

## Streams (ADR-0067)

A compressed stream is one or more frames, back to back, decoded in order;
its output is their outputs concatenated. Every frame names its own extent
(the `Stored` data length, the coded length of every other method) and ends in its check
value, so a decoder finds where one ends without decoding it. Nothing else may follow the last frame: a
decoder MUST reject bytes that are not a frame, as the next frame's
`Truncated` (fewer than 6 bytes, or a payload or check value cut short) or
`BadMagic`,
and an empty stream is `Truncated`. The frame count is not bounded: each
frame costs at least its own input bytes. A caller's output bound below
`codec::MAX_DECODED_LEN` covers the stream's total, and a frame whose
output would carry the total past it is `TooLarge` before any of its
decode work. At or above that ceiling no total covers `Stored` frames, each as long as the
input it was read from. The coded (every method but `Stored`) frames of a stream held in
memory (`decompress`, `decompress_bounded`) are capped together at the same
ceiling, since a coded frame's output is not bounded by its input; a decoder
that hands its output on (`decompress_to_writer`) holds none across frames and
caps each coded frame alone, so a stream of any length decodes under the same
per-frame worst case a single frame has.

## Methods

| byte | name   | payload |
|------|--------|---------|
| 0x00 | Stored | declared length, then the original data, verbatim |
| 0x01 | Lz     | see below |
| 0x02 | Cm     | see below |
| 0x03 | StaticTables | see below |

### `Stored` (ADR-0065)

```
offset  size  field
0       8     declared data length, u64 LE
8       ...   the original data, verbatim
```

A decoder MUST reject a payload shorter than 8 bytes, or holding fewer
data bytes than the field declares, as `Truncated`. Bytes past the declared
length are the next frame's. The field is never an allocation size: it is
compared with the bytes present. It is a `u64` because an encoder stores
inputs longer than `u32::MAX` bytes.

### `Lz` (`src/codec.rs`, `JOURNAL` S2-D2, ADR-0028, ADR-0038)

A trial-selected filter (`src/filters.rs`: none, delta, BCJ, transpose,
base64 unwrap, reverse, or reverse then delta — `filters::select::pick`
shortlists candidates, `codec::encode` keeps whichever produces the smallest
payload) applied to
the frame data, then optimal-parse LZ tokens (`src/lz.rs`), entropy-coded
by adaptive flag/length/offset/rep-slot binary decisions (`src/model.rs`)
over a binary range coder (`src/coder/binary.rs`); the literals are coded
apart, by a two-expert bit-level model (`src/literal/bit_mix.rs`) over a
binary range coder of its own, and the raw bits below a length's or a
distance's bucket are written apart, as they are (`src/coder/raw.rs`).

```
offset  size  field
0       2     selector: [kind | reach << 6, param]
2       4     declared length of the filtered bytes, u32 LE
6       4     token count, u32 LE
10      8     raw bit stream length: the raw bit stream's byte count, u64 LE
18      8     literal stream length: the literal stream's byte count, u64 LE
26      8     coded length: the byte count of all three streams, u64 LE
34      ...   token stream (binary range coder), then raw bit stream, then
              literal stream (binary range coder), of the FILTERED bytes
```

A decoder MUST reject a payload holding fewer stream bytes than the coded
length declares as `Truncated`; bytes past it are the next frame's. The
field is never an allocation size: it is compared with the bytes present,
as `Stored`'s is, and it is a `u64` for the same reason. The literal stream
is the last `literal stream length` bytes of the coded bytes, the raw bit
stream the `raw bit stream length` bytes before it, and the token stream
the bytes before that; a decoder MUST reject a literal stream length past
the coded length, and a raw bit stream length past the bytes the literal
stream leaves, as `Corrupt`, each compared with the bytes present and
never used as a size (ADR-0085, ADR-0087). A decoder MUST
also reject a payload longer than a `Stored` payload of the same output, an
`Lz` payload of more than `8 + output length` bytes (coded length plus 34,
against the output length plus 8), as `Corrupt`, from the header alone: the Stored floor below makes it one no conforming encoder writes
(ADR-0069).

**Literal stream (ADR-0085).**
Each literal byte is 8 chained binary decisions over the symbol alphabet
(`bittree`'s chain-rule decomposition), coded into the literal stream
whatever the filter selector names. The decisions' probabilities come from
`literal::bit_mix::BitMix`: two experts, each an adaptive probability per
bit-tree node of its key (the previous byte; the byte two back), mixed in
the logit domain with a constant bias by a weight set chosen by node depth
and by the previous byte's high nibble and whether a copy preceded the
byte; the mix's squashed probability is the coded one, with no
calibration stage (ADR-0089). The model is integer arithmetic in lpaq1's fixed point, with
`stretch` and `squash` read from tables built from the codec's own series
(ADR-0024), so an encoder and a decoder run the same walk bit for bit. Each
decision's probability, a 24-bit integer clamped to `[2^-12, 1 - 2^-12]`,
splits the range of `coder::binary`: a 32-bit range, one multiply by the
probability's top 16 bits, bytewise renormalization, a carry-propagating
low end, the first (always zero) byte not written. A frame that codes no
literal has a literal stream length of 0 and no literal stream. The
encoder ends each binary range coder's stream, literal and token, on the
shortest tail whose zero-padded value lies in the coder's final interval
and drops trailing zero bytes, so a stream shorter than its decode reads
as trailing zero bytes, and a decoder MUST read it so: a frame with
literals may have an empty literal stream, and no frame's token stream is
guaranteed a byte. Padding a stream that was cut short can only decode to
wrong bytes the check value has already refused. `flag` and
`slot` stay in the token stream, coded identically regardless of candidate.

**Token decisions (ADR-0088).** Every token symbol is a short run of
binary decisions, each coded through the token stream's binary range
coder at the probability of its own slot in a table. A slot holds a
probability `p` that the decision is `1`, in 22-bit fixed point, and a
count `c`; it starts at `p = 2^21` (one half) and `c = 0`. After each
decision with bit `b` the slot moves to `p + floor((t - p) * R(c) / 2^24)`,
where `t` is `2^22 - 1` for `b = 1` and `0` for `b = 0`, `R(c)` is
the integer nearest `2^24 / (c + 1.5)`, and the division floors toward
minus infinity; then `c` becomes
`min(c + 1, 1023)`. This is the rule the literal model's slots use. The
coder reads `p` as `p << 2`, a 24-bit integer, and splits its range as
`coder::binary` does for literals, with the 16-bit threshold clamped to
`[1, 65535]`, and its stream reads as trailing zero bytes past its end,
as the literal stream does. A symbol over a small alphabet is a *unary run*: symbol `k`
of at most `m` is `k` decisions of `1` then one of `0`, the `0` left out
when `k = m`, decision `i` at slot `i` of the run. A bucket symbol is a
*tree* of five decisions, most significant bit first, decision `d` at slot
`node` of the tree, where `node` starts at 1 and becomes `2 * node + bit`;
a tree owns slots `0` to `31`, slot `0` unused. A decoder MUST reject a
bucket symbol past its alphabet as `Corrupt`: a length bucket of 17 or
more, and an offset bucket at or past the frame's reach's bucket count.

**The `flag` symbol.** A unary run of at most 2, `Literal` 0, `Match` 1,
`Rep` 2, from the run of two slots selected by whether the previous token
was a copy, so a literal decodes as one decision and a copy as two.

**The `slot` symbol.** A unary run of at most 2 over the three rep slots,
from one run of two slots.

**The `length` symbol (ADR-0057).** A `Token::Match`'s length and a
`Token::Rep`'s length are coded through two independent trees,
selected by kind: a rep token's length tends to come from a different
distribution than a freshly found match's (`research/JOURNAL.md`
S2-A109/S2-A110). This applies to every candidate, `Candidate::Transpose`
included, since the length symbol sits outside the literal sub-stream.

**A `Token::Match`'s `offset` symbol (ADR-0058, ADR-0078).** A match's
distance is coded through one of four independent trees, selected
by a coarse, saturating bucket of the match's own length: a short match's
distance tends to come from a different distribution than a long match's
(`research/JOURNAL.md` S2-A111/S2-A112). Each tree's alphabet is the
frame's reach's bucket count, `floor(log2(window)) + 1`: 21 symbols at the
standard and wide reaches, 24 at the far reach (`lz::Reach::offset_buckets`). This applies to every candidate,
`Candidate::Transpose` included, and `Token::Rep` never reaches `offset`
at all (a repeat prices through `slot` instead, choosing which cached
distance to reuse, never a fresh one).

**A copy length's residual bits (ADR-0061).** A length is a bucket symbol
(`lz::bucket`) plus the residual bits below that bucket. Its top four
residual bits (all of them in buckets 0 through 4), most significant
first, are each coded through an adaptive binary decision chosen by the bits
already coded in that value and by the bucket: one tree per bucket for
`Token::Match` lengths and an independent one per bucket for `Token::Rep`
lengths. Any bits below those four are raw bits. A fresh decision prices
a bit at exactly one bit, so the gain is adaptation alone: record-shaped
data repeats exact lengths (`research/JOURNAL.md` S2-A114/S2-A115). A
distance's residual bits are raw.

**Raw bit stream (ADR-0087).** Every raw bit, a distance's residual bits
and a length's below its tree's four, is written to the raw bit stream in
token order, each value's bits most significant first, values back to
back across byte boundaries, each byte filled from its most significant
bit, the last byte padded with zero bits. A frame whose tokens carry no
raw bit has a raw bit stream length of 0 and no raw bit stream; a raw bit
stream shorter than its reads reads as zero bits, which can only decode
to wrong bytes the check value has already refused.

Selector `kind`: its low 6 bits name the filter, 0 (none), 1 (delta), 2 (BCJ), 3 (transpose),
4 (base64 unwrap, ADR-0071), 5 (byte reversal, ADR-0072), 6 (byte reversal,
then delta, ADR-0073). `param` is the delta stride or transpose column count,
`1..=255`; zero for kinds that take none (0, 2, 4, 5). A decoder MUST
reject any other `[kind, param]` pair as `Corrupt`
(`filters::select::Candidate::from_header_bytes`) — an unrecognized kind, or
a zero `param` on a kind that requires one, or a nonzero one on a kind that
takes none. The top two bits of the `kind` byte are the frame's *reach*
(ADR-0075, ADR-0078): 0 standard, a match distance at most 1 MiB (`2^20`);
1 wide, at most `2^21 - 1`, the last distance a 21-symbol offset alphabet
can name; 2 far, at most `2^24 - 1`, the last a 24-symbol one can name. A
decoder MUST reject reach code 3 as `Corrupt`, and a match distance past
the declared reach as `Corrupt`. A decoder that streams a frame holds a
ring of the reach's bytes, or of the declared length when that is shorter.
The encoder's choice of reach is free (`codec::encode` tries the wide reach
on input longer than 1 MiB and the far reach on input longer than
`2^21 - 1` bytes, each kept only when the payload is strictly smaller than
every narrower one), so the reach is no part of what a filter means. The declared length is the length of the *filtered* bytes: a
decoder reconstructs those first, checks their length against this field,
and only then reverses the filter to recover the original frame data.

The *output length* is what the frame decodes to, derived from the declared
length by the selector's kind (`filters::select::Candidate::output_len`).
Kinds 0 to 3, 5 and 6 preserve length, so it is the declared length. Kind 4
stores the standard-base64 decoding of the frame data, and the decoder re-wraps it
to `4 * ceil(declared / 3)` bytes with `=` padding: 3 bytes to 4, a
trailing 1 or 2 bytes to a padded group. Every filtered byte string is a
valid kind 4 frame, so the re-wrap rejects nothing. An encoder MUST emit
kind 4 only when the frame data is canonical standard base64 (RFC 4648
alphabet, length a multiple of 4, `=` only as the last group's final 1 or 2
characters, padding bits zero), so the re-wrap reproduces it exactly. A
decoder MUST reject a frame whose output length exceeds its output ceiling
(below) as `TooLarge`, from the header alone, before it allocates; that
output length, not the declared one, is also what a stream's total budget
and the Stored floor read.

Kind 5 stores the frame data in reverse byte order, and the decoder reverses
it back, whole-buffer. Every filtered byte string is a valid kind 5 frame,
and an encoder MAY emit it for any input.

Kind 6 stores the delta of the reversed frame data: the frame data in reverse
byte order, then each byte minus the byte `param` positions before it
(wrapping, as kind 1), the first `param` bytes unchanged. The decoder undoes
the delta, then reverses. Every filtered byte string is a valid kind 6 frame
for each `param` in `1..=255`, and an encoder MAY emit it for any input.
Like kind 5 it decodes whole-buffer.

Offset-bucket/rep-code disjointness (see the invariant below): a
`Token::Match`'s distance is coded as a bucket symbol plus residual bits
through the `offset` table; a `Token::Rep`'s slot (which of the 3-entry
repeat-offset cache to reuse) is coded as a symbol through the separate
`slot` table. The two never share a code space, so a rep-slot index can
never be misread as an offset bucket or vice versa — the shape of the
founding port bug this section's invariant exists to rule out.

### `Cm` (`src/cm_path.rs`, ADR-0079, ADR-0081, ADR-0082, ADR-0083, ADR-0094)

A trial-selected filter, from the same shortlist and with the same meaning
as `Lz`'s, applied to the frame data, then every filtered byte coded as 8
binary decisions through one context-mixing model (`cm_path::CmPath`): the
`Lz` literal model's own probability (`literal::bit_mix::BitMix`, a fresh
instance per frame whose walk is integer arithmetic), a match model's and twenty hashed
contexts': orders 2 to 6 and 8; the current word with the byte before it;
the bytes one and two records above, and one record above with the last
byte, where the record length is the latest gap above one at which a byte
value recurred three times running; the previous word with the current
one; bytes 3 and 2 back, 2 and 4 back, and 4 and 8 back; the last byte
and the two bytes that followed its last two occurrences, the same for
the last two bytes; the last four bytes' high nibbles; the same indirect
context for the last three bytes; and the position within a record, alone,
with one record above, and with one and two records above. A word is a
run of ASCII letters taken case folded. Each hashed context enters a
logistic mixer twice, as a logit and as its probability less one half,
beside a constant bias input, under a weight set chosen by the match
length's class, the longest order whose slot has learned, and the nibble.
The mixed probability is refined by five calibration tables keyed beside
the bit's tree node on nothing, the last byte, the order-2 hash, the match
model's state and that longest order, then coded over the same adaptive
range coder. Every table has a constant size and starts fresh per frame. Every value is computed with IEEE basic operations and the codec's
own `stretch` and `squash`, never a libm call (ADR-0024).

```
offset  size  field
0       2     selector: [kind, param]
2       4     declared length of the filtered bytes, u32 LE
6       8     coded length: the range-coded stream's byte count, u64 LE
14      ...   range-coded stream, of the FILTERED bytes
```

The selector is `Lz`'s with no reach: `kind` names the filter alone, so a
decoder MUST reject a set top bit, as any other unknown `[kind, param]`
pair, as `Corrupt`. The output length derives from the declared length by
`kind` exactly as for `Lz`, and the decoder undoes the filter after the
stream as `Lz`'s does. Stream bytes past the coded length are `Corrupt`,
fewer are `Truncated`, and the Stored floor binds as for `Lz`: a `Cm` payload
longer than `8 + output length` bytes is `Corrupt` from the header alone.

Every node codes at a probability clamped to `[1/4096, 1 - 1/4096]`, so a
stream of `L` bytes holds fewer than `4096 * L` output bytes; a decoder MUST
reject a declared length past that as `Truncated` before it allocates. A
stream damaged past its header decodes to wrong bytes of the declared
length, which the check value has already refused. A decoder reads the
whole output so far, so it holds the frame's output whole; no `Cm` frame
streams.

### `StaticTables` (`src/static_tables.rs`, ADR-0095)

A trial-selected filter, from the same shortlist and with the same meaning as
`Lz`'s, then the filtered bytes as literals and copies in blocks. Each block
carries the entropy tables its symbols code under, so no model adapts while a
frame decodes.

```
offset  size  field
0       2     selector: [kind, param]
2       4     declared length of the filtered bytes, u32 LE
6       8     coded length: the stream's byte count, u64 LE
14      ...   the stream, of the FILTERED bytes
```

These fields are `Cm`'s, under `Cm`'s rules: no reach bits in `kind`, bytes past
the coded length `Corrupt`, fewer `Truncated`, and the Stored floor binding. A
declared length whose output passes 16 MiB is `TooLarge`.

**Blocks.** The stream is blocks back to back until the declared length is
reached. `u24` is three bytes, little-endian.

```
offset  size  field
0       1     kind: 0 raw, 1 to 4 coded, the value its literal lag
1       3     bytes the block decodes to, u24
raw:
4       ...   those bytes
coded:
4       3     sequence count, u24
7       3     literal stream length in bytes, u24
10      3     sequence stream length in bytes, u24
13      ...   literal stream, then sequence stream
```

A *sequence* is a run of literals, then a copy of at least 2 bytes. Literals
after the last sequence fill the block. A copy may start anywhere in the
output so far and may overlap itself; its distance is a number, or one of the
three repeat slots, which start at 1, 4 and 8, hold the last three distances
used, newest first, and carry from one coded block to the next. A raw block
leaves them alone.

A decoder MUST reject as `Corrupt` a kind above 4, a block of no bytes or past
the declared length, a sequence past its block's end, a copy from before the
output's start, and bytes after the last block. A stream that ends inside a
block, or before the declared length, is `Truncated`.

**Bit fields.** Both streams of a coded block are packed as the raw bit stream
above: most significant bit first, the last byte padded with zero bits. A
decoder MUST reject a stream whose last field does not end in its last byte as
`Corrupt`.

**Literal stream**, empty when the block has no literal. A literal's *context*
is the byte `lag` before it in the filtered output, zero before the output's
start. In order:

1. the table count minus one, 4 bits;
2. a table number for each context 0 to 255, as runs: the number in 4 bits,
   the run length minus one in 4. A number at or past the count, or a run past
   context 255, is `Corrupt`;
3. each table's 256 code lengths, byte 0 first, as 4-bit symbols: 0 to 11 a
   length, 12 a run of 3 to 18 zeros (excess in 4 bits), 13 the last length
   repeated 3 to 6 times (excess in 2 bits), 14 a run of 19 to 274 zeros
   (excess in 8 bits). Symbol 15, a 13 with no length before it, and a run
   past byte 255 are `Corrupt`;
4. the block's literals, each under the table its context picks.

Codes are canonical: assigned by length, then by byte value, the shortest from
all zero bits. Lengths MUST describe a complete code, or one byte alone at
length 1, which then spends no bits; any other set is `Corrupt`.

**Sequence stream**, empty when the block has no sequence. Twelve tables,
each as its *shares*: three for runs, four for offsets, four for lengths, one
for low distance bits. Shares are a count of listed symbols in 6 bits, zero for
a table nothing uses, then for each listed symbol from 0 up its share plus one:
the position of the value's top bit in 4 bits, then the bits below it. Listed
shares MUST sum to 512, and none may be listed past symbol 49, or past 15 in
the low bits' table; anything else is `Corrupt`.

Then the starting states for run, offset, length and low bits, 9 bits each,
then the sequences. Each writes its raw bits first, in the order run, offset,
length, then the bits that move each state to its next, in the order run,
offset, length, low. The state of a field carries over when its table changes,
and the low state moves only on a sequence that has low bits. All four states
MUST end at 0, else the block is `Corrupt`.

A table has 512 states. Its symbols take them in symbol order, as many as their
share, starting at state 0 and stepping by 323 modulo 512. The `i`-th state of
a symbol of share `n`, in rising state order from `i = 0`, holds `x = n + i`:
with `b = 9 - floor(log2(x))`, the next state is `(x << b) - 512` plus the next
`b` bits. Reading a table nothing uses is `Corrupt`.

Symbols stand for values by half octaves. With `h(k)` for `k >= 2` the value
`(2 + k mod 2) << (floor(k / 2) - 1)` plus `floor(k / 2) - 1` raw bits:

| field | symbol | value |
|---|---|---|
| run, and copy length minus 2 | 0 to 15 | the symbol |
| | 16 and up | `h(symbol - 8)` |
| offset | 0 to 2 | that repeat slot |
| | 3 | distance 1 |
| | 4 and up | distance `h(symbol - 2)` |

An offset symbol with 6 raw bits or more writes all but the lowest 4 of them
raw; the lowest 4 are a symbol of the low bits' table.

| field | table |
|---|---|
| run | by the last copy's length: 0 under 6, and at a block's start; 1 under 16; else 2 |
| offset | 1 if the run is empty, plus 2 if the last offset was a slot; no slot at a block's start |
| length | 0 after a slot; else by distance: 1 under 2^8, 2 under 2^14, else 3 |

Offset-bucket/rep-code disjointness (see the invariant below): slots and
distances share the offset alphabet, slots as symbols 0 to 2 and distances from
symbol 3 up, so no symbol names both.

## Invariants (binding on every future method)

- Lossless: decode(encode(x)) == x for all x.
- Stored floor: an encoder MUST NOT emit a frame larger than
  `header + 8 + len(x) + 4` (the header, the `Stored` length field and the
  check value) — fall back to Stored (JOURNAL S1-L1). A decoder MUST reject
  a coded frame that breaks it as `Corrupt` before reading its
  payload (ADR-0069).
- Decoders never panic and allocate at most a bounded multiple of the
  declared output size for any input. For `Lz`, "declared output size" is
  the payload's own length field, which bounds the filtered bytes, and the
  output length derived from it is what the ceiling below caps: the decoder
  never preallocates from it, only grows toward it, and rejects a token the
  instant it would exceed it. For `Cm` it is the same field, and the decoder
  allocates the filtered bytes once that field has passed the ceiling below
  and the stream's 4096-bytes-per-byte bound. For `StaticTables` it is the
  same field again, allocated once it has passed the ceiling below:
  a block is a few dozen bytes however long the copy it names, so no ratio
  bounds it sooner. That output length is itself capped (`codec::MAX_DECODED_LEN`, currently 256
  MiB): a ratio check against the payload's own byte count cannot bound
  this format's amplification, because its adaptive models saturate fast
  enough that a legitimate maximal-ratio frame and a forged header become
  indistinguishable by size alone (measured: a real encode already reaches
  a ~3,158:1 ratio at 60,000 input bytes, with the encoded size barely
  moving as input grows past that). The ceiling is a decoder policy, not a
  wire-format field, so raising it is not a `FORMAT_VERSION` bump. It bounds
  one coded frame's output and the total coded output of a stream the buffered
  `mothergod::decompress` holds in memory; it is no file-size limit, because
  `mothergod::compress` cuts its input into 16 MiB frames up to that length
  (past it, one `Stored` frame) and `mothergod::decompress_to_writer`
  carries a stream of any length at a `max_len` of that or more
  (ADR-0067). `mothergod::decompress_bounded` lets a caller tighten this
  ceiling to its own memory budget (clamped, never raised, since 256 MiB is
  the only value this decoder's worst-case decode time has been measured
  against; `research/JOURNAL.md` S1-P7, S2-A71). A `Cm` or
  `StaticTables` frame's output is capped lower, at 16 MiB
  (`stream_payload::MAX_OUTPUT_LEN`), as `TooLarge` from its declared length
  before any allocation: `Cm`'s because its decode pays a full model walk per
  output byte whatever the stream, and both because their decoders hold the
  output whole. The
  cap is the block length `mothergod::compress` cuts at, so it refuses no
  frame this encoder writes. It orders no method's frame cost against
  another's: the decode time a caller has is its output bound times the
  dearest method's per-byte rate, which is `Cm`'s, so a buffered stream of
  coded frames totaling 256 MiB can cost sixteen times a `Cm` frame at its
  cap. `hostile_decode` in the bench crate measures both rates and prints
  the product for a build (ADR-0090).
- Bit-identical output across platforms for the same input and version:
  IEEE-754 basic float operations (`+ - * /`) are correctly rounded and
  reproducible, but libm transcendentals are not, so nothing on the decode
  path may call one (ADR-0024). This supersedes this document's earlier
  "integer-only probability arithmetic" wording (JOURNAL S1-A5): S1-A5's
  full integer mixer remains a possible future direction (an M5 speed
  lead), not a correctness requirement.
- Known trap: rep-symbol/offset-bucket collision — the founding port bug.
  Any LZ method spec MUST state its offset-bucket/rep-code disjointness
  invariant explicitly.
