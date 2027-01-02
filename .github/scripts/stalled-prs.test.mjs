// Fixtures for stalled-prs, the detector that replaced three prose signatures
// in the BDFL prompt. The first fixture is PR #377's real rollup shape at
// 2026-08-30T12:11Z: every required gate green, the `review` check CANCELLED
// by a runner shutdown, no verdict label. That state was invisible to all
// three remembered signatures, and it is the reason this script exists, so it
// is the first thing the suite asserts.
//
// classify() is pure by construction (no network, no clock) precisely so these
// can exist. A detector nobody can make fire is decoration.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { test } from "node:test";

const scriptsDir = new URL(".", import.meta.url).pathname;

const driver = `
import importlib.machinery, importlib.util, json, sys
from datetime import datetime
sys.path.insert(0, sys.argv[1])
loader = importlib.machinery.SourceFileLoader("stalled_prs", sys.argv[1] + "/stalled-prs")
spec = importlib.util.spec_from_loader("stalled_prs", loader)
mod = importlib.util.module_from_spec(spec)
loader.exec_module(mod)
now = datetime.fromisoformat(sys.argv[2].replace("Z", "+00:00"))
extra = json.loads(sys.argv[5]) if len(sys.argv) > 5 else {}
print(json.dumps(getattr(mod, sys.argv[4])(json.loads(sys.argv[3]), now, **extra)))
`;

const NOW = "2026-08-30T12:11:00Z";

function call(fn, subject, now, extra = {}) {
  const run = spawnSync(
    "python3",
    ["-c", driver, scriptsDir, now, JSON.stringify(subject), fn, JSON.stringify(extra)],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout);
}

function classify(pr, now = NOW, extra = {}) {
  return call("classify", pr, now, { required: GATE_NAMES, ...extra });
}

function classifyBranch(branch, now = NOW) {
  return call("classify_branch", branch, now);
}

function check(name, conclusion, extra = {}) {
  return {
    __typename: "CheckRun",
    name,
    workflowName: "ci",
    status: "COMPLETED",
    conclusion,
    startedAt: "2026-08-30T10:50:00Z",
    completedAt: "2026-08-30T10:53:00Z",
    ...extra,
  };
}

// main's rules as `gh api repos/{owner}/{repo}/rules/branches/main` returned
// them on 2026-11-28, trimmed to one rule of each shape; the script reads the
// live one per sweep, and the classify tests take their gate list from here.
const RULESET = [
  { type: "non_fast_forward", ruleset_id: 21106663 },
  {
    type: "required_status_checks",
    ruleset_id: 21106663,
    parameters: {
      do_not_enforce_on_create: true,
      required_status_checks: ["test", "doc", "clippy", "fmt", "ratio", "worker", "em-dash", "package"].map(
        (context) => ({ context }),
      ),
      strict_required_status_checks_policy: false,
    },
  },
];
const GATE_NAMES = RULESET[1].parameters.required_status_checks.map((c) => c.context);
const GREEN_GATES = GATE_NAMES.map((n) => check(n, "SUCCESS"));

function review(conclusion, extra = {}) {
  return check("review", conclusion, {
    workflowName: "agent-review",
    completedAt: "2026-08-30T10:54:26Z",
    ...extra,
  });
}

function pr(overrides = {}) {
  return {
    number: 377,
    title: "codec: add decompress_bounded",
    labels: [],
    mergeStateStatus: "UNSTABLE",
    headRefName: "claude/decompress-bounded-decode",
    createdAt: "2026-08-30T10:49:32Z",
    isDraft: false,
    isCrossRepository: false,
    author: { is_bot: true, login: "app/claude" },
    statusCheckRollup: [...GREEN_GATES],
    ...overrides,
  };
}

test("PR #377: gates green, review cancelled by a runner shutdown, no verdict", () => {
  const found = classify(
    pr({ statusCheckRollup: [...GREEN_GATES, review("CANCELLED")] }),
  );
  assert.equal(found.kind, "reviewer-died");
  assert.match(found.detail, /CANCELLED at 2026-08-30T10:54:26Z/);
  assert.match(found.rescue, /gh pr reopen 377/);
});

test("a replacement review already in flight supersedes the dead one", () => {
  // The rollup keeps both entries after a rescue. Reading the first match
  // would report a stall that is actively being fixed.
  const found = classify(
    pr({
      statusCheckRollup: [
        ...GREEN_GATES,
        review("CANCELLED"),
        review(null, {
          status: "IN_PROGRESS",
          startedAt: "2026-08-30T12:14:50Z",
          completedAt: null,
        }),
      ],
    }),
  );
  assert.equal(found, null);
});

test("a review that succeeded and applied no verdict label is a stall too", () => {
  const found = classify(
    pr({ statusCheckRollup: [...GREEN_GATES, review("SUCCESS")] }),
  );
  assert.equal(found.kind, "verdict-missing");
});

