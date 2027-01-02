# research/

The project's experimental memory. Agents: read `JOURNAL.md` before any codec
work; append to both files for every experiment.

## progress.jsonl schema

One JSON object per experiment, append-only.
A line that breaks this schema is corrected in place, by a PR that drops no
figure (#2078, #2366).

```json
{
  "id": "it42",
  "date": "2026-08-20",
  "kind": "param | patch | literature | wild | corpus",
  "hypothesis": "one sentence",
  "verdict": "accepted | rejected",
  "train_delta_bpb": -0.12,
  "val_delta_bpb": -0.08,
  "corpus": "name@rev, slice size",
  "decode_cost_delta": 0.4,
  "mechanism": "why it worked/failed, one sentence",
  "commit": "sha or PR number, if merged"
}
```

Numbers are bits/byte deltas vs the current champion (negative = better);
in a loop session (ADR-0070) the champion is main plus the tries kept
before this one.
The byte is the case's whole input, `CASE_LEN` for baseline cases, never a
sub-stream's symbol count: it174's first figures divided by literal count and
overstated the train mean 80x (PR #823). The bench crate's pairing driver
(#828) owns that division so no scratch binary redoes it.
`train_delta_bpb` is read on train data or it is `null`, never a held-out
final's figure (`corpus/POLICY.md`, #2366).
A record that read no size delta on train data, such as a finals-only read,
a rate reading or a run of external tools, carries `null` in both delta
fields; its `corpus` says why and states the figure it did read.
`0.0` with no train read is for a change that by construction moves no
output byte.
`val_delta_bpb` comes from the sealed validation set — an accept requires
train improvement AND no validation regression.
For a `kind="patch"` whose sole purpose is enabling measurement and which has
no comparable benchmark, `train_delta_bpb` and `val_delta_bpb` are `null`.
Its verdict is `accepted` when the focused capability tests pass, otherwise
`rejected`.
A `rejected` record may carry `val_delta_bpb` null beside a train figure,
because the sealed set can only veto an accept.
A try the research loop reverts on its train delta (ADR-0070) always does:
the sealed set is read once per session, for the keeper, and a kept try
carries the keeper's `val_delta_bpb`.
An `accepted` record may too, when it puts no change to the shipped codec up
for acceptance: a scratch prototype, or a reading of commits already landed.
Its verdict is the hypothesis's alone, and its `corpus` says the sealed set
was not read and why (#2410).
A kept try that is not the session's last kept try names the keeper's id
in its `corpus`, because its sealed figures are not its own build's
(#2078).
Null deltas are invalid for every other record.

`decode_cost_delta` is required on a slice that changes what `decode` does
(a wiring slice, a format bump) and absent otherwise: the change in
`baseline_gate -- speed`'s decode cost against the champion's
(positive = slower): instructions per decoded byte, one number on every
CPU model, on every line after `it501` (issue #1184's gate swap);
calibration steps per decoded byte, measured on the same machine in the
same session, on `it501` and every line before it. A slice whose cost lands past `speed::MAX_SLOWDOWN`
of `speed::BASELINE_DECODE_COST` fails `baseline_gate check`, so the constant
moves in that PR with the trade stated; ROADMAP's SPEED floor is defended
there, not by the ratio alone (#907).

Iterations it1–it41 happened in the founding session before this repo
existed; the surviving record (it1–it31) is archived verbatim in
`imports/session-1/` (`research_state.json`, `progress.jsonl` — note the
archive's older schema). This file is the new-era log only; do not mix the
two or fabricate archive rows here.

## corpus/POLICY.md

Rules for what may be benchmarked and how the corpus may grow. Read it before
adding data or quoting numbers.
