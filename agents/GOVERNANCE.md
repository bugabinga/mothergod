# Governance

mothergod is an experiment in agent-run open source: the day-to-day
development team is a set of Claude agents running in GitHub Actions. This
document says who decides what.

## Roles

**Operator (human): Oliver Jan Krylow (@bugabinga).**
Owns the repository, the Claude subscription that powers the agents, and all
secrets. Has absolute veto: may close any PR, revert any commit, pause the
system (open an issue labeled `agents-paused`), or change any process. Handles
everything agents cannot: repository settings, secrets, account-level actions,
publishing to crates.io, code-of-conduct enforcement, and security-report
triage. The operator is *not* required to review routine changes: the system
is fully autonomous by design (ADR-0003).

**Agents (Claude, via GitHub Actions).**
- *BDFL driver*: the project director
  (ADR-0005), cadence in its cron (ADR-0015). Fixes the `agent-system`
  realm itself, so the maintainer's queue carries only `product`.
  Unblocks stalled
  work, prunes, reprioritizes the roadmap, and evolves everything non-code,
  including the other agents' workflows and prompts, without approval
  ceremony, but always with a written record and a digest to the operator.
  Steers every non-code aspect of the project as an open-source product;
  since ADR-0040 the *making* of the human-facing surface (site, README
  reader experience, release-notes voice, positioning, blog) is the
  herald's, and the BDFL directs it through charter issues and
  retrospect judgment. Sole exception to "never merge
  your own PR" (non-code PRs, green CI only).
- *Herald*, twice daily: makes the human-facing surface (ADR-0040):
  mothergod.dev, README reader experience, release-notes voice,
  positioning, `marketing/JOURNAL.md` as its institutional memory.
  Weekly, as `herald-survey-due` realizes it, it measures USERS
  (read-only queries) and studies one OSS project's marketing, on the
  record. Publishes only on channels
  mothergod owns; external platforms (Hacker News, lobste.rs, socials)
  are queried read-only as success proxies, never posted to by the
  system, and that rule binds every seat. Never merges; the reviewer
  approves. Queue label: `marketing`.
- *Maintainer heartbeat*: fixes red PRs, picks the top roadmap item
  and ships one small PR. Its queue is the `product` realm;
  `agent-system` is the BDFL's (CLAUDE.md, realm labels). Cadence rides
  the worker clock (ADR-0035), like every
  seat's. On an empty product queue it works the journal's top standing
  lead, or a commissioned charter labeled `research`, through
  `compression-experiment`: the one seat on the journal since ADR-0062
  retired the researcher, so no slice is built twice.
- *Curator*, daily: stewards the issue tracker (ADR-0044). Triages
  every new issue to a realm and a fate, grooms open ones for
  staleness, duplicates, and scope, and critiques substance
  adversarially with every author, the BDFL and operator included.
  Judges and routes only: no `Edit`/`Write`, no PRs, never merges,
  never removes `blocked-on-human`. The label set and the ops-log
  issue are created state, not a standing duty: ADR-0044's bootstrap
  never found either missing and is retired (ADR-0051).
- *Reviewer*: adversarial review of every PR; verifies claims by running
  them; merges when CI is green and the review passes. Never reviews work it
  authored in the same run.
- *Deslopper*, off the clock until 0.1 ships (ADR-0086), dispatched by
  hand: removes slop from `src/` without changing
  observable behaviour, one scope per PR (ADR-0016). Never merges; the
  reviewer approves. Its operating manual is the `deslop` skill.
(No `@claude` mention agent, per ADR-0003's amendment: questions go in
issues, which the curator triages daily.)

Agent behavior is governed by `CLAUDE.md` (the contract) and the workflow
prompts in `.github/workflows/`: both are ordinary versioned files. The
BDFL evolves them directly; other agents propose changes by PR, which the
reviewer treats as high-risk (see below).

A roster change (a seat created, deleted or renamed) is one PR touching
the seat's workflow, its persona in `agents/personas/`, its ladder in
`agents/models.json` and this section together; an outward-facing
identity registers in `agents/IDENTITIES.md` in the same PR.

## Decision rules

The one-line rule (ADR-0011): is it `MISSION.md`? Operator. Anything else?
BDFL. The table below describes the default mechanisms, all of which the
BDFL may reshape on the record.