test("approved with green gates and still open is the unsigned-tip stall", () => {
  const found = classify(
    pr({
      labels: [{ name: "agent-approved" }],
      statusCheckRollup: [...GREEN_GATES, review("SUCCESS")],
    }),
  );
  assert.equal(found.kind, "approved-not-landing");
  assert.match(found.rescue, /merge-pr 377/);
});

test("changes-requested is a verdict, not a stall: the author owns the move", () => {
  const found = classify(
    pr({
      labels: [{ name: "changes-requested" }],
      statusCheckRollup: [...GREEN_GATES, review("SUCCESS")],
    }),
  );
  assert.equal(found, null);
});

test("PR #516: a dying review's half-applied label does not mask its death", () => {
  // The 401ing review session applied changes-requested five seconds before
  // its run failed, posting no items. A label from a dead round vouches for
  // nothing; the stall must still report.
  const found = classify(
    pr({
      labels: [{ name: "changes-requested" }],
      statusCheckRollup: [...GREEN_GATES, review("FAILURE")],
    }),
  );
  assert.equal(found.kind, "reviewer-died");
});

test("a stale approval does not authorize a head whose review died", () => {
  // agent-approved from an earlier round plus a dead re-review means the
  // current head is unreviewed; the rescue is a fresh review, not a merge.
  const found = classify(
    pr({
      labels: [{ name: "agent-approved" }],
      statusCheckRollup: [...GREEN_GATES, review("CANCELLED")],
    }),
  );
  assert.equal(found.kind, "reviewer-died");
});

test("a dirty merge state outranks whatever the reviewer did", () => {
  const found = classify(
    pr({
      mergeStateStatus: "DIRTY",
      statusCheckRollup: [...GREEN_GATES, review("CANCELLED")],
    }),
  );
  assert.equal(found.kind, "dirty");
});

test("no checks at all, past the grace, is conflicted at birth", () => {
  const found = classify(pr({ statusCheckRollup: [] }));
  assert.equal(found.kind, "never-fired");
  assert.match(found.detail, /no merge ref/);
  // #594: the same signature covers a duplicate, whose rescue is not a merge.
  assert.match(found.rescue, /read the conflict first/);
  assert.match(found.rescue, /raced/);
});

test("no checks yet, inside the grace, is a PR that was just opened", () => {
  const found = classify(pr({ statusCheckRollup: [] }), "2026-08-30T10:55:00Z");
  assert.equal(found, null);
});

test("a required gate missing by name names it, and doubts itself first", () => {
  const found = classify(
    pr({ statusCheckRollup: GREEN_GATES.filter((c) => c.name !== "ratio") }),
  );
  assert.equal(found.kind, "never-fired");
  assert.match(found.detail, /ratio/);
  assert.match(found.rescue, /renamed away from its ruleset context/);
});

test("a red gate is not a stall: its author owns the next move", () => {
  const found = classify(
    pr({
      statusCheckRollup: [
        ...GREEN_GATES.filter((c) => c.name !== "test"),
        check("test", "FAILURE"),
        review("CANCELLED"),
      ],
    }),
  );
  assert.equal(found, null);
});

test("a gate still running is not a stall", () => {
  const found = classify(
    pr({
      statusCheckRollup: [
        ...GREEN_GATES.filter((c) => c.name !== "test"),
        check("test", null, { status: "IN_PROGRESS", completedAt: null }),
      ],
    }),
  );
  assert.equal(found, null);
});

// red-from-drift (PR #843, 2026-10-01): approved at 12:59Z with auto-merge
// armed and `clippy` red from a lint Rust 1.99 had just stabilized. Main fixed
// it at 15:36Z (32db2e0); the PR's head, one commit behind that fix, stayed
// red at 16:12Z because nothing reruns a finished head. Dependabot's #844 sat
// beside it, unreviewed by design and merged by the heartbeat only when green.
const DRIFT = { sha: "32db2e060c0c4b939ad8a68681ccb020f83d0e9a", behind_by: 1 };
const redClippy = (verdict) => [
  ...GREEN_GATES.filter((c) => c.name !== "clippy"),
  check("clippy", "FAILURE"),
  review(verdict),
];
const driftRed = (overrides = {}) =>
  pr({
    number: 843,
    labels: [{ name: "agent-approved" }],
    statusCheckRollup: redClippy("SUCCESS"),
    ...overrides,
  });

