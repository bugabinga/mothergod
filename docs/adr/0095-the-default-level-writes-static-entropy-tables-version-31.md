# ADR-0095: The default level writes static entropy tables; version 31

Status: accepted · Date: 2027-01-02 · Applies ADR-0063, ADR-0084 · Amends ADR-0079 (`-4` tries static tables too) and ADR-0080 (the default is no longer the hybrid past 65,536 bytes) · Serves #2183 (S1-P12) · `FORMAT_VERSION` 30 to 31

## Context

ROADMAP M9 holds release 0.1 until the default level encodes and decodes at half of `xz -9e`'s rate or better on both finals, with its aggregate under `zstd -19` on each.
`Method::Lz` decodes one adaptive binary decision after another, and every cut within that format left the decode rate short of the bar.
LZ under entropy tables that the encoder counts and writes ahead of the data decodes a symbol by one lookup; the prototype cleared the bar (`research/JOURNAL.md` S2-A223).
On short frames the tables cost more than they save, so the new method alone would grow them (S2-A225).

## Decision

Method byte 3, `StaticTables`, carries LZ sequences and literals in blocks under Huffman and tANS tables, laid out in `docs/format/SPEC.md`.
`Level::Best` writes a block longer than 65,536 bytes as `StaticTables`, and a shorter one as the smaller of `StaticTables` and `Lz`.
`-1` and `-2` choose as they did.
`-4` codes a block of any length as `Lz`, `StaticTables` and `Cm` and keeps the smallest, so its frame is never longer than `-3`'s.

The encode bar picked 65,536, not the length of the corpus policy's sealed cases.
Size alone says 1 MiB (S2-A225), which reads 0.25 of `xz -9e`'s encode rate; 64 KiB is the longest octave whose margin over 0.5 is not inside the measuring pool's own spread (S2-A229).
The cutoff is the encoder's constant: a decoder reads the method byte, so moving it is no format change.

`FORMAT_VERSION` becomes 31 and, under ADR-0063, retires version 30 in the same PR.

## Consequences

Both finals read M9's bar as met, in one session on one Intel Xeon 6975P-C (S2-A232); the published report's own pass decides it.
A version 30 frame no longer decodes and must be re-compressed.

Some inputs past the cutoff grow: local files of 64 KiB to 512 KiB came out 0.9% to 1.7% larger than version 30's `-3` wrote them, the mean of each octave as the review of #2401 read it on this encoder, Base64 and JSON records more (S2-A225).
The sealed kinds, read once at two lengths past the cutoff with every constant fixed, show the same trade in bits/byte:

| sealed kind | bytes | `-3`, version 30 | `-3`, version 31 | change | `zstd -19` |
|---|---|---|---|---|---|
| `access_log` | 262,144 | 0.74988 | 0.75946 | +1.28% | 0.76031 |
| `access_log` | 1,048,576 | 0.72116 | 0.71989 | -0.18% | 0.73087 |
| `gradient_image` | 262,144 | 5.50497 | 5.71082 | +3.74% | 7.49872 |
| `gradient_image` | 1,048,576 | 5.56821 | 5.71768 | +2.68% | 7.34383 |

`research/corpus/POLICY.md` is not amended: its cases are 50,000 bytes, where the smaller frame is kept and none can grow.
ROADMAP M9 permits the trade past the cutoff: rung 1 is the floor the bar may spend into.

`-4` pays for its third candidate in encode time, 11% more on Silesia and 4% on Canterbury, where `Cm` still writes every frame it wrote before (S2-A232).

A `StaticTables` frame decodes whole, as a `Cm` frame does, where an `Lz` frame streams; its output is at most 16 MiB.
`Lz`'s encoder stays alive under `-3` for short blocks alone; cheaper tables on short frames would remove it.

## Rejected alternatives

**`StaticTables` at every length.**
It grows both sealed cases at their 50,000 bytes (S2-A224), which the corpus policy refuses.

**`-4` without static tables.**
Faster by the share above, and it writes a larger file than `-3` where the tables beat both adaptive methods: 501,686 bytes against 501,080 on 1,000,000 uniform nibbles.
A level a user picks for size does not lose to the default.

**Both methods up to 1 MiB.**
Smaller output, at half the encode rate the bar asks for (S2-A229).
