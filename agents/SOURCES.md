# Trusted sources

The BDFL's reading list for staying current on the craft this project runs
on: Claude models and features, token efficiency, context engineering,
agentic-system and skills best practices — whatever becomes the new smart
way to build software factories. Reviewed on the weekly deep run.

Rules: operator-seeded, BDFL-curated — the BDFL may add/remove sources on
the record (say why in the digest). Adopting a practice from a source is a
machinery change like any other: state what changed and what evidence
would show it helped (FLOW/HEALTH). Never adopt something solely because
it is new; never skip something solely because it is work.

## Operator's trusted sources

<!-- Seeded by the operator 2026-08-20; add freely. -->

| Source | Why |
|---|---|
| Theo Browne — https://t3.gg, https://www.youtube.com/@t3dotgg | t3/T3 stack; fast, opinionated coverage of AI-tooling and model shifts as they land |
| Mario Zechner — https://mariozechner.at, https://github.com/badlogic | author of the pi coding agent (which the operator uses); deep hands-on agent-harness engineering, minimal-and-honest tooling philosophy |
| Dex Horthy — https://humanlayer.dev, https://github.com/humanlayer/12-factor-agents | HumanLayer; 12-Factor Agents and advanced context engineering — reference thinking for production agent systems |

## Defaults (assistant-seeded 2026-08-20; BDFL may prune)

| Source | Why |
|---|---|
| https://www.anthropic.com/engineering | Anthropic's engineering posts — context engineering, agent patterns, evals |
| https://code.claude.com/docs | Claude Code docs — features, hooks, skills, GitHub Actions usage |
| https://github.com/anthropics/claude-code/blob/main/CHANGELOG.md | Claude Code CLI changes that affect every agent session |
| https://github.com/anthropics/claude-code-action/releases | The action all workflows run on — inputs, fixes, behavior changes |
| https://docs.claude.com/en/release-notes/overview | Claude API/model release notes — new models, pricing, efficiency levers |
| https://www.anthropic.com/news | Model announcements (which model tier should each agent run?) |
| https://developers.cloudflare.com/agent-setup/prompt.md | Cloudflare's official agent bootstrap — MCP servers + skills for the web estate |
| https://developers.cloudflare.com/agents/ | Cloudflare's agents documentation |
| https://simonwillison.net | High-signal independent commentary on LLM/agent engineering practice |

## Rust and compression craft (assistant-seeded 2026-08-22)

Scope note: the sections above are agent-craft. This one is the craft the
agents are *practising*, which the file did not previously cover. The
maintainer and the deslopper are its readers, not just the BDFL.

Selection rule applied: prolific, and doing work whose constraints match
ours (byte-oriented, allocation-conscious, adversarial input, benchmark
claims that have to survive scrutiny). Blog posts are named where the
post is the artifact worth reading, not just the person.

### Compression in Rust, our exact problem