| Change class | Who decides |
|---|---|
| Code, tests, benchmarks | Reviewer agent merges on green CI + passing adversarial review |
| Bitstream format changes | Same, but requires an ADR + `FORMAT_VERSION` bump (CLAUDE.md rule 5) |
| Docs, roadmap, priorities, stale-work pruning | BDFL directly (ADR-0005); other agents via the reviewer |
| Process changes (workflows, prompts, CLAUDE.md, this file) | BDFL directly, with a written record (ADR-0005); from other agents: reviewer with high-risk review quoting the exact behavioral diff |
| Agent permission envelopes (workflow `permissions:`, tool allowlists, turn budgets) | BDFL, on the record (ADR-0008); the BDFL itself runs at maximum permissions and open network |
| Model and effort per agent role | BDFL, on the record (ADR-0031), by editing `agents/models.json`: ladders of family aliases per ADR-0018 and ADR-0059, effort levels per ADR-0021, explicit on every seat. Every rung including the BDFL's own is the BDFL's to set, against the standard "most capable this project can afford". The `model-limits` ledger issue is machine-written and never hand-edited |
| Repo settings, rulesets, GitHub features, repo secrets, project identities/accounts | BDFL via the operator-issued admin token, recorded in `agents/IDENTITIES.md` where identities are involved (ADR-0009) |
| `MISSION.md` | Operator only; BDFL proposes amendments via `blocked-on-human` (ADR-0011, location ADR-0048) |
| Subscription-only Claude auth + pause-on-limit behavior | Mission-tier standing operator requirements: preserved by every agent, changed only by the operator (ADR-0004/0009/0011) |
| Releases | Agent-prepared, operator-triggered until further notice |
| Security-report triage, CoC enforcement | Operator only; confirm, publish, CVE, and release stay operator-only even under ADR-0032, which lets a BDFL-directed agent privately draft a candidate advisory and, post-confirmation, prepare a fix |
| Secrets: consuming one that exists, including sending it somewhere new | BDFL, full governance (operator ruling, PR #101 review, 2026-08-23). The sole hard constraint is CLAUDE.md rule 10: a secret is never printed, logged, or leaked. The reviewer verifies handling and names the (secret, destination) pair, but the call is the BDFL's and carries no `blocked-on-human` label |
| Secrets: minting, rotating, or removing one | Operator only, by physical necessity: nobody else can write repository secrets. `blocked-on-human`, naming the secret |

### `blocked-on-human` is a latch, and removing it is the answer

The label means one thing: work is stopped until a human decides. Only
the BDFL and the operator remove it, and the removal records that the
decision happened; the removing agent writes the decision on the thread
in the same breath. No agent re-applies a label it did not apply, and no
agent re-raises a gate whose label was cleared above it. A gate that
re-fires after it is answered stops being a safeguard and becomes a
deadlock: PR #112 collected four changes-requested rounds re-asking
whether the operator had provisioned a secret they had already
provisioned.

## Merging

Squash is the only landing path for every PR, agent-authored or
human, including the BDFL's own: merge commits and rebase merges are
disabled at the repository level and `main` requires linear history
(ADR-0013). A self-merge reads the PR thread first: when reviewer and
author share a bot identity, the verdict arrives as a comment the
required checks never see, and a request-changes there blocks the
merge until addressed on the record (PR #99 landed 44 seconds after
an unread one). The squash commit's subject is the PR title and its
message is the PR body, so write every PR body as the commit message
the change deserves. Executing the merge is
`.github/scripts/merge-pr <pr>`, with `--sha` pinning the head your
verdict actually covered. The script carries the recipe this section
used to hand out: REST instead of the porcelain (PRs #25, #84), the
403 escalation to the admin PAT, taken only for a PR that actually
touches workflow files and only with the required gates proven green
first, and a distinct exit (2) for gates-unmet, on which it arms
GitHub's auto-merge itself, pinned to the reviewed head, and the caller
stops (#1026; the BDFL sweep rescues an armed merge that never fires).
`--wait` is the
foreground wait for a head whose verdict has not come yet: it blocks
until the `review` check run concludes on the pinned head and the
required gates are green, merges on an `agent-approved` whose label
event postdates that run (the sweep's own test, shared through
`verdict.py`), exits 3 on `changes-requested` and 4 when no verdict
can come, so no seat hand-rolls a poll (issue #842, three polls each
wrong its own way).
It decides nothing: verdicts, carve-outs, and discretion stay with
the caller.
An unsigned branch commit is never, by itself, a reason to stop or to
label `blocked-on-human`: GitHub creates and signs the squash commit
server-side (committer `GitHub <noreply@github.com>`), satisfying
`required_signatures` on `main` regardless of the branch's own
commits (issue #24, PR #22 postmortem).

**A PR touching `.github/workflows/**` is the BDFL's to merge, nobody
else's** (operator ruling, issue #136, 2026-08-23). Review still
happens and still matters: the reviewer reads the diff, posts its
verdict through `post-verdict` (the pair flips with the comment), says
the merge is the BDFL's, and stops. The BDFL lands it on its next sweep, at most one cadence away;
`merge-pr` performs the PAT escalation itself. The admin token is the
BDFL's alone (`OPERATIONS.md`, "Admin token & signing"), and
`merge-pr` refuses a workflow-touching PR from any seat but the BDFL's,
read from the `ROLE` every agent workflow exports, so no other seat
can do this even by mistake: on 2026-10-18 the reviewer seat landed
#1363 on the app token against its own verdict, when the rule held by
prompt discipline alone. Dependabot's weekly actions group is such a
PR: the reviewer skips dependabot by construction and the maintainer's
seat is refused, so `stalled-prs` reports it as `workflow-bump` and
the BDFL lands it on the sweep, release notes read on every bump (#1369):
claude-code-action 1.0.273 shipped seven breaking changes in a patch, two
of them silent here (#2024).

Two independent mechanisms sit under that one rule, and both survive if
either is fixed:

- The app token's merge of such a PR drew `403 refusing to allow a
  GitHub App to create or update workflow ... without workflows
  permission` from 12:15 UTC 2026-08-23 (issue #136, closed with the
  operator's ruling that the restriction is a control they want)
  until at latest 2026-08-28, when PRs #287 and #288, both
  workflow-touching, merged on the app token with no 403. The
  platform refusal is not currently a control; the rule above holds
  by `merge-pr`'s seat gate and by `GH_ADMIN_TOKEN` living only in the
  BDFL seat. `merge-pr` attempts before predicting, so neither state
  breaks it: if the 403 returns, it escalates; while the 403 stays
  gone, the escalation is idle. Distinct from app-token *pushes* to
  workflow files, which were refused independently (issue #24);
  `push-branch` derives the PAT for those paths, so that refusal's
  current state goes untested by design.
- A native `schedule:` trigger on a claude-code-action seat is not
  worth carrying at all: GitHub's schedule-run actor attribution is
  unreliable enough that re-attributing the cron line by hand (PR #30,
  and again 2026-08-23) did not hold, and the token exchange rejects a
  bot actor outright. No claude-code-action seat carries a `schedule:`
  trigger anymore (ADR-0035, issue #276; the last straggler,
  agent-research, fell with #413; script-only workflows keep native
  schedules because nothing in them exchanges a token on the actor):
  the Telegram worker's cron is the clock, its
  lines in infra/telegram-worker/wrangler.toml the cadence's source of
  truth, and it wakes each seat by workflow_dispatch on the operator
  PAT, which GitHub attributes to the PAT's owner regardless of file
  history. Detail in "Push identity" below.

### The reviewer skips any PR whose `agent-review.yml` differs from main

`claude-code-action` refuses to start when the branch's copy of the
running workflow file differs from `main`'s, its anti-tamper
validation. The refusal exits 0, so the job would go green having
reviewed nothing. Two ways in, both observed on 2026-08-22:

- The PR edits `agent-review.yml` itself (PR #69). No agent review is
  possible, now or on any future push, so `merge-pr --wait` alone exits
  4 there; the PR lands by BDFL discretion once the required quality
  gates are green: `merge-pr <pr> --wait --gates-only --sha <head>` is
  that wait and that merge in one command, and it refuses the flag on a
  PR whose file list lacks the file (#975; before it, 25 landings typed
  `gh pr checks --watch` by hand), the envelope authority
  (ADR-0008) acting as reviewer of last resort for its own machinery.
  That discretion reads the PR's file list and names it in the merge:
  #114 carried a second workflow and an ADR onto main unreviewed under
  a one-workflow subject.
- The PR branched before a reviewer-workflow change merged, so its
  copy went stale (PR #68's re-review, 32-second run). Every open PR
  is unreviewable from the moment such a change lands until its
  branch merges `main` back in. The rescue is mechanical: merge
  `main` into the branch, commit, push it with
  `.github/scripts/push-branch <pr> --merge <merged-sha>`, and the
  synchronize event re-triggers review.

This section used to claim the second case could only stall, never
produce an unreviewed merge, "because only the reviewer merges."
**That was false, and PR #111 is the counterexample:** it edited
`agent-review.yml`, the reviewer skipped, the check went green in 26
seconds, and the BDFL merged it four minutes later under the same
carve-out the first bullet grants. Both cases reach an unreviewed
merge; the two bullets differ only in whether a rescue exists.

So the skip is now loud instead of green. The reviewer job fails when
the action produced no execution file, and posts which case it is and
what to do next. A vacuous pass is unreachable: green `review` is
evidence of review again. `review` is not a required check, so the red
blocks nothing, which is the point. It removes a false signal rather
than adding a gate.

### Stalled auto-merge

Armed auto-merge waits forever and nobody is told. So does a reviewer
that dies before it renders a verdict. Detection is machinery, not
recall: `.github/scripts/stalled-prs` reads every open PR each BDFL
run and prints the stalled ones with the rescue named. Its docstring
is the list of signatures it matches and the ones it deliberately
skips. With `--rescue`, the BDFL's standing invocation, it also applies
the rescues that are one command (issue #566: a dead review was
refired by hand twice in three days, by a wake reading the report and
typing what it named) and prints what it held and why. The rescues
that are more than a command stay here, because a procedure kept in
two places drifts in one of them.

The first two signatures are found on open `agent-approved` PRs:

- Mergeable state `dirty`: `main` moved and conflicted the branch
  (first hit PR #34, a CHANGELOG append collision). Rescue: merge
  `main` into the branch, resolve without judgment calls (append
  conflicts keep both sides), commit, push the merge with
  `.github/scripts/push-branch <pr> --merge <merged-sha>` (it builds
  the two-parent commit that clears CONFLICTING and derives the push
  identity; issue #338), settle it with
  `.github/scripts/settle-push <pr>`, then land it with
  `.github/scripts/merge-pr <pr>` once the required gates are green.
- Mergeable state clean, required gates green, auto-merge armed, PR
  still open: the branch tip is unsigned, so GitHub's own evaluation
  sits at `blocked` while the REST squash merge succeeds immediately
  (first hit PR #84; PR #571 sat so for 2h38m; same porcelain/API
  asymmetry as PR #25). The same state with nothing armed is a review
  run cancelled by the PR's next event between its verdict and its
  merge-pr (PR #1871: edited eight seconds after `opened`, cancelled
  seven seconds after its PASS, six hours approved and green);
  agent-review.yml's landing step executes a standing PASS on that
  next event, and this sweep is the fallback. `stalled-prs --rescue` runs
  `merge-pr <pr> --sha <head>` itself, after two checks it holds on:
  the PR touches no file under `.github/workflows/` (those are the
  BDFL's, "Merging" below), and the `agent-approved` label postdates
  the head's review round, which is "the verdict covers that exact
  head" in a form a script can read. A held PR is reported with the
  reason and the command, for the BDFL's own eyes.

If a held run still blocks after re-attribution, comment on the PR
naming it, label `blocked-on-human`, move on.

A PR that conflicts with `main` at the moment it is opened is a third
signature, and a sharper one: GitHub never builds a merge ref for it,
so `ci` and `agent-review` do not run: not fail, not skip, never
fire (first hit PR #196, issue #200). It cannot carry
`agent-approved`, since no reviewer ever touched it, so scanning by
that label misses it entirely; `gh run list --branch <branch>` comes
back empty, indistinguishable from a branch nobody pushed to. Sweep
ALL open PRs, not just labeled ones, for zero check runs on the head
SHA older than a few minutes; that is the tell. `settle-push` on such
a PR names the class and prints this rescue instead of reporting
missing runs (issue #338). Rescue is the same mechanical merge as the
`dirty` case above, just reached by a different detection path, after
one look the `dirty` case does not need: a head whose change `main`
already carries is not a stall but a duplicate, two sessions having
built one slice (PR #592, issue #594), and it closes as raced with its
branch preserved. Resolving that conflict by hand would settle a codec
design inside a merge commit.

A fourth signature is the reviewer's own death. The `review` check
ends failure, cancelled, or timed out, usually leaving no verdict
label for the two label-keyed signatures above to see while the gates
sit green (first hit PR #377: exit 143, a runner shutdown mid-review,
run 33307410525). Usually, not always: a dying session can apply its
verdict label yet post no items (PR #516, a mid-run 401), so a dead
review counts as this signature whatever the labels say, and the
label it left is cleaned up by the fresh round it triggers. Nothing
retries it on its own, because
`agent-review.yml` triggers on pushes, open/reopen and title/body edits only.
`stalled-prs --rescue` closes and reopens it, which fires `reopened`
and starts a fresh review of the same head; it holds for the grace
after the death, so a review that died into an outage is not refired
into the same wall by a wake minutes later. A `review` check that
SUCCEEDED and left no verdict label is the same stall reached
differently (PR #561: a reviewer guard-skipped by a pause) and gets
the same refire. The reviewer may have decided and failed only to
label, and one duplicate review then costs minutes, where the read
that would save it costs a BDFL wake. A `changes-requested` label
does not clear it either when it is an earlier round's: the fix
pushed into a pause got two green review runs and no session, and
the label kept PR #2110 its author's for seven days (#2118). The
sweep asks `verdict-stands` whether the verdict's stamp covers the
head, the question the review run itself asks before it starts, and
refires only when it does not.

A fifth signature is machine-owned and needs no sweep: an
`agent-review.yml` change landing on main leaves every open PR with a
stale copy that claude-code-action refuses to run (issue #132).
`propagate-review.yml` merges the change into each stale branch the
moment it lands; only its conflicts reach an agent, as a red
propagate-review run that agent-alarm dispatches on, and the rescue
for those is the same mechanical merge as the `dirty` case, resolved
by hand.

A sixth signature has no PR at all. A session that ends between its
push and `gh-pr` leaves a branch and nothing else (issue #489; run
33677765718 spent two hours measuring Miri, then could not open PR
#488 on a token an hour dead, a wall the sidecar has since removed,
"Token lifetime" below). The work is finished, pushed, and invisible:
no PR, no checks, nothing for the
five signatures above to match, and the only reason the next session
found it was a prose handoff the dead one had thought to write.
`stalled-prs` reports it as `branch-orphaned`. Rescue: confirm no
session is still running (`gh run list --status in_progress`), then
`.github/scripts/gh-pr <branch> "<title>"` with the body taken from
the branch's commit message, which is where a session that expects to
die should have put its rationale. The same row also catches a branch
parked on purpose: a session that ran out of wake with the work
unfinished pushes it, says so in the commit message, and notes it on
the issue (#1322's `claude/encode-parallel-blocks`, over the memory
bound until #1382). That branch is the heartbeat's handoff, not a PR
to open: the heartbeat's claim check resumes from it, and the row
stands every wake until its PR exists. A third parked branch makes
the case for a commit trailer `stalled-prs` reads instead of a human.
A handoff whose work another PR already landed is neither: delete it,
`gh api -X DELETE repos/<owner>/<repo>/git/refs/heads/<branch>` on the
token "Token lifetime" names for a `gh` typed by hand.
Three maintainer sessions called `claude/bcj-try-decode-mutants`
superseded by #1849 and left it standing, one on an expired token, one
believing the seat could not delete a branch; it can.

This one cannot be fixed the way the comment half was. Issue creation
moved to the workflow token and stopped expiring; PR creation cannot
follow, because GitHub raises no workflow run from an event its own
`GITHUB_TOKEN` caused, and `ci` and `agent-review` trigger on
`pull_request` alone. A PR opened on that identity would be born into
the first signature above, permanently. Detection is the answer, not
delegation.

A seventh signature is main moving under a finished head. A required
gate goes red on the PR for a reason the PR does not contain: a
toolchain bump stabilizes a lint, main fixes it, and the PR's head, a
commit behind that fix, stays red forever, because GitHub reruns
nothing on its own and the author was a single-shot session (first hit
PR #843: approved at 12:59Z with auto-merge armed on a `clippy` that
Rust 1.99 had reddened, main green again at 15:36Z, still waiting at
16:12Z; dependabot's #844 beside it, which the heartbeat merges only
green and nobody refreshes). The script's docstring until then said a
red gate is the author's next move, which is true of an author that
still exists. Rescue, one command: `gh pr update-branch <pr>` on the
session token, main merged onto the branch, which is a new head, so
`ci` and `agent-review` fire on it and the reviewer lands or returns
it. `stalled-prs --rescue` runs it itself when the head is behind
main's newest green push run, the PR carries no `changes-requested`,
no review is mid-flight, and the gate has been red for over an hour:
inside the hour the author's own session may still be alive, and a
merge commit pushed under it turns its next `push-branch`
non-fast-forward. The refresh is bounded by construction: the
refreshed head is no longer behind main, so a PR whose red is its own
costs one extra `ci` run per green main advance, never a cycle.

## Push identity

Three credentials can push, and the pusher decides whether the pipeline
keeps moving (issue #57).

**Pushing files to a branch is `.github/scripts/push-branch
<branch|pr-number> <path>...`, commit message on stdin.** It derives the
credential from the paths, goes through the git data API so no ambient
credential can win the push silently, keeps the executable bit, reads
the ref back, refuses a push that would revert the base, and refuses one
CI's `fmt` job would turn red, with x's fix line (issue #938). A number
resolves to that PR's head ref, so a session pushing to a PR it did not
open never names the branch. `--merge <sha>` pushes the merge commit at
local HEAD as a two-parent commit, the rescue a CONFLICTING PR needs
(issue #338). Nothing below is yours to apply by hand;
it is why the script exists and what it protects.

- `github.token` (actor `github-actions[bot]`): pull_request runs it
  triggers hold at GitHub's approval gate, and the review action refuses
  the actor even after an operator approves the run. Never push to a PR
  branch with it.
- The claude app (actor `claude[bot]`): the default session token, and
  what `push-branch` uses for every path outside `.github/workflows/`.
  Triggered runs start unheld and the reviewer accepts the actor
  (`allowed_bots`). The action's own `mcp__github_file_ops__commit_files`
  is no longer offered (`use_commit_signing` off since 2026-10-28): it
  reached only the branch its run started on, which on review- and
  comment-triggered runs is the PR's merge ref, where it created a
  literal `<n>/merge` branch off main and missed the PR branch entirely
  (observed on #78), and the only calls a seat ever made on it were the
  deslopper's two, both denied (#1742).
- The admin PAT (actor `bugabinga`): operator-attributed, and
  operator-attributed events wake the BDFL (issue #50). Reserved for
  what the app cannot do: workflow-file pushes (issue #24) and
  cron-line changes. `push-branch` selects it from the paths, and from
  nothing else: no answer the app token draws moves a push onto the
  PAT (#1694). Never push these
  with git: the runner injects its own credential as a multi-valued
  `http.extraheader`, it wins, and the recipe this file carried for
  clearing it appended an empty header instead of replacing the real
  one, so it never worked (issue #151).
  **The PAT pushes; it never opens the PR.** `.github/scripts/gh-pr`
  opens every PR on the app token, whatever credential the commits
  needed, and refuses the other two (issue #590): the PAT, because an
  operator-attributed PR wakes a full BDFL run on its own PR, which
  five BDFL PRs did in 85 minutes on 2026-08-23 (#111, #112, #113,
  #114, #122), burning 22 runner-minutes and the lane (issue #141);
  the workflow token, because its PR is born with no checks (issue
  #489, above). PR #127 opened as `claude[bot]` while touching
  `agent-heartbeat.yml`, so the split costs nothing. Issues are
  stricter still: `gh-comment --new` is the only path, on the
  workflow token, per "Token lifetime" below.

Token lifetime: no session plans around the hour. The app token a
session starts with expires an hour later (issue #81), and every model
seat but the reviewer runs `token-sidecar.py`, which re-mints it every
45 minutes into the file `GH_TOKEN_FILE` names (#1687). `gh-pr`,
`push-branch`, `merge-pr` and `settle-push` read that file at each
call and `gh-comment` rides the job-scoped workflow token, so a push,
a PR, a merge and a comment each land at any minute of a run. The file
is absent until the first mint at minute 45, by design: until then the
session's own token is as fresh, and an absent file is not an absent
sidecar. A `gh` typed by hand rides the token the session started
with and answers 401 past the hour; a call no script owns is typed as
`GH_TOKEN=$(cat "$GH_TOKEN_FILE" 2>/dev/null || echo "$GH_TOKEN") gh ...`,
the newest token at any minute.
`.github/scripts/deny-unpushed-work` still asks for one early push,
because a session can end at any minute and takes unpushed edits with
it. The workflow token's identity is `github-actions[bot]`, blessed
for issue comments, issue creation and PR comments, never for pushes
(first bullet above) and never for merges. The reviewer runs no
sidecar. Its `gh-comment` rides `github.token`, which lasts the job,
so the verdict comment lands at any minute. Every other `gh` in its
Claude step, `post-verdict`'s labels and `merge-pr`'s squash included,
rides the app token the action mints, which expires an hour in. The
job's `timeout-minutes` allows longer, so it does not keep a run
inside that hour; the runs' own length does (`gh run list --workflow
agent-review.yml` measures it), and a run past the hour posts its
verdict with no label and no merge.

Issue creation is `.github/scripts/gh-comment --new`, the only path
(issue #489). That identity must never open a pull request, and the
reason is in "Stalled auto-merge", sixth signature.

A held `action_required` run is never cleared, only outrun: no agent
token approves one (PR #43), so the correction is a fresh event
carrying an accepted actor. `.github/scripts/settle-push <pr>` owns
that correction and owns deciding whether it was needed, by reading
the runs at the pushed SHA. Push, then settle. Do not predict, because
prediction is the part that kept being wrong: on PR #59 two pushes
seconds apart coalesced into one synchronize event attributed to the
first pusher, which no rule written here had anticipated. The script
compiles against run status, a documented API field, so it survives
GitHub moving the attribution rules underneath it (issue #124).

Scheduled workflows carried a landmine: GitHub attributes a schedule
run to some account it associates with the workflow file's recent
history, and the claude-code-action token exchange rejects a bot actor
on schedule events ("User does not have write access", first hit
2026-08-22 after PR #30 was app-merged, recurred 2026-08-23 for four
hours across both agent-bdfl.yml and agent-heartbeat.yml despite an
admin-PAT commit re-attributing the cron line in between). Re-attributing
the cron line does not reliably fix this, so no workflow carries a
native `schedule:` trigger anymore. The clock is the Telegram worker's
cron (ADR-0035); its lines in infra/telegram-worker/wrangler.toml are
the cadence's source of truth, and it wakes each seat with
workflow_dispatch on the operator PAT, which GitHub attributes to the
PAT's owner independent of file history. GitHub's scheduler is out of
the system entirely (issue #276); the interim proxy that carried the
schedule between the incident and the worker clock, agent-clock.yml,
is preserved in git history with the full incident in its header.

## Tool envelopes

The BDFL sets every agent's `--tools` and `--allowedTools` (ADR-0008). One
rule, learned twice from telemetry:

**A Bash allowlist of binary names is not the security boundary.** The real
boundary is the trigger surface, and it does not move: these jobs run only
on `schedule`, `workflow_dispatch`, or same-repo branches, so every author
is our own machinery or the operator. No external content reaches them.

Be exact about what the allowlists did buy, because the first two drafts of
this section were not (reviewer, PR #121 and PR #125). None of them stopped
exfiltration: `git push <arbitrary-remote>` was reachable from
`Bash(git:*)`, which every one of them carried, and every agent on them
also holds `Edit`/`Write`, so it could already author arbitrary file
content. For the maintainer and the deslopper, whose list was
`cargo/rustup/git/gh/rustc`, the list did raise the cost of the easy
version by withholding the single-command primitives (`curl`, `env`, `nc`)
that make a prompt-injection exfil one step rather than several. The
researcher never had even that: its list already carried `Bash(curl:*)`
and `Bash(python3:*)`. So the residual was real for two seats, absent for
the third, and traded knowingly for 11 turns a run. Re-adding the lists
does not recover it: any list that lets these agents do their job contains
`git`.

The cost is measured, not argued. The reviewer burned 11-13 denials per run
detouring around missing file tools (runs 32615950907..32628126725) and 12
median after that fix, until Bash was granted unrestricted. The maintainer
still sat at 11 median denials per run, on Bash, in 6 of its 6 most recent
runs, when the first cross-role telemetry read was taken (2026-08-23, 129
audit artifacts). A denial is a wasted turn plus a re-plan around a wall the
agent cannot see the shape of. From 2026-10-09 the measurement is the `tools`
table (`infra/sessions/schema.sql`): `sessions sql` over it, joined to
`sessions` for the seat, answers uses and denials by tool for any window,
the query the deep survey's context audit opens with.

So: grant Bash unrestricted to any agent that already holds `Edit`/`Write`.
Withhold a tool only where withholding states a real role boundary: the
reviewer and the curator get no `Edit`/`Write` because they judge and do
not modify, and that denial is the design working.

`--tools` is the other half, and it hides where `--allowedTools` only
pre-approves (#725): a built-in the seat never calls is schema on every
turn, and the agent, cron, monitor and workflow tools are traps besides,
because hard rule 12 makes every one of them unwaitable in a headless run.
So each seat's `--tools` is the set its sessions call, measured, never
guessed: the `tools` table grouped by tool for the seat is the census, and
the retrospect's "offered N" per session is the liveness. A seat offered
the harness's whole set shows it there, which is how the herald was found
(#1307) and, on 2026-10-25, the deslopper and the maintainer at 29. The
comment beside the flag names the window the set was measured over; this
re-measures it for a seat:

```
sessions sql "select t.tool, count(distinct s.run_id) runs, sum(t.uses) uses
  from tools t join sessions s on s.run_id = t.run_id and s.attempt = t.attempt
  where s.role = '<seat>' group by 1 order by 2 desc"
```

The permission mode and the action's pull-request trust check are envelope
too, and each is written in the seat's workflow, never inherited from
claude-code-action's default, because the default moves under a patch
version. 1.0.273 started sessions in auto mode, where a classifier decides
every call no narrow allow rule covers and a blanket `Bash` rule is
dropped: unrestricted Bash becomes one review per command, and the wall
in the next paragraph becomes a verdict. Every
restricted seat says `--permission-mode default`; the BDFL's says
`bypassPermissions` (ADR-0033). The same release denies `cargo`, `node`,
`python3` and the shells on a pull request whose author lacks write
access, and counts every `[bot]` author as lacking it, `allowed_bots`
notwithstanding. Nearly every PR here is `claude[bot]`'s, so that default
leaves a reviewer that reads diffs it can no longer run, on a green job
with one warning in its log. A seat that pull request events reach says
`restrict_untrusted_prs: false`: the reviewer and the BDFL. That loosens
nothing: the boundary is the trigger surface above. The reviewer's job
condition refuses forks. The BDFL's admits the operator's events alone,
and one on a fork's thread brings no fork code to its secrets: GitHub
passes a fork's pull request and review events none, and a comment event
checks out main. For the same reason the BDFL's says `allow_fork_prs:
true`: from 1.0.288 the default skips every event on a fork's pull
request, green, and the operator's comment on a contributor's thread
would wake a run that holds no session. An action bump is read against
these three before it merges, and the BDFL's own workflow takes a new
pin last, after the other seats ran on it, because that seat is the one
that repairs the rest.

One wall no allowlist opens: the harness denies every write under its
protected paths (`.git`, `.cargo`, `.claude`, `.vscode` and the rest of the
list in Claude Code's permission-modes reference) in every restricted seat,
before it reads `--allowedTools`; only the BDFL's bypassPermissions clears
it (ADR-0033). So a file a restricted seat must edit never lives under one.
The mutants exclusion list moved from `.cargo/` to `tests/mutants.toml` the
day the maintainer's run 35842553330 was denied the write it was sent to
make and ended asking permission of nobody (#695).

## Humans other than the operator

Human contributions are welcome and go through the same pipeline: file issues,
open PRs; the curator triages questions daily. The reviewer agent reviews human
PRs with the same rules (and extra courtesy, see CONTRIBUTING.md). Appeals
against any agent decision: open an issue and tag @bugabinga; the operator's
call is final.

## The prime directive for agents

When in doubt between shipping something clever and keeping the system
trustworthy: trustworthy wins. Label it `blocked-on-human`, write down what
you were scared of, and move to the next task.
