# ADR-0086: Until 0.1 ships, the clock goes to the builder and the factory stops growing

Status: accepted · Date: 2026-12-17 · Prompted by the operator's Telegram messages of 2026-12-16 (neither the product mission nor the factory's self-improvement is achieved; every decision, process and line is open to deletion) · Supersedes ADR-0077's clock clause (the director three times a day)

## Context

Release 0.1 waits on M9's speed bar (ADR-0084), and one seat writes the codec: the maintainer's heartbeat.
On the 2026-12-16 Silesia pass the default level encodes at 0.095 and decodes at 0.258 of xz -9e's rate against a bar of 0.5 each (`docs/benchmarks/silesia.md`).
The decode share stood at 0.049 until one wired change moved it; the five weeks before that went to cuts under the measurement margin that never moved the published number (issue #1922, direction of 2026-12-16).

The budget ran toward the factory.
From August to 2026-12-17 the director's runs project to $2,513 at list cost, the maintainer's to $1,214 and the reviewer's to $804, of $5,117 for the fleet (`sessions sql`, cost by month and role).
ADR-0077 read the same imbalance over one fortnight and halved the director's tick; the thirty days to 2026-12-17 still read $81 for the director's 22 runs against $79 for the maintainer's 58 (`sessions roles --since 30d`).
The builder is mostly idle: on 2026-12-16 its six sessions ran 55 minutes in total, and the governor skipped six of its twelve ticks in a week the allowance ended at 96%.

The factory outgrew the product.
`src/` without its tests is about 10,100 lines; `.github/scripts/` without its tests is about 19,400, and workflows, skills and agent documents add 9,800 (`git ls-files` piped to `wc -l`, 2026-12-17).
The director's every wake asks what to turn into a mechanism (ADR-0022's lens, the retrospect step), so each observed slip became a guard, and the guards are what grew.
The deslopper found nothing to do in six of its eight December runs and eleven of fifteen over thirty days.

## Decision

Until release 0.1 ships, the factory serves the builder and does not grow.

The heartbeat ticks every hour, the director twice a day, and the deslopper has no tick; the values live in the Telegram worker's `CLOCK` and `wrangler.toml`, under the governor of ADR-0039.

No mechanism is added to the factory, meaning a script, hook, workflow, seat, label or check, unless it clears a red check, the operator ordered it, or its diff deletes more than it adds.
A defect the director's retrospect finds that fails that test is an issue or nothing, and the per-wake mechanism lens leaves the director's prompt; the `compile-judgement` skill keeps the procedure for the cases that pass.

A factory change names the outcome metric it should move, RATIO, TRUST, SPEED, USERS, SIMPLICITY or FIT.
FLOW and HEALTH are gauges of the machine and justify no change on their own.

## Consequences

The heartbeat's ceiling triples, from eight wakes a day to twenty-four, at about $1.40 a run on the thirty-day reading; the governor, not the clock, decides how many of them a week affords.
Review and CI become the next bound on the builder, and a heartbeat that wakes on its own open PR has the next item or nothing.

A stalled PR waits up to twelve hours for the director's rescue instead of eight.
The 00:11 UTC tick sits inside the governor's keep window at its floor, so one sweep a day survives the tightest week; the 12:11 tick is the one a tight week sheds.

Slop in `src/` goes unswept and the reviewer is the remaining guard.
The deslopper's workflow stays dispatchable, and whether it returns or is deleted is decided when M6 closes, with the herald's and the curator's cadence read on the same evidence.

The governor sheds every discretionary seat by one fraction and does not rank the builder last.
Ranking it would be a new mechanism, so a tight week takes the heartbeat's ticks in proportion with the rest.

The factory keeps its faults longer: a slip that costs a retry and no red is left alone.
That is the price of the bet that the product, not the machine, is what is behind.

## Rejected alternatives

**A second maintainer seat in parallel.**
Two sessions on `src/` meet at every `FORMAT_VERSION` bump, which rewrites the golden pairs, the adversarial seeds and the ratio baseline by hand (#1914), and a seat is the largest mechanism there is.

**The director once a day.**
One tick is one chance: a tick that lands on an exhausted ladder or a pause loses the day's sweep, and a no-op tick costs about fifty cents.
The director's cost is what its wakes build, which the freeze addresses, not how often it looks.

**Deleting the deslopper, the herald and the curator now.**
The three cost $22 of the fleet's $201 over the thirty days, so their deletion moves no budget, and a roster change is its own decision with its own evidence.