test("PR #843: approved, clippy red, head behind a green main: red-from-drift", () => {
  const found = classify(driftRed(), NOW, { drift: DRIFT });
  assert.equal(found.kind, "red-from-drift");
  assert.match(found.detail, /clippy red on a head 1 commit\(s\) behind main's green 32db2e0/);
  assert.match(found.rescue, /gh pr update-branch 843/);
  assert.equal(found.ended, "2026-08-30T10:53:00Z");
});

test("PR #844: the reviewer skips dependabot, so no verdict label; still drift", () => {
  const found = classify(
    driftRed({ number: 844, labels: [], statusCheckRollup: redClippy("SKIPPED") }),
    NOW,
    { drift: DRIFT },
  );
  assert.equal(found.kind, "red-from-drift");
});

test("the same red on a head that carries main is the PR's own, not a stall", () => {
  assert.equal(classify(driftRed(), NOW, { drift: { ...DRIFT, behind_by: 0 } }), null);
});

test("changes-requested on a red head is the author's, behind main or not", () => {
  const returned = driftRed({ labels: [{ name: "changes-requested" }] });
  assert.equal(classify(returned, NOW, { drift: DRIFT }), null);
});

test("an unread main leaves the drift signature inert, never wrong", () => {
  assert.equal(classify(driftRed(), NOW, { drift: null }), null);
  assert.equal(classify(driftRed()), null);
});

test("a review mid-flight on the red head waits: a new head would throw it away", () => {
  const inFlight = driftRed({
    statusCheckRollup: [
      ...GREEN_GATES.filter((c) => c.name !== "clippy"),
      check("clippy", "FAILURE"),
      review(null, { status: "IN_PROGRESS", startedAt: "2026-08-30T12:09:00Z", completedAt: null }),
    ],
  });
  assert.equal(classify(inFlight, NOW, { drift: DRIFT }), null);
});

// workflow-bump (#1369): dependabot's weekly actions group edits
// .github/workflows/. The reviewer skips dependabot by construction, and since
// #1368 merge-pr refuses the maintainer's seat on a workflow file, so a green
// bump matched no signature and sat while every heartbeat was refused on it.
// PR #1208 (2026-10-15) is the shape: ten workflow files, review SKIPPED.
const BUMP_HEAD = "c0ffee5545ed62ea7278b844801ba351fe4015a1";
const bump = (overrides = {}) =>
  pr({
    number: 1208,
    title: "Bump the actions group across 1 directory with 3 updates",
    headRefName: "dependabot/github_actions/actions-0a1b2c3d4e",
    headRefOid: BUMP_HEAD,
    author: { is_bot: true, login: "app/dependabot" },
    statusCheckRollup: [...GREEN_GATES, review("SKIPPED")],
    ...overrides,
  });

test("PR #1208: a green dependabot bump of a workflow file is the BDFL's to land", () => {
  const found = classify(bump(), NOW, {
    files: [".github/workflows/agent-bdfl.yml", ".github/workflows/ci.yml", ".github/actions/agent-audit/action.yml"],
  });
  assert.equal(found.kind, "workflow-bump");
  assert.match(found.detail, /2 file\(s\) under \.github\/workflows\//);
  assert.match(found.rescue, new RegExp(`merge-pr 1208 --sha ${BUMP_HEAD}`));
});

test("a green dependabot bump touching no workflow file is the heartbeat's, not a stall", () => {
  const found = classify(bump(), NOW, { files: ["Cargo.lock", ".github/actions/agent-audit/action.yml"] });
  assert.equal(found, null);
});

test("a dependabot bump whose file list did not read stays inert, never wrong", () => {
  assert.equal(classify(bump()), null);
});

test("a red dependabot bump is its author's, not a workflow-bump", () => {
  const found = classify(bump({ statusCheckRollup: redClippy("SKIPPED") }), NOW, {
    files: [".github/workflows/ci.yml"],
  });
  assert.equal(found, null);
});

test("a workflow-bump has no mechanical rescue: the read is judgement", () => {
  const { found, plan } = planFor(bump(), { files: [".github/workflows/ci.yml"] });
  assert.equal(found.kind, "workflow-bump");
  assert.equal(plan, null);
});

// needs-bdfl: a PR whose files include .claude/ and whose next move is its
// author's, a red required gate or a changes-requested verdict. The
// maintainer wakes on the verdict to fix a returned PR (#998), but only
// agent-bdfl.yml runs bypassPermissions (ADR-0033), the grant that clears the
// harness's own guard on .claude/, so the maintainer is refused the write:
// four denied runs on #1777 on 2026-10-29, each reporting the blocker by hand,
// while this script said nothing and the BDFL's prompt waited on it.
const returned = (overrides = {}) =>
  pr({
    number: 1777,
    title: "skill: compression-experiment names each driver once, by candidate class",
    headRefName: "claude/bdfl-skill-drivers",
    headRefOid: "367e62ca38488c85dd0d2b3ed1164c4fbc6964f5",
    labels: [{ name: "changes-requested" }],
    statusCheckRollup: [...GREEN_GATES, review("SUCCESS")],
    ...overrides,
  });

const CLAUDE_FILES = { files: [".claude/skills/compression-experiment/SKILL.md"] };

test("PR #1777: a returned PR under .claude/ is the BDFL's, and this names it", () => {
  const found = classify(returned(), NOW, CLAUDE_FILES);
  assert.equal(found.kind, "needs-bdfl");
  assert.match(found.detail, /changes-requested on 1 file\(s\) under \.claude\//);
  assert.match(found.rescue, /push-branch 1777 <paths> and settle-push 1777/);
});

test("a returned .claude/ PR whose gate is also red is still the BDFL's", () => {
  // The red branch of classify() returns before the verdict branch; without
  // this the heartbeat's skip would strand exactly this PR (review on #1785).
  const found = classify(returned({ statusCheckRollup: redClippy("SUCCESS") }), NOW, CLAUDE_FILES);
  assert.equal(found.kind, "needs-bdfl");
  assert.match(found.detail, /clippy red on 1 file\(s\) under \.claude\//);
});

test("a red .claude/ PR with no verdict label needs the BDFL too: nobody else can push it", () => {
  const found = classify(returned({ labels: [], statusCheckRollup: redClippy("SUCCESS") }), NOW, CLAUDE_FILES);
  assert.equal(found.kind, "needs-bdfl");
});

test("a red .claude/ PR behind a green main is red-from-drift first: the refresh may clear it", () => {
  const found = classify(returned({ labels: [], statusCheckRollup: redClippy("SUCCESS") }), NOW, {
    ...CLAUDE_FILES,
    drift: DRIFT,
  });
  assert.equal(found.kind, "red-from-drift");
});

test("a red PR outside .claude/ is its author's, not a stall", () => {
  const found = classify(returned({ labels: [], statusCheckRollup: redClippy("SUCCESS") }), NOW, {
    files: ["agents/GOVERNANCE.md"],
  });
  assert.equal(found, null);
});

test("a returned PR outside .claude/ is the maintainer's, not a stall", () => {
  const found = classify(returned(), NOW, { files: ["agents/GOVERNANCE.md", ".github/scripts/stalled-prs"] });
  assert.equal(found, null);
});

test("a returned PR whose file list did not read stays inert, never wrong", () => {
  assert.equal(classify(returned()), null);
});

test("a returned PR under .claude/ with its review still running is nobody's yet", () => {
  const found = classify(
    returned({
      statusCheckRollup: [...GREEN_GATES, review(null, { status: "IN_PROGRESS", completedAt: null })],
    }),
    NOW,
    CLAUDE_FILES,
  );
  assert.equal(found, null);
});

test("needs-bdfl has no mechanical rescue: the fix is judgement", () => {
  const { found, plan } = planFor(returned(), CLAUDE_FILES);
  assert.equal(found.kind, "needs-bdfl");
  assert.equal(plan, null);
});

// #2118: changes-requested from an earlier round says nothing about a head
// pushed since. PR #2110's fix was pushed five minutes into pause #2111, both
// review runs on it ended green at the guard with no session, and the label
// kept the PR its author's for seven days. `covered` is verdict_covers(), the
// stamp's answer; its own tests are below, against the real verdict-stands.
test("PR #2110: a green review under a verdict that covers an earlier diff is refired", () => {
  const { found, plan } = planFor(returned(), { covered: false });
  assert.equal(found.kind, "verdict-missing");
  assert.match(found.detail, /changes-requested verdict covers an earlier diff/);
  assert.deepEqual(plan.argv, [["gh", "pr", "close", "1777"], ["gh", "pr", "reopen", "1777"]]);
});

test("an uncovered head under .claude/ is the reviewer's move first, not the BDFL's", () => {
  assert.equal(classify(returned(), NOW, { ...CLAUDE_FILES, covered: false }).kind, "verdict-missing");
});

test("a returned PR whose verdict covers its head is still its author's", () => {
  assert.equal(classify(returned(), NOW, { covered: true }), null);
  assert.equal(classify(returned(), NOW, { ...CLAUDE_FILES, covered: true }).kind, "needs-bdfl");
});

test("a returned PR whose stamp did not read stays its author's: no refire on a guess", () => {
  assert.equal(classify(returned(), NOW, { covered: null }), null);
});

test("an uncovered head whose review job was skipped is not refired: reopen would skip it again", () => {
  const skipped = returned({ statusCheckRollup: [...GREEN_GATES, review("SKIPPED")] });
  assert.equal(classify(skipped, NOW, { covered: false }), null);
});

for (
  const [why, overrides] of [
    ["blocked-on-human is parked on purpose", { labels: [{ name: "blocked-on-human" }] }],
    ["a draft is a human's work-in-progress signal", { isDraft: true }],
    ["a fork PR belongs to the heartbeat", { isCrossRepository: true }],
  ]
) {
  test(`suppressed: ${why}`, () => {
    const found = classify(
      pr({ statusCheckRollup: [...GREEN_GATES, review("CANCELLED")], ...overrides }),
    );
    assert.equal(found, null);
  });
}

// branch-orphaned: the signature with no PR to hang on (issue #489). Run
// 33677765718 pushed `claude/bdfl-miri-lane` at 22:20:48Z after two hours of
// Miri measurement, then died on `gh pr create` with an expired app token.
// Nothing on GitHub said so; the next session found it only because the dead
// one had written a prose handoff.
test("a branch pushed and never PR'd, past grace, is stalled work", () => {
  const found = classifyBranch(
    { name: "claude/bdfl-miri-lane", pushed: "2026-09-02T22:20:48Z" },
    "2026-09-02T23:30:00Z",
  );
  assert.equal(found.kind, "branch-orphaned");
  assert.match(found.detail, /2026-09-02T22:20:48Z/);
  assert.match(found.rescue, /gh-pr claude\/bdfl-miri-lane/);
  // The third outcome, a handoff another PR already landed, is deleted on
  // the newest token at any minute: the sidecar's file once it exists,
  // because the session's own has died by the time a long run meets the
  // branch (#1860's review), and the session's own before minute 45, when
  // the file does not exist yet (#1694).
  assert.ok(
    found.rescue.includes(
      "GH_TOKEN=$(cat \"$GH_TOKEN_FILE\" 2>/dev/null || echo \"$GH_TOKEN\") gh api -X DELETE repos/$GITHUB_REPOSITORY/git/refs/heads/claude/bdfl-miri-lane",
    ),
    found.rescue,
  );
});

test("a branch pushed minutes ago is a live session, not a stall", () => {
  // push-branch and `gh-pr` are seconds apart, but the session between
  // them can be doing anything. Reporting that is a false line every wake.
  assert.equal(
    classifyBranch(
      { name: "claude/bdfl-miri-lane", pushed: "2026-09-02T22:20:48Z" },
      "2026-09-02T22:35:00Z",
    ),
    null,
  );
});

test("a branch older than the activity window reports rather than hides", () => {
  // Absent from the feed can only mean older than it, and a detector that
  // stays quiet on missing data is the failure this whole script exists for.
  const found = classifyBranch({ name: "claude/ancient", pushed: null });
  assert.equal(found.kind, "branch-orphaned");
  assert.match(found.detail, /before the activity window/);
});

// orphans() is the one part with network in it, and the reviewer of PR #490
// found it crashing on the second page: `gh api --paginate --jq` prints one
// document per page, so json.loads raises "Extra data" the day this repo
// passes 30 branches. Dormant then, not dormant later, and it would have taken
// all six signatures down with it. The stub returns the shape
// `--paginate --slurp` actually returns: a list of pages.
const orphansDriver = `
import importlib.machinery, importlib.util, json, sys
from datetime import datetime
sys.path.insert(0, sys.argv[1])
loader = importlib.machinery.SourceFileLoader("stalled_prs", sys.argv[1] + "/stalled-prs")
spec = importlib.util.spec_from_loader("stalled_prs", loader)
mod = importlib.util.module_from_spec(spec)
loader.exec_module(mod)

def fake_gh(*args):
    if args[0] == "api" and "branches" in args[1]:
        return json.dumps([[{"name": "main"}, {"name": "claude/orphan"}], [{"name": "claude/had-a-pr"}]])
    if args[0] == "api":
        return json.dumps([{"ref": "refs/heads/claude/orphan", "timestamp": "2026-09-02T22:20:48Z"}])
    if args[0] == "pr":
        return json.dumps([{"number": 7}] if "claude/had-a-pr" in args else [])
    raise AssertionError(args)

mod.gh = fake_gh
rows, branches = mod.orphans(set(), datetime.fromisoformat(sys.argv[2].replace("Z", "+00:00")))
print(json.dumps({"branches": branches, "found": [[b["name"], f["kind"]] for b, f in rows]}))
`;

test("orphans reads every page, and skips the branch that had its PR", () => {
  const run = spawnSync(
    "python3",
    ["-c", orphansDriver, scriptsDir, "2026-09-02T23:30:00Z"],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const out = JSON.parse(run.stdout);
  assert.equal(out.branches, 3);
  assert.deepEqual(out.found, [["claude/orphan", "branch-orphaned"]]);
});

// --rescue (issue #566): the three single-command rescues stop being commands
// a BDFL wake types after reading this report. plan() is pure so the holds can
// be asserted without a PR to break; apply() is the one line of subprocess.
const planDriver = `
import importlib.machinery, importlib.util, json, sys
from datetime import datetime
sys.path.insert(0, sys.argv[1])
loader = importlib.machinery.SourceFileLoader("stalled_prs", sys.argv[1] + "/stalled-prs")
spec = importlib.util.spec_from_loader("stalled_prs", loader)
mod = importlib.util.module_from_spec(spec)
loader.exec_module(mod)
now = datetime.fromisoformat(sys.argv[2].replace("Z", "+00:00"))
case = json.loads(sys.argv[3])
found = mod.classify(case["pr"], now, case["required"], case.get("drift"), case.get("files"), case.get("covered"))
print(json.dumps({"found": found, "plan": mod.plan(case["pr"], found, now, case.get("files"), case.get("approved_at"))}))
`;

function planFor(pr, extra = {}, now = NOW) {
  const run = spawnSync(
    "python3",
    ["-c", planDriver, scriptsDir, now, JSON.stringify({ pr, required: GATE_NAMES, ...extra })],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout);
}

const HEAD = "811b32a5545ed62ea7278b844801ba351fe4015a";
const approved = (extra = {}) =>
  pr({
    headRefOid: HEAD,
    labels: [{ name: "agent-approved" }],
    statusCheckRollup: [...GREEN_GATES, review("SUCCESS", { startedAt: "2026-08-30T10:53:30Z" })],
    ...extra,
  });

test("a dead review past the grace is refired: close, then reopen", () => {
  const { found, plan } = planFor(
    pr({ statusCheckRollup: [...GREEN_GATES, review("CANCELLED")] }),
  );
  assert.equal(found.review.completedAt, "2026-08-30T10:54:26Z");
  assert.deepEqual(plan, {
    argv: [["gh", "pr", "close", "377"], ["gh", "pr", "reopen", "377"]],
  });
});

test("a review that died minutes ago is held: it chases the wall it died against", () => {
  const { plan } = planFor(
    pr({ statusCheckRollup: [...GREEN_GATES, review("CANCELLED")] }),
    {},
    "2026-08-30T11:02:00Z",
  );
  assert.match(plan.hold, /7m ago, inside the 15m grace/);
});

test("a verdict-less review gets the same refire", () => {
  const { found, plan } = planFor(
    pr({ statusCheckRollup: [...GREEN_GATES, review("SUCCESS")] }),
  );
  assert.equal(found.kind, "verdict-missing");
  assert.deepEqual(plan.argv, [["gh", "pr", "close", "377"], ["gh", "pr", "reopen", "377"]]);
});

test("PR #571: approved after the head's review round, no workflow file, lands on that head", () => {
  const { found, plan } = planFor(approved(), {
    files: ["src/column.rs"],
    approved_at: "2026-08-30T10:56:50Z",
  });
  assert.equal(found.kind, "approved-not-landing");
  assert.equal(plan.argv.length, 1);
  assert.match(plan.argv[0][0], /merge-pr$/);
  assert.deepEqual(plan.argv[0].slice(1), ["377", "--sha", HEAD]);
});

test("a workflow file makes the merge the BDFL's, so it is held", () => {
  const { plan } = planFor(approved(), {
    files: ["src/column.rs", ".github/workflows/agent-review.yml"],
    approved_at: "2026-08-30T10:56:50Z",
  });
  assert.match(plan.hold, /BDFL's to land/);
});

test("an approval older than the head's review round is held, not trusted", () => {
  // The label survived a push. It vouches for a head that no longer exists.
  const { plan } = planFor(approved(), {
    files: ["src/column.rs"],
    approved_at: "2026-08-30T10:40:00Z",
  });
  assert.match(plan.hold, /predates the review round/);
  assert.match(plan.hold, new RegExp(`merge-pr 377 --sha ${HEAD}`));
});

test("PR #1243: a second review run on the head after the PASS is the same round, so it lands", () => {
  // Round 1 posted its PASS and the label event followed; an `edited` event
  // raised a second run on the same head that skipped the model (#1246) and
  // concluded success after the label. The round began at its first run and
  // ended at its newest; the newest start alone held this head (#1301).
  const { found, plan } = planFor(
    approved({
      statusCheckRollup: [
        ...GREEN_GATES,
        review("SUCCESS", { startedAt: "2026-08-30T10:53:30Z" }),
        review("SUCCESS", { startedAt: "2026-08-30T10:58:00Z", completedAt: "2026-08-30T10:58:20Z" }),
      ],
    }),
    { files: ["src/column.rs"], approved_at: "2026-08-30T10:56:50Z" },
  );
  assert.equal(found.review.startedAt, "2026-08-30T10:53:30Z");
  assert.equal(found.review.completedAt, "2026-08-30T10:58:20Z");
  assert.deepEqual(plan.argv[0].slice(1), ["377", "--sha", HEAD]);
});

test("a file list that did not read holds the merge; a vacuous read is not proof", () => {
  const { plan } = planFor(approved(), { approved_at: "2026-08-30T10:56:50Z" });
  assert.match(plan.hold, /did not read/);
});

test("a dirty PR has no mechanical rescue", () => {
  const { found, plan } = planFor(
    pr({ mergeStateStatus: "DIRTY", statusCheckRollup: [...GREEN_GATES, review("CANCELLED")] }),
  );
  assert.equal(found.kind, "dirty");
  assert.equal(plan, null);
});

test("red-from-drift past the hour refreshes the branch, one command", () => {
  const { found, plan } = planFor(driftRed(), { drift: DRIFT });
  assert.equal(found.kind, "red-from-drift");
  assert.deepEqual(plan, { argv: [["gh", "pr", "update-branch", "843"]] });
});

test("a gate that went red minutes ago is held: the author's session may be alive", () => {
  const { plan } = planFor(driftRed(), { drift: DRIFT }, "2026-08-30T11:20:00Z");
  assert.match(plan.hold, /27m ago, inside the 60m drift grace/);
  assert.match(plan.hold, /non-fast-forward/);
});

const applyDriver = `
import importlib.machinery, importlib.util, json, sys
sys.path.insert(0, sys.argv[1])
loader = importlib.machinery.SourceFileLoader("stalled_prs", sys.argv[1] + "/stalled-prs")
spec = importlib.util.spec_from_loader("stalled_prs", loader)
mod = importlib.util.module_from_spec(spec)
loader.exec_module(mod)
print(json.dumps(mod.apply(json.loads(sys.argv[2]))))
`;

function applySteps(steps) {
  const run = spawnSync("python3", ["-c", applyDriver, scriptsDir, JSON.stringify(steps)], {
    encoding: "utf8",
  });
  assert.equal(run.status, 0, run.stderr);
  const lines = run.stdout.trimEnd().split("\n");
  return { ok: JSON.parse(lines.pop()), printed: lines };
}

test("apply prints each command with the tool's last line, and stops at the first failure", () => {
  const clean = applySteps([["sh", "-c", "echo merge-pr: merged 377"]]);
  assert.equal(clean.ok, true);
  assert.deepEqual(clean.printed, ["        applied: sh -c echo merge-pr: merged 377 -> merge-pr: merged 377"]);

  const broken = applySteps([["sh", "-c", "echo nope >&2; exit 3"], ["sh", "-c", "echo never"]]);
  assert.equal(broken.ok, false);
  assert.deepEqual(broken.printed, ["        applied: sh -c echo nope >&2; exit 3 -> FAILED exit 3 -> nope"]);
});

// The two reads the merge arm depends on, and rescue() around them, against a
// stubbed `gh` on PATH. The reviewer of PR #572 found approved_at() dying the
// whole sweep on one failed timeline read while the docstring promised the
// sweep goes on; these pin the soft failure and the hold it becomes.
import { chmodSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const readsDriver = `
import importlib.machinery, importlib.util, json, sys
from datetime import datetime
sys.path.insert(0, sys.argv[1])
loader = importlib.machinery.SourceFileLoader("stalled_prs", sys.argv[1] + "/stalled-prs")
spec = importlib.util.spec_from_loader("stalled_prs", loader)
mod = importlib.util.module_from_spec(spec)
loader.exec_module(mod)
now = datetime.fromisoformat(sys.argv[2].replace("Z", "+00:00"))
case = json.loads(sys.argv[3])
out = {"approved_at": mod.approved_at(571, "{owner}/{repo}"), "changed_files": mod.changed_files(571)}
if "pr" in case:
    found = mod.classify(case["pr"], now, case["required"])
    out["rescue"] = mod.rescue(case["pr"], found, now)
print(json.dumps(out))
`;

// A gh that answers `pr view` and `api` from the script given, and fails
// everything else loudly; the stub's exit code is the failure under test.
function withGh(script, extra = {}, now = NOW) {
  const dir = mkdtempSync(join(tmpdir(), "stalled-prs-gh-"));
  writeFileSync(join(dir, "gh"), `#!/bin/sh\n${script}\n`);
  chmodSync(join(dir, "gh"), 0o755);
  const run = spawnSync(
    "python3",
    ["-c", readsDriver, scriptsDir, now, JSON.stringify({ required: GATE_NAMES, ...extra })],
    { encoding: "utf8", env: { ...process.env, PATH: `${dir}:${process.env.PATH}` } },
  );
  assert.equal(run.status, 0, run.stderr);
  const lines = run.stdout.trimEnd().split("\n");
  return { out: JSON.parse(lines.pop()), printed: lines };
}

const TIMELINE = JSON.stringify([
  [
    { event: "labeled", label: { name: "changes-requested" }, created_at: "2026-09-17T09:29:59Z" },
    { event: "committed", sha: "811b32a" },
  ],
  [
    { event: "labeled", label: { name: "agent-approved" }, created_at: "2026-09-17T09:36:50Z" },
    { event: "unlabeled", label: { name: "changes-requested" }, created_at: "2026-09-17T09:36:51Z" },
  ],
]);

test("approved_at reads the latest agent-approved event across pages; changed_files reads paths", () => {
  const { out } = withGh(
    `case "$1 $2" in
       "pr view") echo '{"files":[{"path":"src/column.rs"}]}' ;;
       "api repos/{owner}/{repo}/issues/571/timeline?per_page=100") echo '${TIMELINE}' ;;
       *) echo "unexpected: $*" >&2; exit 9 ;;
     esac`,
  );
  assert.equal(out.approved_at, "2026-09-17T09:36:50Z");
  assert.deepEqual(out.changed_files, ["src/column.rs"]);
});

test("a gh that fails makes both reads None instead of ending the sweep", () => {
  const { out } = withGh(`echo "HTTP 502" >&2; exit 1`);
  assert.equal(out.approved_at, null);
  assert.equal(out.changed_files, null);
});

test("an unparseable timeline is None too", () => {
  const { out } = withGh(`echo 'not json'`);
  assert.equal(out.approved_at, null);
});

test("rescue() on a timeline that did not read holds, prints why, and returns", () => {
  const { out, printed } = withGh(
    `case "$1 $2" in
       "pr view") echo '{"files":[{"path":"src/column.rs"}]}' ;;
       *) echo "HTTP 502" >&2; exit 1 ;;
     esac`,
    { pr: approved() },
  );
  assert.equal(out.rescue, "held");
  assert.equal(printed.length, 1);
  assert.match(printed[0], /^ {8}held: the agent-approved label event did not read/);
  assert.match(printed[0], new RegExp(`merge-pr 377 --sha ${HEAD}`));
});

// verdict_covers() is the seam #2118 added: the real verdict-stands, a real
// repository of three commits (base, the returned head, the fix), and a gh
// that answers verdict-stands's one read. The stamp is the id verdict-stands
// itself prints for the returned head, which is how post-verdict receives it
// in the workflow, so no second copy of the digest lives here.
const coversDriver = `
import importlib.machinery, importlib.util, json, sys
sys.path.insert(0, sys.argv[1])
loader = importlib.machinery.SourceFileLoader("stalled_prs", sys.argv[1] + "/stalled-prs")
spec = importlib.util.spec_from_loader("stalled_prs", loader)
mod = importlib.util.module_from_spec(spec)
loader.exec_module(mod)
print(json.dumps([
    mod.verdict_covers({"number": 2110, "baseRefOid": sys.argv[2], "headRefOid": head})
    for head in sys.argv[3:]
]))
`;

test("verdict_covers: the stamped head stands, the fix pushed after it does not, an absent head is unread", () => {
  const repo = mkdtempSync(join(tmpdir(), "stalled-prs-repo-"));
  const stub = mkdtempSync(join(tmpdir(), "stalled-prs-gh-"));
  const git = (...args) =>
    execFileSync(
      "git",
      ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", ...args],
      { cwd: repo, encoding: "utf8" },
    ).trim();
  git("init", "--quiet");
  const commit = (text) => {
    writeFileSync(join(repo, "file"), text);
    git("add", "file");
    git("commit", "--quiet", "--message", text.trim());
    return git("rev-parse", "HEAD");
  };
  const [base, returnedHead, fix] = ["base\n", "round one\n", "the fix\n"].map(commit);

  const thread = (comments) =>
    writeFileSync(
      join(stub, "pr.json"),
      JSON.stringify({ title: "t", body: "b", labels: [{ name: "changes-requested" }], comments }),
    );
  writeFileSync(join(stub, "gh"), `#!/bin/sh\ncat "${stub}/pr.json"\n`);
  chmodSync(join(stub, "gh"), 0o755);
  const env = { ...process.env, PATH: `${stub}:${process.env.PATH}` };

  thread([]);
  const printed = execFileSync(join(scriptsDir, "verdict-stands"), ["2110", base, returnedHead], {
    cwd: repo,
    env,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
  });
  const id = printed.match(/^diff_id=([0-9a-f]{64})$/m)[1];
  thread([
    {
      createdAt: "2026-12-07T18:59:20Z",
      body:
        `**FAIL.** One [must].\n\n<!-- verdict fail ${id} -->\n\n---\n_reviewer · [Claude Code](https://claude.ai/code)_`,
    },
  ]);

  const absent = "0".repeat(40);
  const run = spawnSync("python3", ["-c", coversDriver, scriptsDir, base, returnedHead, fix, absent], {
    cwd: repo,
    env,
    encoding: "utf8",
  });
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(JSON.parse(run.stdout), [true, false, null]);
});

const requiredDriver = `
import importlib.machinery, importlib.util, json, sys
sys.path.insert(0, sys.argv[1])
loader = importlib.machinery.SourceFileLoader("stalled_prs", sys.argv[1] + "/stalled-prs")
spec = importlib.util.spec_from_loader("stalled_prs", loader)
mod = importlib.util.module_from_spec(spec)
loader.exec_module(mod)
print(json.dumps(mod.required_names()))
`;

// required_names() with a gh on PATH that prints `body` for the rules read.
function requiredWith(body) {
  const dir = mkdtempSync(join(tmpdir(), "stalled-prs-rules-"));
  writeFileSync(
    join(dir, "gh"),
    `#!/bin/sh\n[ "$2" = "repos/{owner}/{repo}/rules/branches/main" ] || { echo "unexpected: $*" >&2; exit 9; }\necho '${
      JSON.stringify(body)
    }'\n`,
  );
  chmodSync(join(dir, "gh"), 0o755);
  return spawnSync("python3", ["-c", requiredDriver, scriptsDir], {
    encoding: "utf8",
    env: { ...process.env, PATH: `${dir}:${process.env.PATH}` },
  });
}

test("required_names reads the contexts of the status-check rule, in ruleset order", () => {
  const run = requiredWith(RULESET);
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(JSON.parse(run.stdout), GATE_NAMES);
});

test("a ruleset that requires no check ends the sweep instead of calling every PR never-fired", () => {
  for (const body of [[], [RULESET[0]]]) {
    const run = requiredWith(body);
    assert.notEqual(run.status, 0);
    assert.match(run.stderr, /require no status check/);
  }
});
