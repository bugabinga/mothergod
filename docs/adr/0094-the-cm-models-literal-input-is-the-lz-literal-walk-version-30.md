# ADR-0094: The `Cm` model's literal input is the `Lz` literal walk; version 30

Status: accepted · Date: 2026-12-24 · Applies ADR-0063 · Serves charter #2131 · `FORMAT_VERSION` 29 to 30

## Context

The `Cm` model's first mixer input, and the walk that drives its bit tree, was `Literal::walk_logit_sse`: six frequency-bank experts, a surprise-gated floating-point mixer and a calibration table.
ADR-0085 moved every `Lz` literal to `literal::bit_mix::BitMix`, two byte-keyed experts mixed in integer fixed point, and left `Cm` on the six-expert walk.
S2-R53 timed that walk at 21% of `-4`'s encode, the largest removable block, and dropping the input outright cost 0.66% of size on four Silesia slices; S2-A210's decode profile put its node step at 17%.
The other twenty hashed contexts already cover orders 2 to 8, so the literal input's own share of the prediction is small (`research/JOURNAL.md` S2-R53).

## Decision

`cm_path::CmPath` walks each byte with a fresh-per-frame `BitMix` and feeds the mixer `stretch` of its fixed-point probability divided by `2^24`, exactly.
A fresh mixer still weighs that input 1 and every other input 0.
Nothing else in the model, the payload layout or the method byte changes.

`FORMAT_VERSION` becomes 30 and, under ADR-0063, retires version 29 in the same PR.

## Consequences

Every `Cm` frame's probabilities differ from version 29's, so a version 29 frame no longer decodes and must be re-compressed.
`-4` decodes the speed gate's cases in about 15% less time and encodes in 13% to 17% less on two local samples; train and sealed means fall, and real files read up to about 0.75% larger, by the figures in S2-A212.
The `Cm` model and the `Lz` literal stream now share one literal model, the one `docs/format/SPEC.md` already named for `Cm`.
`Literal::walk_logit_sse` and `SurpriseLogisticMix` have no frame left that codes through them; their removal is a follow-up of its own.
`-4` stays far from charter #2131's bar; this is one part of a route, not the route.

## Rejected alternatives

**Dropping the literal input.**
S2-R53 measured it: 21% of encode time for 0.66% of size on Silesia slices, where the swap keeps an order-1 view and costs less.
