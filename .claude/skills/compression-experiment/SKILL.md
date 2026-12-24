---
name: compression-experiment
description: "Use when choosing, running, or recording one compression experiment, or a session of cheap tries on one idea (ADR-0070), including a prerequisite codec or benchmark capability patch needed to measure it."
user-invocable: true
---

# Compression experiment

`research/JOURNAL.md` owns experimental memory and standing leads.
`research/README.md` owns the progress schema.
`research/corpus/POLICY.md` owns corpus separation, acceptance, and quoted
number provenance.
ADR-0070 owns the loop's contract.
This skill coordinates one run without copying those rules.

## Preflight

1. Read `research/JOURNAL.md` in full, then `research/README.md`,
   `research/corpus/POLICY.md`, and `ROADMAP.md`.
2. Inspect open PRs: an open PR is work in flight, do not duplicate it.
   A `claude/*` branch with no PR is a handoff to resume, rebased on
   main, briefed by its commit message and issue thread (#1388).
3. Confirm the codec and benchmark harness can measure the next candidate.
4. Read the job's start, the anchor of the loop's 60% mark (ADR-0070):

   ```
   gh api "repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/jobs" \
     --jq ".jobs[] | select(.name == \"$GITHUB_JOB\") | .started_at"
   ```

   The match holds while `agent-heartbeat.yml` gives the job no `name:`:
   `GITHUB_JOB` is the job's key and the API's `.name` its display name.
   No `GITHUB_RUN_ID`, an empty line, or a non-zero exit is no mark, and
   no mark means no loop: a single candidate (experiment route, steps 4
   to 8 once) or the capability route, with the empty read named under
   Environmental failure.

## Capability route

When measurement is not yet possible:

1. Select the smallest unclaimed codec or benchmark capability patch needed
   for the next experiment.
2. Implement it and prove the capability with focused tests.
3. Run the project quality gates.
4. Record `kind="patch"` through the journal and progress schema.
   Use null deltas only under `research/README.md`'s capability-patch rule.
5. Stop after the capability verdict is recorded.

## Experiment route

When measurement is possible:

1. Select exactly one idea.
   A commissioned charter (ADR-0062) has chosen it: the step its thread's
   newest direction names, else its first numbered step not yet
   finished. A suspect an entry left open is not a step; S2-R47 spent a
   session on one while #2125's step 2 stood unworked.
   With no charter as the item, in order:
   - the journal's top standing lead;
   - one implementable literature idea with its source;
   - one cheap wild swing.
2. State one falsifiable hypothesis naming the expected bits-per-byte effect
   and target data class.
3. Route the idea by what a try changes (ADR-0070).
   A cheap try leaves `decode` unchanged: an encoder-only choice measured
   on the real bitstream, or an unwired model variant priced by its
   class's driver (Drivers below).
   An idea made of cheap tries runs the loop below.
   A try that changes what `decode` does is one candidate, steps 4 to 8
   once, with `decode_cost_delta`.
   A try that makes a level's doc false (`Level`, `src/lib.rs`) is a
   level change, one candidate, steps 4 to 8 once: no gate watches
   encode, so the PR body states the trade as the session's own clock
   around the wired-change pair (Drivers below), `measure` on the
   champion and `delta` on the try, same options, one run each, and the
   doc moves with it. S2-R41's second parse at `-2` is the shape: kept
   on train alone, it would have shipped.
4. Implement the candidate without changing its benchmark, corpus, or
   acceptance guard.
5. Apply the required round-trip and adversarial guards, then measure through
   the corpus policy's train and sealed-validation procedure, by the
   candidate class's keeper driver (Drivers below).
6. Apply the corpus policy's verdict and number-provenance rules unchanged.
   A candidate that changes what `decode` does also records
   `decode_cost_delta` (`research/README.md`), measured with
   `baseline_gate -- speed` before and after.
   Past the speed gate's margin the slice either moves
   `speed::BASELINE_DECODE_COST` with the trade stated in the PR body, or
   is rejected on that trade; the corpus verdict stays the policy's (#907).
   A decode speed claim is another number: the one line
   `baseline_gate -- pair <base binary>` prints (`pair --help` builds the
   base), pasted whole wherever the speed is stated.
   No percentage is typed beside it and no hand-run alternation stands in
   for it (#1978); `no reading` on that line means the slice claims no
   speed.
   A bit-identical cut that reads `no reading` is kept only as work
   removed by construction, shown in the binary, with the code no more
   entangled than before; otherwise it is a rejection entry and no code.
7. Record the mechanism and verdict in both research records, a slice in
   the shape the journal's header gives it: its own entry, one pointer
   sentence in the lead's bullet.
   A rejected candidate is deleted in the same PR, whole: code, tests, and
   the apparatus that measured it; its journal entry is the only trace.
   (PR #752's review read "leaves" as "stays" and 731 lines of rejected
   code landed on main.)
   An accepted candidate stays on main until its wiring slice, with the
   apparatus that reaches it (pairing function, cost sink, experiment entry
   point) and focused tests on all of it, because the code the wiring slice
   ships must be the code that produced the recorded number, and a private
   candidate with no caller is dead code the lint gate refuses.
   The wiring slice deletes that apparatus in the PR that wires
   (PR #600's shape); until then it is code on main like any other, and a
   mutant surviving in it is a test owed, not a deletion (issue #715).
   The scratch driver is deleted with the verdict either way: once the
   numbers are recorded, nothing calls it.
   Numbers live in the research records only.
   An entry names no test and counts none: the tests are in the tree or
   gone with the candidate, and PR #765 cited one that never existed, then
   spent two rounds on counts.
   A module doc cites the journal id and never restates a figure;
   PR #690 carried one count in four places and needed two review rounds to
   correct them all.
8. Run the project quality gates and leave exactly the recorded PR scope.

## Drivers

Every number comes from the bench crate, `mothergod_bench`, never from a
scratch binary of your own: S2-A104, S2-R27 and S2-A106 each rewrote the
pairing driver by hand and the third divided by the wrong byte count
(PR #823).
The candidate's class picks the pair: the try driver reads train only,
the keeper driver reads sealed once.
The class is the stream the candidate prices, not what it changes: a
whole-stream candidate is a model variant too, and the literal pair
prices only the parse's literal stream, which hides the repetition it
models (S1-L6).

- Literal candidate, an unwired model variant priced inside the parse's
  literal stream (issue #828): try `literal_pairing::case_delta_bpb` over
  `baseline::cases()`; keeper `literal_pairing::train_and_sealed_delta_bpb`.
- Whole-stream candidate, one that models every byte with no LZ parse
  before it (charter #1763), priced against `compress`'s real output: try
  `whole_stream::case_delta_vs_real_bitstream` over `baseline::cases()`;
  keeper `whole_stream::train_and_sealed_vs_real_bitstream`, which reads
  both sealed kinds.
- Wired change on real bitstreams: try `baseline_gate -- measure >
  <champion file>` on the champion, then `baseline_gate -- delta <champion
  file>` on the try, which prints each case's move and the train mean and
  never writes `bench/baseline.json`; keeper the same pair with
  `--sealed`, the two sealed kinds at `sealed_seed(CASE_SEED)`. A change
  visible only at a level or past `lz::WIDE_WINDOW` adds `--level <1-4>`
  or `--len <bytes>` to both commands of a pair, the same on each:
  `delta` refuses a file `measure` wrote with other options (S2-A149). A
  candidate that changes what `decode` does has no try (route step 3)
  and takes the keeper alone.
- Rate of the wired walk's lanes: `bit_mix_rate -- measure --lanes <n> >
  <champion file>` in a release build on the champion, then
  `bit_mix_rate -- verdict <champion file>` on the try, both on one CPU
  model; the try passes when it prints `falls_past_margin: Some(true)`,
  and `None`, two models, is no verdict (S2-A161, S2-A163). An unwired
  walk has no rate driver since S2-A213: pair it against `BitMix` in
  `bench/src/bit_mix.rs` first, by the capability route.

## Loop

One idea, many tries, one PR (ADR-0070).
The champion is main at the session's start; a kept try is the champion
for the next.
Per try:

1. State the change and its expected train effect in one sentence.
2. Apply it and measure its train delta against the champion by the
   candidate class's try driver (Drivers above), in the foreground.
   No try generates a sealed case.
3. Keep the try when the train mean falls; otherwise revert it whole.
4. Append a reverted try's `research/progress.jsonl` line now:
   `train_delta_bpb` against the champion it was applied to,
   `val_delta_bpb` null, verdict `rejected`, the mechanism in one sentence.
   A kept try's line waits for step 5, where its verdict exists; note its
   train delta and mechanism with the try. The file is append-only
   (`research/README.md`): a line is written once, with a verdict the
   schema admits, never turned later.

A charter that names a coder class and its room (ADR-0062; #1922's
question 2 is one, its room ADR-0084's) changes which try is kept and
never the verdict (#1990):

- The class's first try is its entry point, kept whatever its delta
  against main: a class that enters above main has nothing else to climb
  from, and step 3 read literally reverted all eight tries of S2-R44.
  After it the champion is the class's best-so-far.
- A rate try, one whose hypothesis is decode cost, is kept on two
  readings, both stated in step 1 and neither enough alone. The train
  mean stays within a stated bound of the class's keeper at the
  session's start: a fixed reference, because a bound read against the
  advancing champion lets drift add up one try at a time. And decode
  cost falls on the class's rate driver, past the margin that driver
  states. S2-A160's it345 held train to six digits, ran no faster, and
  was reverted.
- A class with no rate driver under Drivers has no rate try: the driver
  lands first, by the capability route. S2-A160 priced its walk on a
  scratch clock no review could re-run; that is the gap, not a
  precedent.
- Step 5 stands as written: the keeper whole, once, against main, under
  the corpus policy. The PR body and the journal entry give the keeper's
  train and sealed deltas against main and say the champion was the
  class's.

No try starts past 60% of the heartbeat's `timeout-minutes` from the job's
start (preflight step 4); that mark or the idea's last try ends the loop,
and the session lands:

5. Measure the keeper, main plus every kept try, once on the sealed set,
   by the candidate class's keeper driver (Drivers above).
   The corpus policy's verdict applies to the keeper whole: a sealed
   regression reverts every kept try. Then append every kept try's line,
   in the order the tries ran: its own train delta, the keeper's
   `val_delta_bpb`, verdict `rejected` after a regression and `accepted`
   otherwise. A line carrying another try's sealed read names that try
   in its `corpus` (`research/README.md`).
6. Record one journal entry for the idea: the keeper's mechanism and
   sealed verdict, then its tries in the order they ran, by progress id
   with their train deltas; the lead's bullet gets its one pointer
   sentence.
   The route's record step governs what of the keeper stays on main.
7. Open the session's one PR: the keeper with both research records, or
   the records alone when nothing was kept, under the route's gates.

## Environmental failure

Return the exact blocker without inventing a verdict or measurement.
The calling seat's prompt owns where that operational result is posted.