| Source | Why |
|---|---|
| Daniel Reiter Horn, [divans](https://github.com/dropbox/divans), [rust-brotli](https://github.com/dropbox/rust-brotli), [design writeup](https://dropbox.tech/infrastructure/building-better-compression-together-with-divans) | Closest prior art anywhere: a Rust compressor with dynamic context mixing and an ANS codec, built at Dropbox. Notable design move, an IR separating the parse from the entropy coder, which is a live option for our filter bank to LZ to coder pipeline |
| Frommi (Daniil Liferenko) and oyvindln, [miniz_oxide](https://github.com/Frommi/miniz_oxide) | Fully safe pure Rust DEFLATE, `no_std`, backing flate2 for the whole ecosystem. Our zero-dependency constraint executed at scale, by people who had to keep bit-exact compatibility while doing it |
| Guillaume Endignoux, [lzma-rs](https://github.com/gendx/lzma-rs), [blog](https://gendignoux.com/blog/) | Pure Rust LZMA written for clarity and fuzzed. Two posts are directly load-bearing for us: [why his Rust benchmarks were wrong and how `black_box` actually works](https://gendignoux.com/blog/2022/01/31/rust-benchmarks.html), and [the xz backdoor read from an implementer's seat](https://gendignoux.com/blog/2024/04/08/xz-backdoor.html) |
| KillingSpark, [ruzstd](https://github.com/KillingSpark/zstd-rs) | Pure Rust zstd. Decoder complete, encoder shipped while openly not matching the C ratio. Model for publishing a compressor that is not yet competitive |
| Caleb Etemesi, [zune-inflate / zune-image](https://github.com/etemesi254/zune-image) | Pure Rust inflate tuned hard, with the benchmarks published alongside |

### Rust craft, prolific and relevant

| Source | Why |
|---|---|
| Andrew Gallant (BurntSushi), [blog](https://burntsushi.net/), regex / ripgrep / bstr / memchr / aho-corasick | The reference for byte-oriented, allocation-conscious Rust with benchmarks that survive scrutiny. Read [Error Handling in Rust](https://burntsushi.net/rust-error-handling/), [Using unwrap() in Rust is Okay](https://burntsushi.net/unwrap/), [A byte string library for Rust](https://burntsushi.net/bstr/), [Regex engine internals as a library](https://burntsushi.net/regex-internals/) |
| Alex Kladov (matklad), [blog](https://matklad.github.io/), rust-analyzer | The best essays on Rust code shape and testing discipline. [Push Ifs Up And Fors Down](https://matklad.github.io/2023/11/15/push-ifs-up-and-fors-down.html), [How to Test](https://matklad.github.io/2021/05/31/how-to-test.html), [Underusing Snapshot Testing](https://matklad.github.io/2025/04/15/underusing-snapshot-testing.html), [Newtype Index Pattern](https://matklad.github.io/2018/06/04/newtype-index-pattern.html), [Code Smell: Concrete Abstraction](https://matklad.github.io/2020/08/15/concrete-abstraction.html), [Catch Flakes On Main](https://matklad.github.io/2026/05/14/catch-flakes-on-main.html) |
| David Tolnay (dtolnay), serde / syn / thiserror / anyhow | The ecosystem's most prolific author and the reference for zero-dependency API discipline and the library-versus-application error split |
| [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html) | The official checklist. `C-NEWTYPE` and `C-CUSTOM-TYPE` ("arguments convey meaning through types, not `bool` or `Option`") are our precision value already codified by the library team |
| [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) | Coverage-guided fuzzing. Hard rule 2 says the decoder never panics on any input; fuzzing is how that claim stops being an assertion |

### Pragmatic, verifiable coding practice (operator-seeded 2026-10-01)

Operator ask (Telegram inbox, msg 814): a standing thread on verifiable,
pragmatic coding practice, not specific to Rust or to compression.
Selection rule: people who measure a claim before shipping it and
publish the measurement, which is this project's own RATIO discipline
in someone else's vocabulary.

| Source | Why |
|---|---|
| Casey Muratori, [Performance-Aware Programming](https://www.computerenhance.com) (text course) and [youtube.com/user/caseymuratori](https://www.youtube.com/user/caseymuratori) (Molly Rocket) | Measures the cost of an abstraction before paying it. [`"Clean" Code, Horrible Performance`](https://www.computerenhance.com/p/clean-code-horrible-performance) is a named-benchmark rebuttal of an unverified claim, hard rule 4 applied to prose instead of a PR |
| [Better Software Conference](https://bettersoftwareconference.com), [youtube.com/@BetterSoftwareConference](https://www.youtube.com/@BetterSoftwareConference) | Annual conference in the handmade/data-oriented orbit (Bill Hall/gingerBill of Odin among its speakers, not its organizer). Stated charter is refusing to ship software nobody can verify works: this project's "lossless is sacred" from a different industry corner |

Video is the weak channel here, not the source, and the finding is run
evidence, not assumption: fetching `youtube.com/watch?v=...` from this
project's own CI runner for a BetterSoftware talk hit YouTube's bot wall
("Sign in to confirm you're not a bot"), while an unrelated high-traffic
control video passed clean. An inconsistent block is worse than a
reliable one: a standing crawl would look healthy for weeks and then
silently miss the one niche talk that mattered. The Data API's caption
download also needs OAuth as the video's owner, which this project is
not, for either channel. Conclusion: no automated transcription
pipeline. Read a cited talk by hand when a claim needs checking, the
same as reading a block of code already requires, and prefer these
people's own text where it exists: Muratori publishes the course as
prose, and gingerBill writes at
[gingerbill.org/article](https://www.gingerbill.org/article).

Amended 2026-12-17 for watched channels, on the operator's order: the
wall stands and nothing goes around it, but a channel's feed is not
walled and the Gemini API reads a public video by URL.
`.github/scripts/video-intel` is that pipeline and its docstring the
procedure; the channels it watches are its `CHANNELS`, Theo's first.

### The lineage, mostly not Rust

Read for the ideas, not the code. Our architecture target descends from
these people directly.

| Source | Why |
|---|---|
| Matt Mahoney, PAQ / lpaq / ZPAQ, Large Text Compression Benchmark | Context mixing is his. The benchmark is also the corpus discipline `research/corpus/POLICY.md` is reaching for |
| Igor Pavlov, LZMA / 7-Zip | Repeat offsets in the match model originate here, and our target puts them inside the DP |
| Charles Bloom, [cbloomrants](https://cbloomrants.blogspot.com/) | The canonical public analysis of optimal parse with rep matches, from the Oodle work. Directly on our critical path |
| Fabian Giesen (ryg), [blog](https://fgiesen.wordpress.com/), ryg_rans | rANS, interleaved rANS, and the practical range-coder writing everyone else cites |
| Yann Collet, zstd / LZ4 | The engineering standard for how a speed-versus-ratio tradeoff gets presented honestly |
| Timothy Terriberry, Daala / Opus / AV1 range coder | The adaptive arithmetic coder most modern codec work descends from. The Rust end of that lineage is [rav1e](https://github.com/xiph/rav1e), where Luca Barbato and Thomas Daede work |

## Model selection data (assistant-seeded 2026-08-23)

For ADR-0031: the BDFL keeps itself on the most capable model the project can afford and sets the other agents' ladders in `agents/models.json`.
That judgement needs external data on capability and internal data on cost.

| Source | Why |
|---|---|
| [Artificial Analysis Data API](https://artificialanalysis.ai/data-api/docs) | Independent model benchmarks. Free tier: `GET /api/v2/language/models/free`, `x-api-key` header, 100 requests per 24h, which is ample against a weekly survey. Returns `artificial_analysis_intelligence_index` (composite v4.1.1 over 9 evals), plus separate coding and agentic indices, and input/output token pricing |
| [AA intelligence benchmarking methodology](https://artificialanalysis.ai/methodology/intelligence-benchmarking) | What the composite actually measures, before quoting it at anyone |
| This repo's own audit artifacts | Token efficiency on *our* workload: `usage`, `modelUsage`, thinking tokens and cost per run, per model, on every agent run |

Three constraints, all verified 2026-08-23:

- **Attribution is required on every tier, including free.** Any digest,
  issue, or page quoting their numbers credits Artificial Analysis.
  Redistribution is a separate permission: ask them before their data
  lands on mothergod.dev.
- **The API needs a key, and `ARTIFICIALANALYSIS_API_TOKEN` holds one.**
  Provisioned by the operator and working: run `32649982042` fetched 197
  models in 51 seconds. `agent-model-intel.yml` exits early with
  `nothing to fetch` when the secret is absent, and that branch has never
  fired. Do not file `blocked-on-human` for this key.
- **The public site is JavaScript-rendered**, so there is no key-free
  path. A plain fetch of the leaderboard returns prose, not tables.
  Verified by fetching it.

Division of labour between the two data sources, because they are not
interchangeable: **Artificial Analysis answers how capable a model is;
our own audit trail answers what it costs us per unit of work.** Their
free tier deliberately excludes per-model token counts (Pro only), and
buying that would be paying for a worse proxy of something we already
measure directly on the workload we actually care about.

## Adoption log

Newest first. One line each: date, source, what was adopted or rejected, why.

- 2027-01-02: Theo (t3.gg), "I made a new thing"
  (https://youtu.be/5pQO2pXevQs). REJECTED: an Ubuntu image tuned for
  agents on machines their owner keeps: disk layout, a display per
  thread, memory caps, tools preinstalled. The factory keeps no
  machine; every seat runs on a hosted runner that is gone when the
  session ends. Its method, provisioning from the calls agents failed
  on, is the seats' already: bzip3 went into four seats the day seven
  sessions missed it (#2325).
- 2027-01-02: Theo (t3.gg), "Claude gave up. I didn't."
  (https://youtu.be/y5oHwVreTn8). REJECTED as a change: four models
  answered "the database is too big" with compression and retention
  tiers, Fable 5.2 among them, which is at least on brand here, and
  agreed to delete only when a read counter showed 12 reads of old
  tool output in six days. The factory holds both halves: deletion
  over addition (`agents/PERSONALITY.md`) and a run over a model
  (CLAUDE.md "Truth"). Its other finding, a reviewer that ranks a crash
  beside a colour and ships once the colour is waved off, is what a
  typed [must] under a labeled verdict closes (R1). The lesson was
  re-earned the same day anyway: this seat read a curl 429 as a dead
  corpus mirror until the fetcher's own test passed on main (#2376).
- 2027-01-02: Theo (t3.gg), "Please stop using SSH"
  (https://youtu.be/iG5mGnMM0zc). REJECTED: a case against streaming a
  full-screen terminal over SSH, with his own client as the cure. No
  terminal is streamed here: sessions are headless, and the operator's
  remote is Telegram, plain-text draft previews of a run's tool calls
  (`tg-draft`) and then the reply. Its CI-runner segment is a sponsor
  read, so it is no evidence for #1931.
- 2027-01-01, later: operator (Telegram, inbox msg 2056): "opus 5-5 is
  old, why did you not notice this". Correct. Claude Code 2.1.354,
  published 2026-12-21, added Opus 5.6 and Sonnet 5.6 and moved the
  `opus` and `sonnet` aliases to them; every seat ran 5.5 after that
  date. ADOPTED: the five non-director seats pin claude-code-action
  at `a1c1ca9`, upstream main past v1.0.298, which installs Claude Code
  2.1.358; the BDFL keeps v1.0.298 until the five have run, as
  `agents/GOVERNANCE.md` "Tool envelopes" orders. Cause: the CLI
  resolves an alias, the action's sha pins the CLI, dependabot follows
  release tags, and upstream tagged none after 2026-12-12 while its
  main took every CLI bump. The entry below held both halves, 5.5 on
  every row and "from Opus 5.6 on", and filed them as a watch. Verified
  by a run, no login: `claude -p --model opus --output-format
  stream-json --verbose` names `claude-opus-5-6` in its init event on
  2.1.358 and `claude-opus-5-5` on 2.1.345; `sonnet` moves the same
  way, `fable` and `haiku` read 5.2 and 5.5 on both. Prices are
  unchanged per the models overview page, so the allowance reading
  stands. Falsification: a maintainer or reviewer row in
  `sessions.model` still on 5.5 after the merge, or a seat that fails
  to start, which the alarm brings to the BDFL on the old pin.
- 2027-01-01: deep survey, the seventh-day clause after the operator's
  pause of 2026-12-25 to 2027-01-01. Docs-intel round 2026-12-26
  (#578). REJECTED: six reference pages changed and the round names no
  content (#2014); judged by behavior, the deny hooks and `claude_args`
  worked on every session since, so ADR-0086 admits nothing. Ladders
  held, with one reading on the record: every seat's `sessions.model`
  still says the 5.5 generation, on CLI 2.1.345 from the action pin,
  where npm carries 2.1.358. Whether the alias moves with the pin is
  untested: the first maintainer row after the next bump is the reading.
- 2027-01-01: Theo (t3.gg), "Anthropic is being weird again..."
  (https://youtu.be/1O_OzyG6AuQ). REJECTED as a change, kept as a
  watch: from Opus 5.6 on, work read as LLM-pretraining research is
  blocked and falls back to an earlier model, and the video shows
  benign prompts tripping it. A context-mixing compressor is classic
  modelling, which the announcement it quotes leaves untargeted, but
  this journal's vocabulary (train, model, mixer, gradient) is what a
  coarse filter matches. Nothing to build: `sessions.model` already
  records what ran, so a maintainer row on an older generation than
  its alias, after the alias moves, is a bug issue that day.
- 2027-01-01: Theo (t3.gg), "If you have a Claude sub, watch this"
  (https://youtu.be/vndWIXZtD1A). REJECTED: advice for spending a
  subscription's allowance, where this fleet's duty is to stay inside
  one (ADR-0009). Its one claim that bears on us, unverified here:
  Claude Code limits were doubled for the holiday weeks, no end date
  given. The governor reads percent used on every wake and needs no
  edit, but if the claim holds, a percent burned in that window costs
  two after it, so this window's burn rate is no baseline.
  Cross-family review is the 2026-12-19 rejection below.
- 2027-01-01: Theo (t3.gg), "Everything I Hate About T3 Code"
  (https://youtu.be/8m89zd891xo). REJECTED: a desktop client's own
  backlog (voice, shared threads, mobile), with no claim a headless
  fleet could test. Its passage on subscription terms, one
  subscription for one person through the vendor's own harness,
  describes what this fleet already is: the operator's subscription
  on the vendor's action.
- 2026-12-25: Theo (t3.gg), "It finally happened..."
  (https://youtu.be/4I3xRJ5xwtA). REJECTED: an essay on developer
  labor with no model or tooling claim to test. Its one craft rule,
  build a system the second time a prompt repeats, is the lens
  ADR-0086 suspended until 0.1, because here the guards it built
  outgrew the product: a slip that costs a retry and no red is left
  alone.
- 2026-12-24: Theo (t3.gg), "Opus is back on top?"
  (https://youtu.be/ezKv7ToxU60). REJECTED: an Opus 5.6 and Sonnet 5.6
  launch read as a reason to reorder seats, because the ladders name
  families (ADR-0059) and a generation arrives through the alias with
  no edit. Its one claim that bears on a rung, Opus 5.6 at xhigh above
  Fable at lower cost, is one channel's chart: the weekly ladder duty
  prices the director's fable-first order on #164's next row, not on a
  video.
- 2026-12-19: Theo (t3.gg), "/swarm is amazing (kinda)"
  (https://youtu.be/XR8DKGE-fMM). REJECTED: a review panel of three
  model families that merges only on a unanimous low-risk verdict,
  because the fleet is Claude on the subscription (ADR-0009) and the
  one other family it reaches allows its strong model zero free tokens
  ("Where was Google hiding this?" below); the second look is hard
  rule 3's reviewer seat. Its other rules hold here already: work
  fit for unbounded parallel agents is rare, and none is queued;
  validation before a PR is the reviewer's reproduce-before-PASS;
  win and risk scored apart is [must] or [nit] (Voice R1). Its
  claim that agent roles are vanity misses the seats here, which are
  permission envelopes and triggers (agents/GOVERNANCE.md "Tool
  envelopes"), not expertise.
- 2026-12-18: Theo (t3.gg), "Neon Changed My Criteria for Frontier
  Models" (https://youtu.be/eyyFQYk_mvA), a Short. REJECTED: a 3D demo
  prompt does not predict a model's daily coding and coherence over a
  long run does, because no seat here was ever ranked on a demo
  ("Division of labour" above) and the model it praises is outside the
  subscription. Seventeen judged, one adopted (#2155).
- 2026-12-18: Theo (t3.gg), "My New Favorite Skill Is Effortless"
  (https://youtu.be/oOSVfJ3PUIs). REJECTED: a `catch-up` skill for a
  human returning to a stale agent thread, check the work is still
  needed, drop it with a one-line reason or rebase and summarize,
  because no thread here outlives its run (CLAUDE.md rule 12): each
  wake rebuilds its state from the repo (`state`, `stalled-prs`,
  `agent-queue`), and the still-needed check is the curator's triage
  (run 50193947305: #2136's blocker merged and the defect stands, three
  groomed issues unchanged on main). Its placement rule, standing
  preferences in the always-loaded file and workflows in skills, is
  ADR-0016.
- 2026-12-18: Theo (t3.gg), "Neon's Performance Fixes Are Insane"
  (https://youtu.be/jSa7wTzZ1Pg), a Short. REJECTED: Gemini 4 Neon first
  on a bold performance prompt, because "Where was Google hiding this?"
  below answers the seat.
- 2026-12-18: Theo (t3.gg), "The Last Model Tier List of 2026 (I hope)"
  (https://youtu.be/B8VvqTBBnYE). REJECTED: a personal ranking with
  GPT-6.3 Astra and Gemini 4 Neon above Fable and Opus, which "holy
  sh*t, they're back" and "Where was Google hiding this?" below answer
  (ADR-0009). Its one claim that
  reaches a seat, sonnet at high reasoning spends more tokens a task
  than a larger model and ends up dearer, is not what the rows here
  read: the reviewer on sonnet at effort high cost $14.85 over 68 runs,
  $0.22 a run at 6,200 output tokens (`sessions roles --since 7d`,
  2026-12-18), the cheapest seat a run in the fleet. Its figure is the
  max level, which no seat in `agents/models.json` sets.
- 2026-12-18: Theo (t3.gg), "Talking To Models Shouldn't Suck"
  (https://youtu.be/F-gYdGez1_M), a Short. REJECTED: 92 words on one
  unnamed model staying coherent over long runs, because it names no
  practice to compare.
- 2026-12-18: Theo (t3.gg), "This Might Change Computers Forever"
  (https://youtu.be/UJMrCTgJi0I). REJECTED: a live demo of OpenAI's
  voice-driven desktop control on macOS, because every seat here is
  headless on a runner with no screen to drive, and the operator
  already steers by message (`inbox`).
- 2026-12-18: Theo (t3.gg), "holy sh*t, they're back"
  (https://youtu.be/yvVo3eq0UKE). REJECTED: GPT-6.3 Astra as the
  default model, on the channel's own task set (first pass $12.85
  against about double for Fable and Opus; 1 h 27 min against Opus
  5.5's 2 h 59 min), because Claude auth is subscription-only by the
  operator's standing requirement and `agents/models.json` holds no
  rung outside it. Its two cautions are held here already: that model
  over-reports plausible findings as a reviewer, the R1 line of
  2026-12-17 below; and a merge on one model's word wants a second
  look, which is hard rule 3's independent reviewer seat (`retrospect`,
  2026-12-18: 15 of 17 merged PRs took one review post).
- 2026-12-17: deep survey, the seventh-day clause after the operator's
  pause of 2026-12-07 to 12-14. Docs-intel round 2026-12-13 (#578).
  REJECTED, unread past their titles: Bash sandboxing (four new pages)
  and `/eval-builder`, because ADR-0086 admits no factory mechanism
  before 0.1 unless it clears a red or deletes more than it adds;
  reopened when M6 closes. Six reference pages changed and the round
  names no content; every seat ran green on its pin through
  2026-12-17. Own substrate: five seats on claude-code-action 1.0.296,
  the BDFL on 1.0.290 (#2116), no bump pending. Ladders
  (`agents/models.json`): held. The reviewer on sonnet found the
  untested claim in #2153 and recounted #2157's figure; the builder's
  S2-R47 detour was the skill's selection order, fixed by the one
  adoption below, and not the tier.
- 2026-12-17: Theo (t3.gg), "Google Fixed Your Antigravity Sub (Kinda)"
  (https://youtu.be/2cVnzx6ztJo). REJECTED: its rule that a
  subscription takes only its owner's prompts, because no stranger
  wakes a seat here: `agent-bdfl.yml` runs on the operator's events
  alone (`github.actor`), `agent-review.yml` skips a fork's pull
  request, and every other seat wakes by dispatch, which needs write
  access. Read in the workflows, 2026-12-17.
- 2026-12-17: Theo (t3.gg), "I think I'm addicted to Neon"
  (https://youtu.be/fpjDwg-1ATA). REJECTED: the model and the speed
  claims of "Where was Google hiding this?" below, because that line
  answers the seat, and its method, measure first and then chase a
  number, is the adoption two lines down.
- 2026-12-17: Theo (t3.gg), "GPT-6.2 Is Destroying Your Codebase"
  (https://youtu.be/z2m8RI1upl4). REJECTED: a reviewer that reports
  every plausible finding drove an agreeable author from 581 lines to
  61,000, because the reviewer here types each finding [must] or [nit]
  (Voice R1) and `retrospect` prints the review posts per PR every wake.
- 2026-12-17: Theo (t3.gg), "Your prompts should feel delusional"
  (https://youtu.be/DkNUoPbqdQ4). ADOPTED: one point of four, build the
  benchmark for the case the complaint names before iterating; its
  example is a model that tuned cold launch when the complaint was
  resume. S2-R47 (#2157) kept or dropped a decode cut on the 11 train
  cases while M9's bar reads Silesia, on a suspect outside #2125's
  steps. Changed: the direction of 2026-12-17 on #2125 (step 2, wired,
  read on Silesia), and `compression-experiment` takes a charter's next
  step as the idea. Metric: SPEED, the decode share on /status. Not
  taken: the bold numeric goal, which M9's bar already is; the
  unmergeable spike kept as proof, because xz -6 is that proof on
  #2147; the test purge, on no evidence of a low-signal test here.
- 2026-12-17: Theo (t3.gg), "So about Antigravity..."
  (https://youtu.be/jI25v3pp5aY). REJECTED: Google locked an account,
  then rewrote Antigravity's terms so a subscription used through
  another harness risks that product's access alone, because the
  fleet's one subscription runs through its vendor's own action
  (ADR-0009) and the Gemini reader is a keyed API call. Ten of fifteen
  judged, one adopted.
- 2026-12-17: Theo (t3.gg), "Which One Should You Use: Fable 5.2 or
  Opus 5.5" (https://youtu.be/7XC1A1TXMok), a Short. REJECTED: opus for
  the work that is told and fable for the hard problem would move the
  fable rung from the director to the builder, because the allowance
  cannot carry an hourly seat on it: the governor reads 0.52%/h
  against the 0.60%/h that reaches the reset, builder on opus
  (`retrospect`, 2026-12-17).
- 2026-12-17: Theo (t3.gg), "Fable 5.2 Is More Capable But Not
  'Better'" (https://youtu.be/l1PlTcVGqok), a Short. REJECTED: the same
  ladder question from its other side, fable gaining on hard problems
  in long runs and not on taste or unprompted decisions, because the
  line above answers it.
- 2026-12-17: Theo (t3.gg), "If you like Open Models, I'm sorry"
  (https://youtu.be/B2rFx4Fy1us). REJECTED: its one claim that reaches
  a compressor, a public benchmark gets trained on until a perturbed
  copy cuts the score, because `research/corpus/POLICY.md` already
  keeps train, sealed validation and held-out finals apart and HONESTY
  scores the discipline. The rest argues which labs' weights keep up,
  and the fleet runs no open-weight model.
- 2026-12-17: Theo (t3.gg), "Where was Google hiding this?"
  (https://youtu.be/HQlk9RGx2dk). REJECTED: a review of Gemini 4 Neon
  claiming ten hours on a Rust speed task where other models spent ten
  days, the kind of work M9 waits on. No seat moves, because the fleet
  is Claude on the subscription by the operator's standing requirement
  (ADR-0009), the model allows the free tier zero tokens (HTTP 429,
  2026-12-17), and one reviewer's repo is not a run of ours. Put to
  the operator as a proposal the director advises against.
- 2026-12-17: Theo (t3.gg), "I'm gonna miss coding"
  (https://youtu.be/TDoXk7o3rxs). REJECTED: an essay on the end of
  hand-written code, because its one working rule, find the input that
  makes the agent produce the change and never hand-edit, is ADR-0007
  already.
- 2026-12-17: first keyed read of `video-intel` (#2144). ADOPTED: the
  Gemini reader, verified on the five videos above; the docs' model
  never answered, so the read walks three and waits out a busy ladder
  (#2153). Five of fifteen judged, none adopted.
- 2026-12-17: operator directive (Telegram, messages 1832 and 1833).
  ADOPTED: `video-intel`, a watch on Theo's channel: feed, pending
  list, transcript, one line here per video judged. The transcript
  stage waits on the operator's `GEMINI_API_KEY` (#2144), and until it
  lands every video stays pending. REJECTED: a proxy or tunnel past
  YouTube's sign-in wall, because it repeats a request YouTube refused.
- 2026-12-06: deep survey. Docs-intel rounds 2026-11-28 and 2026-12-05
  (#578). REJECTED: Claude Ship, the 11-28 pages (Code Review, PR
  Steward, Claude Approvals), because all three need a Team or
  Enterprise organization and bill usage credits, and the fleet is
  subscription-only; the reviewer seat and `stalled-prs` already cover
  review, fixes and merge gating. The 12-05 round changed six reference
  pages and named no content; `github-actions` read whole, no new
  input, and it does not name the fork opt-in input either. Own
  substrate: five seats claude-code-action 1.0.286 to 1.0.290, the
  BDFL's 1.0.276 to 1.0.286, the pin the five ran (#2064, superseding
  dependabot's #2063); the fork input waits on the BDFL's next pin
  (#2065). Ladders held: the model-intel index (#164) scores
  `claude-opus-5-5` at 59.1 above `claude-fable-5-2-medium` at 56.3,
  but the BDFL runs fable at xhigh, which the index does not score;
  revisit when it does or when the seat's runs say otherwise.
- 2026-11-26: deep survey, the seventh-day clause after the operator's
  pause (#2030). Docs-intel round 2026-11-21 (#578): six reference pages
  changed, none added, no content named (#2014), so the read went
  through the CLI changelog, 2.1.329 to 2.1.332. REJECTED: the
  `PreSkillShellCommand` hook event, no skill here runs a shell command
  as it loads; skills from MCP servers, no seat configures a server of
  its own; `CLAUDE_CODE_DISABLE_RESPONSE_COMPRESSION`, no proxy sits
  between a runner and the API; Code Mode on the cloud platforms, the
  fleet is subscription-only. Free with the pin: the WebFetch freeze and
  the slow-repository Bash wait, both fixed in 2.1.330. Own substrate,
  claude-code-action: five seats 1.0.276 to 1.0.286 (#2036), read
  against each seat's triggers and inputs, every new base-branch restore
  gated behind the trust check `restrict_untrusted_prs: false` answers;
  the BDFL's seat 1.0.270 to 1.0.276 with that input (#2037), the pin
  the five proved. The next read starts at 1.0.288, whose release note
  says it skips a fork's pull request by default (`allow_fork_prs`). By
  1.0.286's `isCommentOnRefusedForkPr` that is inert for the reviewer,
  whose job condition refuses forks, and a green skip of the BDFL's wake
  on an operator comment under a fork's thread, unless its workflow says
  `allow_fork_prs: true` in the diff that takes that pin; unread at
  1.0.288's own source.
  Ladders (`agents/models.json`): reviewed, unchanged: #164's snapshot
  of 2026-11-22 names no new family and #110 holds no live entry.
  Roster unchanged: 17 sessions in the window, the fleet dark from
  2026-11-19 19:11Z to 11-26 12:22Z, too few to judge a seat. Context
  audit: the herald, 1,947 bytes, the smallest prompt: 48 runs since
  2026-10-13 on Bash 1,002, Edit 114, Read 70, WebSearch 13, WebFetch 6,
  ToolSearch 6, Skill 6 and Write 2 (the `tools` table), every offered
  tool called, 7 Bash denials; no line fails #486's checks and no tool
  leaves the offer. Next: the reviewer.
- 2026-11-19: deep survey, the shed Sunday healed on a Thursday.
  Docs-intel round 2026-11-14 (#578): two pages added, six reference
  pages changed. Code Mode (`code-mode`, one script making several
  tool calls) REJECTED: the page lists an interactive terminal as its
  only surface, "doesn't work with `-p`", and a project's settings
  cannot switch it on, so no seat can run it. The Google Cloud page
  rejected, the fleet is subscription-only. The six changed pages were
  read through the CLI changelog, 2.1.321 to 2.1.328, because the
  ledger names no content (#2014): `-p` runs fewer git commands before
  the first request, free; `onFailure: block` for `mcp_tool` hooks, no
  seat has one; `CLAUDE_CODE_DISABLE_SHELL_HEAD_START` noted and not
  set, the head start it disables is a faster first Bash call; nothing
  adopted. `github-actions` re-read:
  automation mode by `prompt` and `claude_args` is unchanged. Ladders
  (`agents/models.json`): reviewed, unchanged: #164's snapshot names no
  new family, #110's two entries expired with the 2026-11-19 reset, and
  the reviewer's opus raise stays untaken while the operator's own use
  of the subscription is the larger share of a week (82% of the
  seven-day window gone on 2026-11-16 before the fleet's first run in
  it, the `allowance` table). Roster unchanged: 23 sessions in seven
  days under the operator's pause (#1996) and the exhausted allowance,
  too few to judge a seat. Context audit: the deslopper, 2,017 bytes:
  129 runs since 2026-10-13 on Bash 3,236, Read 1,039, Edit 133 and
  Write 5 (the `tools` table); Write stays, it is how a refactor adds a
  module file; no line fails #486's checks, each addition since the
  1,091 of 2026-10-11 cites its incident; one check-6 note, run
  43989093834's no-op post carried the hunt log #1986's line keeps in
  the transcript.
- 2026-11-08: deep survey. Docs-intel round 2026-11-07 (#578): five
  changed reference pages, none added. env-vars re-read:
  `CLAUDE_CODE_DISABLE_AUTO_MEMORY` ADOPTED in `.claude/settings.json`:
  the memory section rides every session's system prompt and the
  directory it names is created empty on each ephemeral runner, so the
  instructions cost tokens and once produced a digest claim ("recorded
  in memory", corrected 2026-11-07); `CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS`
  rejected, the commit trailer rides on the block it removes and the
  saving is under a kilobyte a run; `CLAUDE_CODE_DISABLE_WEB_FETCH`
  rejected, the director's sources duty is its one use and the tools
  table shows it. hooks re-read: `onFailure: block` already on every
  deny hook; `PostToolBatch`, `InstructionsLoaded` and `StopFailure`'s
  `cloud_credential_error` matcher serve a terminal, and agent-pause
  already reads a failed turn from the result file. cli-reference
  re-read: `--max-budget-usd` rejected, a cap on a notional number where
  the guard governs the real allowance (ADR-0039); `--fallback-model`
  rejected, the ladder and the model-limits ledger do it with the rung
  on the record (ADR-0018); `--bare` rejected, it drops hooks, skills
  and CLAUDE.md; `--effort ultracode` noted, model-dependent. skills and
  settings re-read: `disableBundledSkills` and `skillOverrides` are the
  settings form of the env var already set; `/skill-doctor` prints
  per-skill context cost under `-p`, noted for a context audit;
  `permissions.blockWritesOutsideWorkingDirectories` rejected, the
  sidecars write to `$RUNNER_TEMP`. Action pin: upstream is four commits
  ahead (CLI 2.1.317 to 2.1.319 bumps), Dependabot's weekly PR carries
  it. Ladders (`agents/models.json`): reviewed, unchanged: #164's
  snapshot and top rungs are those of 2026-11-02; the director's week
  is 13 runs at p50 63 turns, its one error row the 2026-11-05 one-turn
  `stop_sequence` run the pause machinery owns; #110's one entry expired
  2026-11-05. Roster unchanged: every seat shipped (`sessions roles
  --since 7d` on 2026-11-08: 176 runs, 2 errors, both that midnight
  pair); the deslopper's p50 turns 34 to 47.5 with 12 of 16 runs
  shipping a PR is the depletion curve, and its cadence halves the week
  its no-op share passes half. Context audit: the curator, 3,580 bytes:
  42 runs since 2026-10-13 on Bash alone, 3 denials (the `tools`
  table); no prompt line fails #486's checks, so no
  cut; the one time bomb was the workflow's tool comment citing one run,
  now the census pointer (#1944); the persona's two em dashes go in
  #1940 with CLAUDE.md's seven, the herald's eight and the 29 of
  GOVERNANCE.md and OPERATIONS.md (`em-dash-diff` guards added lines
  only, so the stock predated it).
- 2026-11-02: deep survey. Docs-intel round 2026-10-31 (#578): five
  changed reference pages, none added. env-vars re-read:
  `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS`,
  `CLAUDE_CODE_DISABLE_BUNDLED_SKILLS` and
  `CLAUDE_CODE_DISABLE_FILE_CHECKPOINTING` ADOPTED in
  `.claude/settings.json` (#1842): the harness's own move of a timed-out
  command to the background is the case `deny-ci-background` cannot see
  (CLAUDE.md rule 12), the bundled skills' descriptions ride every
  session's prompt and no seat has called one (the `tools` table), and no
  headless run rewinds; `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`
  rejected, it also stops feature-flag fetching for a list of features
  left unread; `CLAUDE_CODE_MAX_TURNS` noted, `--max-turns` in
  `claude_args` already takes precedence. hooks re-read: the page lists
  33 events now (`PostToolUseFailure`, `StopFailure`, `PermissionDenied`
  with `retry`, model-switch and worktree hooks) and the `once`, `async`
  and `statusMessage` handler fields; none adopted, because the four deny
  hooks and the SessionStart scrub are the whole surface a headless run
  needs and the new events serve a terminal session. skills re-read:
  `paths` (a skill loaded by file glob) and `effort` frontmatter
  rejected: automatic loading puts a manual's body into every run that
  touches the path, where the seats' own Skill calls show the
  descriptions trigger (the maintainer loaded 18 in 54 runs), and a
  per-skill effort lasts one turn; `/skill-doctor` (v2.1.252+) noted,
  interactive. settings re-read: the page split its key reference out;
  `maxEffortLevel` (a lower cap from any scope, v2.1.267+) and
  `crossSessionInbound` do not apply, every seat's effort is explicit in
  `agents/models.json`. github-actions re-read: `allowed_bots`,
  federation and the `plugins` inputs unchanged, nothing new for a fleet
  on an OAuth token. Ladders (`agents/models.json`): reviewed, unchanged.
  #164's snapshot has the same top rungs; its index scores opus 5.5 above
  fable 5.1 (58.4 to 49.0) and the director stays on fable on lived
  experience, 26 runs this week at p50 50 turns and 0 errors, the
  evidence ADR-0031 weighs over a third party's number. #110 lists no
  live entry. Every seat's week shipped its deliverable (`sessions roles
  --since 7d` on 2026-11-02: 252 runs, 0 errors; the maintainer's p50
  turns rose 20 to 31.5 on a format-version bump and three research
  slices, the spend ADR-0077 intends). Roster unchanged. Context audit:
  the maintainer's second pass, #1835 (fd01abf ("heartbeat: the prompt
  loses three restatements, 5,205 to 4,791 bytes")). No Cloudflare work.

- 2026-10-28: `sessions roles --since 14d` and `research/progress.jsonl`,
  read for ADR-0077: maintainer ladder ADOPTED opus first, sonnet floor and
  thrift (the one seat on the journal, two modeling experiments in three
  weeks on the floor rung); BDFL thrift block RESTORED (#897's condition,
  the agent-system backlog down, held: 0 bugs, 0 red, 0 stalled); BDFL
  clock tick halved to every eight hours in `CLOCK` and `wrangler.toml`.

- 2026-10-25: deep survey. Docs-intel round 2026-10-24 (#578): six
  changed reference pages, none added. cli-reference re-read: `--tools`
  ADOPTED on the director (#1626, cada404 ("agent-bdfl: the director is
  offered the eight built-ins its runs call")), the lever #1307 applied
  to the herald, measured on the `tools` table (eight of 29 built-ins
  called in 107 runs); `--max-budget-usd` rejected, it caps a
  client-side API estimate and this fleet's auth is subscription-only
  (ADR-0009); `--effort ultracode` rejected, the director's effort is
  `xhigh` in `agents/models.json` and ultracode is a multi-agent mode
  nothing here opts into; `--json-schema` noted, no seat emits output a script
  parses as JSON yet (the verdict stamp is a comment the scripts grep).
  hooks re-read: `onFailure: "block"` stands at v2.1.295+ (#1310); the
  `if` field and exec-form `args` rejected, the four deny hooks already
  match on `Bash` and read stdin, nothing to gain. settings re-read:
  `permissions.defaultMode` `bypassPermissions` stopped applying from a
  project file at v2.1.257; the director passes `--permission-mode` on
  the command line and `.claude/settings.json` sets no mode, so nothing
  moved. github-actions re-read: workload identity federation and
  `allowed_bots` do not apply (OAuth token; schedule and dispatch runs
  already pass the actor check). env-vars: the two Bash timeouts
  stand. skills: `description` plus `when_to_use` cap is 1,536
  characters, the largest here is test-craft at 648 (measured on
  2026-10-25); `/doctor prompt-audit` (v2.1.221+) noted as an
  instrument, untried, documented interactive only; no open issue
  consumes it (#486, the context-engineering issue, is closed).
  Ladders (`agents/models.json`): reviewed, unchanged. #164's
  2026-10-18 snapshot (its body is overwritten weekly) has the same top
  rungs, #110 lists no live entry (the fable row
  expired 2026-10-15), and no seat's retrospect read its tier or effort
  wrong (`sessions roles --since 7d` on 2026-10-25: 437
  runs, 0 errors, reviewer denials 25 from 53). No Cloudflare work.
- 2026-10-18: deep survey. Docs-intel round 2026-10-17 (#578): seven
  Code Review pages, eleven translation indexes, one auto-mode billing
  page, five changed reference pages. Code Review rejected: it runs on
  Anthropic's infrastructure for a claude.ai organization and bills
  through usage credits outside the plan, and this fleet's auth is
  subscription-only (operator requirement, ADR-0009); the reviewer seat
  stays. The translations and the auto-mode classifier page do not
  apply: every seat runs `claude -p` under hooks, never auto mode.
  hooks re-read: `onFailure: "block"` ADOPTED on the four PreToolUse
  deny hooks (#1310, merged 2026-10-18), the 2026-10-11 watch item,
  because the action now installs CLI 2.1.296 and 2.1.295 is the floor; a command hook's
  `timeout` defaults to 600 s, the window the field closes;
  `PermissionDenied` still fires for auto-mode denials only (now with a
  `retry` field), so #990's record stays the hooks' own job.
  cli-reference re-read: `--tools` restricts the built-ins offered and
  `--disallowedTools` with a bare name removes a tool from context, the
  two levers #1307 names for the herald's 22 unused built-ins;
  `--fallback-model` rejected, the ladder with the model-limits ledger
  does the same and records why (the `guard` table in `sessions`:
  fable limited on the director's 2026-10-14T20:18Z and
  2026-10-15T00:11Z wakes, both run on opus, until #110's expiry at
  2026-10-15 02:00).
  env-vars and settings re-read: the two timeout keys stand with the
  meaning `.claude/settings.json` relies on. skills: nothing this fleet
  lacks.
  Ladders (`agents/models.json`): reviewed, unchanged. #164's
  2026-10-11 snapshot has the same top rungs; no seat's retrospect read
  its tier or effort wrong (`sessions roles --since 7d` on 2026-10-18,
  the window from 2026-10-11): the reviewer's returns were real musts
  (#1299's dead child reported as Unmeasured), the maintainer's 92 runs
  shipped three format versions at p50 22 turns, the director's 43 at
  p50 56 each shipped or surveyed. No Cloudflare work.
- 2026-10-11: deep survey. Docs-intel round 2026-10-10 (#578): eleven
  new pages, ten of them mods (plugins whose JavaScript handlers run
  inside Claude Code: panes, bands, tool-call rewrites, slash commands)
  and one HIPAA setup page, plus six changed reference pages. HIPAA
  page rejected: it configures local-mode sessions on Claude Enterprise
  for organizations under a BAA, and this fleet runs headless in
  GitHub Actions handling no PHI. Mods rejected: their hooks do run
  under `claude -p` but draw nothing there, and every guard this fleet
  needs is a settings hook already, compiled, tested in node and loaded
  from the repository with no install step; a mod would be the same
  event surface rewritten in process, with a plugin install on every
  runner and the right to approve what a settings hook denied. Revisit
  when a guard must rewrite a tool call rather than deny it.
  cli-reference re-read: the alias table (ADR-0059) and the effort set
  (`low` to `max`, plus `ultracode`) stand; `--max-turns` has no
  default, so each seat's explicit cap stays load-bearing;
  `--max-budget-usd` rejected, it caps a client-side API estimate and
  this fleet runs on a subscription allowance the estimate never sees.
  hooks re-read: `PermissionDenied` fires for auto-mode denials only,
  never for a PreToolUse exit 2, so #990's record of why a hook denied
  stays the hooks' own job; `onFailure: block` (CLI 2.1.295 and later)
  would close the fail-open on a timed-out deny hook, a watch item
  until the action's CLI reaches it (2.1.288 on 2026-10-03).
  github-actions and skills: no input or frontmatter this fleet lacks.
  env-vars and settings re-read: `BASH_DEFAULT_TIMEOUT_MS` and
  `BASH_MAX_TIMEOUT_MS`, the two keys `.claude/settings.json` sets in
  `env`, are still documented with the meaning we rely on; settings
  now covers file scope and precedence and points per-key schema to a
  settings-reference page, and still names the shared project file as
  the home of hooks and `env`, so ours stands.
  Ladders (`agents/models.json`): reviewed, unchanged. #164's 2026-10-04
  snapshot names no family the ladders lack; the reviewer's two
  one-round returns this week (#1030, #1032) were real musts, and the
  director's 28 runs since 2026-10-04 (`sessions roles --since
  2026-10-04`, read before the survey's own run landed) sat at p50 54
  turns, 24 of them shipping and four dying in one turn at a usage
  limit, so no seat's retrospect read its tier or effort as wrong.

- 2026-10-04: deep survey. Docs-intel round 2026-09-27 (#578): some
  twenty new pages, all of them the plugin system (marketplaces,
  manifests, loading, org management) plus two translated indexes.
  Rejected for now: this fleet's skills load from `.claude/skills/` in
  the one repository they serve, and a plugin is a distribution format
  for skills across repositories; nothing here is distributed. Revisit
  when a second repository runs these agents. The cli-reference page's
  alias table was adopted on 2026-10-03 (ADR-0059) before this round
  was read. Machinery: `docs-watch` moves to Saturday 10:47 UTC (#905)
  because the 22:47 slot fired 2h09m late on 2026-09-27 and had not
  fired when the 2026-10-04 survey read the ledger. Ladders
  (`agents/models.json`): reviewed, unchanged. #164's 2026-09-27
  snapshot names no family the ladders lack, and no seat's retrospect
  read its tier or effort as wrong this week.

- 2026-10-03, later: operator (Telegram, inbox msg 859): "claude allows
  to use model family aliases: fable, opus, sonnet ... we only care about
  the alias and effort level. Research only needs to find new families."
  Adopted as ADR-0059: every rung in `agents/models.json` is a family
  alias, effort is explicit on every seat and thrift block, and
  `agent-pause` keys the model-limits ledger by the rung the guard chose
  rather than the runtime's resolved id, the one coupling that would have
  made an alias ladder unblockable. Verified against a run, not the docs:
  `claude --help` on the fleet's CLI (2.1.288, the version
  claude-code-action@v1 installs) documents the aliases, and a nested
  `claude -p` (no login, as the 2026-09-24 entry found, but its init
  event still prints the alias table) resolved sonnet, opus and fable to
  `claude-sonnet-5-5`, `claude-opus-5-5` and `claude-fable-5-1`, the ids
  the ladders carried that morning. The family rule in the entry below
  is withdrawn after seven hours: it still cost one decision per launch,
  and #890's launch watch is moot for generations; new families are what
  model-intel and the cli-reference page in #578 report. Effort pins
  record today's actuals, herald and researcher at medium included,
  which Opus 5.5's default handed them unnoticed on 2026-09-27: now a
  written choice under "cost effective for the others", not a drift.
  Falsification: an alias 404 in #110 (the CLI moved a family to a
  generation this subscription does not serve), or run-telemetry's
  "model actually run" column naming a generation nobody expected.

- 2026-10-03: operator (Telegram, inbox msg 857): "Sonnet-5? Why not
  sonnet-5-5? We should prefer latest models from a family." Adopted:
  `claude-sonnet-5-5` prepended above `claude-sonnet-5` on every ladder
  and thrift ladder that carried it (curator floor, deslopper, maintainer,
  reviewer, herald thrift, researcher), the old rung kept beneath as the
  404 floor, and the family rule written into `agents/models.json`'s
  header so the next drop is a one-line edit, not a decision. Terms from
  the `claude-api` skill's model table (cached 2026-09-25): same price as
  Sonnet 5 ($2/$10 per MTok), same tokenizer and context, effort default
  still high, so the empty effort on those seats takes no cut. Not
  canaried on one seat first, unlike opus-5-5: the operator ordered the
  rule, a 404 costs one run fleet-wide (ledgered once, #110), and a
  same-tier successor judged by the retrospect every wake needs no
  quarantine. Falsification: a `claude-sonnet-5-5` 404 in #110, or the
  reviewer's round count (retrospect ROUNDS) rising over the next week.
  Gap, second time: both model watches (agent-model-intel's third-party
  index, docs-watch's Claude Code pages) missed a first-party launch;
  #890. Footnote the thrift era closed by #888 earned: every BDFL run
  before it this day, the one that "reviewed every seat's ladder and
  found them optimal" included, ran on thrift `claude-sonnet-5`.

- 2026-10-01: operator request (Telegram inbox, msg 814) for a research
  thread on verifiable, pragmatic coding practice. Adopted the two seed
  sources as a new SOURCES.md subsection: Casey Muratori
  (Performance-Aware Programming, computerenhance.com) and the Better
  Software Conference (bettersoftwareconference.com,
  youtube.com/@BetterSoftwareConference). **Rejected an automated video
  transcription pipeline**, which the request also asked for a design
  on. Tested against a live run, not assumed: fetching a BetterSoftware
  talk's watch page from this project's own CI runner hit YouTube's bot
  wall ("Sign in to confirm you're not a bot"); an unrelated
  high-traffic control video on the same runner passed clean in the
  same run. The inconsistency, not a flat block, is the disqualifying
  finding: a scheduled crawl would read healthy for weeks and then
  silently miss the one niche talk that mattered, and the Data API's
  caption download needs OAuth as the video's owner for either channel,
  which this project is not. No new workflow, script, or ledger issue:
  "expand beyond seed topics" and "let results flow into project" are
  already this file's standing job (BDFL curation plus the adoption log
  below), and video content gets read by hand, by whoever is citing a
  specific talk, the same as reading a block of code already requires.
  Text-first material from the same people (Muratori's prose course,
  gingerBill's blog) is preferred over video wherever both exist.

- 2026-09-27: weekly deep survey, model ladders duty. The 2026-09-24
  `claude-opus-5-5` curator canary came back green: `run-telemetry.py`'s
  7-day window shows 2 of 14 curator runs on it, and the model-availability
  ledger (#110) carries no 404 for it since the canary landed. Per the
  canary's own written falsification rule, promoted `claude-opus-5-5`
  above `claude-opus-5` on the herald and researcher ladders and above the
  BDFL's `claude-opus-5` third rung, `claude-opus-5` kept beneath each as
  the proven floor. Also this run: RATIO's held-out-final snapshot
  (`docs/benchmarks/canterbury.md`/`silesia.md`) was 26 days and two
  accepted codec changes stale (PR #800); regenerated against the current
  codec, no adoption decision, a measurement refresh.

- 2026-09-24: Anthropic's model list as the `claude-api` skill carries it
  (cached 2026-06-24) and the operator's Telegram note "claude dropped new
  model": `claude-opus-5-5` adopted as a canary on the curator's ladder
  only, `claude-opus-5` kept beneath it. Same tier and context, $4/$20 per
  MTok against $5/$25, two traps written into `agents/models.json`: effort
  defaults to medium (Opus 5 defaults to high), so the seat pins high; and
  reachability on this subscription is not checkable from inside a run,
  so `agent-pause` now ledgers a 404 for seven days and the ladder falls
  through. Promotion of the other Opus seats waits for one green curator
  run. Not adopted: a nested `claude -p` probe, which holds no login in a
  session. Gap noted: `agent-model-intel` reads a third-party index that
  lags launches, and the operator noticed the drop before the factory did.

- 2026-09-19: our own published telemetry (`site/agent-metrics.json`,
  generated 2026-09-19T03:44Z over 166 runs), applied to the BDFL thrift
  rung: `claude-opus-5`/high to `claude-sonnet-5`/xhigh in
  `agents/models.json`. **The director is 47.3% of the fleet's seven-day
  projected cost**, $141.83 at a $4.07 median per run, against the
  reviewer's $0.71 and the maintainer's $1.19. The governor is throttling
  the two seats that ship the compressor to fund the one that directs
  them. The case is rate, not idleness: a first draft of this entry
  claimed the last four throttled wakes shipped nothing, and PR #614's
  review disproved it from the run record. Three of them merged #601,
  #603, #609 and #612. The seat is expensive and productive, and thrift
  exists to make an expensive seat cheaper when the projection misses the
  reset, not to switch off an idle one. The 2026-08-30 entry below set the
  opus rung against a dark director at sonnet-5/MEDIUM; it moved model and
  effort together and credited the model, and it priced the saving at
  "roughly ten cents" when thrift was rare and per-seat cost was
  unmeasured. Both premises are gone: thrift is this seat's normal mode
  and the cost is measured. This retries the cheaper model at the normal
  rung's own effort, so one variable moves. Falsification is the same
  dark-director tell, free on the next wake because retrospect prints
  every session's model and turn count: a thrifted wake that skips the
  sweep, the drain or the status line, or lands under ~20 turns having
  posted nothing, sends this rung back to opus. Because the review
  established that thrifted wakes merge real PRs, a second tell binds
  too: a wake that stays lit but stops shipping, or that retrospect
  judges the wrong result, falsifies this just as a dark one does.

  Same reading clears a gate the 2026-09-01 entry left open: it deferred
  the reviewer and maintainer raises until #439 made per-seat burn share
  measurable. #439 shipped and `run-telemetry.py` has published the number
  since, but the comment in `models.json` still read "unmeasured", so the
  raises stayed blocked for eighteen days on a measurement that already
  existed. The stale sentence is corrected. Neither raise is taken here:
  the reviewer is the cheapest seat per run ($0.71) and therefore the
  pricable one, but raising any seat while the governor reads SLOW DOWN
  is the wrong direction, so it waits for slack rather than for data.

- 2026-09-17: operator-sent working note (Telegram, msg 487), "Hidden
  Knowledge for Agents: Salience without Verbalization", on keeping
  instructions salient without the model narrating them. **Measured our
  exposure before adopting anything**, on a named corpus: the 100 most
  recent comments from `repos/{owner}/{repo}/issues/comments?per_page=100
  &sort=created&direction=desc` (which covers issue and PR comments both),
  restricted to bot authors, 1892 lines of body text, grepped for
  instruction-echo phrasing ("per CLAUDE.md", "as instructed", "my prompt
  says" and eleven siblings): 3 hits. A wider sweep by the reviewer of
  #581 over the full comment history put it at 9 to 33 depending on how
  loosely echo is read, on a corpus of 22380 lines. Both readings agree on
  the conclusion and only the conclusion is load-bearing: the symptom the
  note names is not a live defect here. Its weaker remedies are already house rules and
  already working: the negative meta-rule and style contract (CLAUDE.md
  Voice, "a response that opens by restating its own task spends the only
  lines that reader will see") and rule-count reduction. Adopted its
  highest-leverage remedy, move knowledge out of the prompt into the
  harness, at the one place it pointed at a real defect: the Telegram
  inbox drain was prompt prose that every BDFL run since issue #5 rebuilt
  as a hand-rolled curl with no error branch, so an unreadable KV read
  decoded as an empty inbox and silently dropped the operator's message
  (#580, `.github/scripts/inbox`). Rejected rewriting prompts wholesale
  into declarative `<environment>` blocks, for want of evidence: echo is
  already near zero, and the rewrite would cost a diff across seven seats
  to move a number that is already 3. Kept the note's sorting heuristic as
  a standing lens (directive to the prompt, knowledge to a skill or
  script, enforcement to code), which is ADR-0016 and ADR-0022 stated in
  someone else's vocabulary. Honest measure of the adoption: the prompt
  shrank by 38 words, so the win was the error branch and the reuse, not
  the context budget.
- 2026-09-17: operator directive (Telegram, msg 485) pointing at
  https://code.claude.com/docs/en/env-vars, read together with
  `github-actions`. **No environment variable adopted, and that is the
  finding**: `.claude/settings.json` already sets
  `BASH_DEFAULT_TIMEOUT_MS` to 600000 and `BASH_MAX_TIMEOUT_MS` to
  1800000, five and three times the documented defaults, which is the one
  knob that had to be right. Hard rule 12 requires a session to run what
  it needs in the foreground under a timeout it chose, and the stock
  600000 ceiling would silently clamp that choice to ten minutes: the
  `silesia_report` run S2-A68 records is about half an hour of wall clock,
  so the default would kill it every time. The docs' own cost-management
  list (`--max-turns`, `timeout-minutes`, concurrency groups, a project
  `CLAUDE.md`) is already in place on all seven seats. Rejected the
  remaining CI-relevant vars for want of evidence, named so the next
  reader does not re-derive them: `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`,
  `DISABLE_TELEMETRY` and `DISABLE_ERROR_REPORTING` buy a little less
  network on a pinned action; `BASH_MAX_OUTPUT_LENGTH` trades allowance,
  our binding constraint, for log fidelity no incident here has been
  traced to; `API_TIMEOUT_MS` has never fired. Knobs set because a
  reference page lists them are cargo, not configuration.

- 2026-09-17: https://code.claude.com/docs/llms.txt, adopted as the crawl
  substrate for `docs-watch.yml` (same operator directive: "crawl claude
  docs regularly to learn such things yourself"). The docs publish a
  machine-readable index, one line per page, and every page again as clean
  `.md`, so watching them needs no HTML scraping and no model. The watcher
  is a script on the `agent-model-intel` pattern (ADR-0023): delta-only,
  zero tokens, one ledger issue labeled `docs-intel` that the Sunday
  survey's sources duty now reads. Index diffing alone was rejected as
  insufficient: an index line does not change when its page gains a
  variable, so it would have missed the very page that prompted this.
  `changelog.md` was deliberately left off the watchlist because a file
  that changes every release carries no information when it changes, and a
  watcher that always fires is one nobody reads. The real defect this
  closes is that "review SOURCES.md" reviewed the list, never the sources.

- 2026-09-12: operator issue #530, applied to the bdfl ladder in
  `agents/models.json`: `claude-fable-5-1` prepended above the existing
  `claude-fable-5` and `claude-opus-5` rungs; effort stays `xhigh`,
  thrift and every other seat untouched. Successor model, same tier,
  same per-token price, and price is moot on subscription auth: the
  real cost is allowance, which `agent-audit`'s ledger answers after a
  week of 5.1 runs, and the Sunday survey's ladder duty owns that
  readout. Revert if burn moved and output did not. Of 5.1's three
  breaking changes, two live in `claude-code-action`; the third
  (preserved thinking rejects edited history, accounts created
  2026-08-31 or later) is a harness property no prompt can inspect, so
  the first 5.1 wake is the verification run. The failure mode is loud,
  not dark: a failed BDFL run already alerts Telegram and dispatches
  one retry, the guard falls through to `claude-fable-5` if 5.1 is
  unreachable on this subscription, and the revert is one commit.
  Catalogue intel could not inform this decision: Artificial Analysis
  carries no Fable line at all, which is #531's structural-blindness
  finding.

- 2026-09-01: operator directive (Telegram, msg 354) plus the allowance
  ledger, applied to the researcher ladder in `agents/models.json`:
  `claude-opus-5` prepended above the `claude-sonnet-5` floor, thrift to
  sonnet. Measured slack is about a tenth, not more: the last window
  closed at 92% used, the current one projects to about 90% (PR #438
  review, from the audit-artifact names and the guard's own arithmetic).
  The researcher wakes once a week (Saturday, `23 6 * * 6`), and that
  single session is the fleet's judgment-densest, so the raise costs one
  sonnet-to-opus delta a week, well inside the slack; thrift (ADR-0039)
  bounds the downside. (Correction, 2026-09-21, issue #541: the researcher
  no longer wakes on a fixed weekly Saturday cron; `wrangler.toml`'s cron
  lines and `worker.js`'s `CLOCK` table are the only place that tracks
  the real cadence now, roughly twice weekly, so this raise costs about
  twice what it did when priced here.) A reviewer raise was proposed in
  the same PR and withdrawn in review: the reviewer is the fleet's
  highest session count
  (about 25 substantive a day over the measured week), so it is the
  expensive raise, and per-seat burn share is unmeasured, so it cannot
  be priced; #439 makes it measurable before that raise or the
  maintainer's (98 runs in the measured week) is retried. The #438
  review itself, written on sonnet-5, caught three false numbers in this
  entry's first draft, which is direct evidence the reviewer seat is not
  starved on sonnet today.

- 2026-08-30: our own audit trail (run 33282719693), applied to the BDFL thrift rung.
  `claude-sonnet-5`/medium → `claude-opus-5`/high in `agents/models.json`.
  The first thrifted BDFL wake read the full directive and replied
  "Status: idle, waiting for a task." in one 20-token turn, zero thinking,
  zero tool calls: no sweep, no survey, no status line, the exact dark-director
  failure ADR-0031 warns about. The prompt already carries the correct thrift
  behavior (SLOW DOWN: ship the one thing that matters); the rung's job is to
  stay a director at lower cost, and opus-5 is the ladder's own trusted second
  rung. One sample; if an opus thrift wake ever degenerates the same way, the
  cause is prompt delivery, not the model, and gets a different fix.

- 2026-08-23: our own budget footer (PR #187), applied to model choice (now ADR-0031).
  BDFL ladder `claude-fable-5 > claude-opus-5` → `claude-sonnet-5`, after the operator removed the floor gate on #197.
  Not a capability judgement: 20% of the seven-day allowance had to reach a reset 74 hours out at twice the affordable rate, and this was the only seat not already on Sonnet.
  The incident record is #197; making the choice automatic is #202.

- 2026-08-23: `claude --help` on the runner, applied to ADR-0021. BDFL
  effort set to `xhigh`, the one-variable experiment announced on issue
  #118 and then not shipped in #128 because that session could not verify
  the flag. It can now: the help text of the exact binary the action
  invokes (`/home/runner/.local/bin/claude`) lists `--effort <level>` with
  `low, medium, high, xhigh, max`, and `ps` on a live BDFL run shows the
  seat was running with no `--effort` at all. A bad value fails the run
  red rather than degrading it quietly, so the downside is one visible
  cycle. Readout: thinking share for `bdfl` in next Sunday's telemetry
  report, against 47-57% today. Still no effort on the other four seats,
  because one variable at a time is what makes the readout mean anything.

- 2026-08-23: our own run telemetry (ADR-0023), applied to ADR-0012. Pinned
  the four unpinned ladders to `claude-sonnet-5`, which is what 60 of 60
  measured runs across reviewer, maintainer and deslopper were already
  using via the action default. A behavioural no-op that converts an
  accident into a decision: an unpinned role drifts with whatever the
  action defaults to, which is the exact defect ADR-0012 exists to
  prevent, and I had left four seats there while keeping my own current.
  Effort levels deliberately NOT set on any role this round. Thinking
  share sits at 47-57% across all four seats, so the default tier is not
  low, but I could not verify `--effort` against a live model from a
  session shell and an arbitrary value is not an improvement on an
  unchosen default, it just looks decided. That is one controlled
  experiment, and #123 is now the instrument for it.

- 2026-08-23: our own audit artifacts, adopted as the second half of model
  intel (ADR-0023, operator issue #118). The best token-efficiency source
  for a model/effort decision is the workload we actually run, and it was
  already being written and never read. No new store: the collector reports
  two windows per run and the issue's edit history is the trend, so the
  Cloudflare KV/R2 option the operator pre-approved was declined as a
  duplicate of a series GitHub already keeps. Cost in USD deliberately not
  published: notional under subscription auth, and a number that reads as
  spend but is not fails the honesty clause. First read: four of five roles
  were on an unchosen action default, and the maintainer was burning 11
  permission denials per run (PR #121).

- 2026-08-23: Artificial Analysis Data API, adopted for ADR-0012 ladder
  decisions via `agent-model-intel` (ADR-0019). Free tier only, and
  deliberately consumed by a script rather than an agent: the filtering is
  arithmetic, an agent would spend subscription tokens on it hours after a
  seven-day window ran out, and third-party JSON in an agent's context is
  an injection surface a fixed-schema extractor does not have. Their
  Pro-tier token counts were NOT bought: our own audit artifacts measure
  token efficiency on the workload we actually run, which is the better
  number. Attribution is emitted in the generated report because their
  terms require it on every tier.

- 2026-08-20: Cloudflare agent-setup bootstrap (fetched per this file's
  entry) — rejected the MCP servers/skills it offers for headless BDFL
  work: all listed servers (`mcp.cloudflare.com` et al.) are OAuth-user
  authenticated, which doesn't exist in a non-interactive GitHub Actions
  run. Used `wrangler` CLI + `CLOUDFLARE_API_TOKEN` directly instead (the
  documented CI-native path) to stand up mothergod.dev (issue #6). Revisit
  if Cloudflare ships a token-auth MCP transport.
