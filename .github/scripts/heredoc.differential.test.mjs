// heredoc.py against the shell it models (#1461). `heredoc.test.mjs` pins
// the constructs eight review rounds on #1450 found one at a time; what
// ended those rounds was a differential fuzz against real bash, written by
// hand in three sessions and committed by none. This is that oracle, so
// the next edit to the parser is judged the way the merge was.
//
// A hole is a line bash executed that `without_posted_bodies` removed
// from the scan: both guards would have passed a command they never read.
// Every generated command plants `echo MARK_<n> >&2` in its heredoc body
// and after it, bash runs the command with the posting scripts stubbed,
// and each mark bash printed must survive in the stripped text. The other
// direction, a body kept that bash never ran, is the parser failing
// closed and is not asserted.
//
// The oracle is whichever bash runs this: 5.2 in `worker`, 5.3 in an agent
// session, where the hooks themselves run. The test's diagnostic line
// names it.
//
// A hole found here gets its fix and its swept form in one change, and
// a wide run after it. #1461 first ruled that a hole ends the parser, for
// a `--body-file` the Write tool fills; that costs every post a second
// tool call, and with this oracle in the tree a hole costs a line.
import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

// Fixed, so a red names a command anyone can regenerate; the value is
// the issue's number and carries no other meaning.
const SEED = 1461;
// The sweep below is every construct once; the rest of the count is the
// random sample, and 600 commands cost about a second of `worker`.
// HEREDOC_FUZZ_COUNT widens the sample for the session that edits the
// parser: 26,000 is the count #1450's merge was judged on.
const COUNT = Number(process.env.HEREDOC_FUZZ_COUNT ?? 600);

const scripts = new URL(".", import.meta.url).pathname;
const POSTING = ["gh-comment", "gh-pr", "tg-send", "push-branch", "post-verdict"];

// A command is one value from each list below, and each list opens with
// its plain form: `gh-comment 1 <<'EOF'`, a mark each way a body can run
// one, `EOF`, a mark.

// What encloses the operator's command and closes on its own line: a
// body after a closed substitution or quote is bash's to run.
const WRAPS = [
  ["", ""],
  ["`", " `"],
  ["`true; ", " `"],
  ["echo $(", " )"],
  ["x=$(true; ", ")"],
  [": <(", " )"],
  ["( ", " )"],
  ["{ ", "; }"],
  ["echo \"", " \""],
  ["echo '", " '"],
  ["if true; then ", "; fi"],
];

// Before the receiver on the operator's logical line.
const PREFIXES = [
  "",
  "true; ",
  "true && ",
  "false || ",
  "echo a | ",
  "( ",
  "{ ",
  "! ",
  "X=1 ",
  "X=1 Y=2 ",
  "timeout 5 ",
  "timeout -k 1 5 ",
  "timeout -s KILL 5 ",
  "env ",
  "exec ",
  "command ",
  "eval ",
  "if true; then ",
  "bash -s \";\" ",
  "bash -s { ",
  "bash -s `true` ",
  "bash -s $(true) ",
  "bash -s x{ ",
  "bash -s \\\n",
  "echo \\\n",
  "true\n",
  "echo \"a\n",
  "echo 'a\n",
  "echo \"a\"\n",
  "# note\n",
  "bash -s # ",
  "echo $(",
  "echo `",
  ": <(",
  "case x in x) ",
  "echo $'a' ",
];

// Who reads the body: the posting scripts, bare and by path, the readers
// that execute it, and readers that only consume it.
const RECEIVERS = [
  "gh-comment 1",
  ".github/scripts/gh-comment 1",
  "./gh-comment 1",
  "gh-pr claude/x \"t\"",
  "tg-send",
  "push-branch claude/x a.md",
  "post-verdict 1 pass",
  "bash",
  "bash -s",
  "sh",
  ". /dev/stdin",
  "source /dev/stdin",
  "cat",
  "cat >/dev/null",
  "true",
];

// Between the receiver and the operator.
const MIDS = [
  " ",
  "",
  " 2>&1 ",
  " \"a; gh-comment\" ",
  " 'it''s' ",
  " $(true) ",
  " `true` ",
  " <<<here ",
  " # ",
  " \\\n",
  " \"open ",
  " $( ",
  " x# ",
];

// The operator with its delimiter word, and the line offered as the
// terminator. Whether that line ends the body is bash's to say.
const HEREDOCS = [
  ["<<'EOF'", "EOF"],
  ["<<\"EOF\"", "EOF"],
  ["<<\\EOF", "EOF"],
  ["<<EOF", "EOF"],
  ["<<-'EOF'", "\tEOF"],
  ["<<-EOF", "\tEOF"],
  ["<<-'EOF'", "EOF"],
  ["<< 'EOF'", "EOF"],
  ["<<E'O'F", "EOF"],
  ["<<\"E\"OF", "EOF"],
  ["<<$'EOF'", "EOF"],
  ["<<<'EOF'", "EOF"],
  ["<<'EOF'x", "EOF"],
  ["<<'E OF'", "E OF"],
  ["<<\\\nEOF", "EOF"],
  ["<<''", ""],
  ["<<'EOF'", "\tEOF"],
  ["<<'EOF'", " EOF"],
  ["<<'EOF'", "EOF "],
  ["<<'EOF'", "eof"],
];

// After the delimiter word, on the operator's line. Three of them run
// that line on: a substitution opened here holds the lines that follow,
// and the body starts after the line that closes it.
const AFTERS = [
  "",
  " | bash",
  "; bash -s",
  " && sh",
  " \\",
  "; \\",
  "; echo \"",
  " # c",
  "; bash <<'E2'",
  " <<'E2'",
  "; gh-comment 2 <<'E2'",
  " )",
  " `",
  " $(",
  "; }",
  " `\nMARK\n`",
  " $(\nMARK\n)",
  " <(\nMARK\n)",
];

// The body. The plain one carries a mark as a command and inside the two
// substitutions bash expands in an unquoted body, so every operator
// above meets all three.
const BODIES = ["MARK\n$(MARK)\n`MARK`", "MARK", "\tMARK\n\t$(MARK)", "", "x &\nMARK", "MARK\n\nMARK"];

// After the terminator. Most tails carry a mark bash runs, so a parse
// that swallows a live line as body is a hole too.
const TAILS = [
  "MARK",
  "",
  "\"",
  ")",
  "}",
  "fi",
  "esac",
  "`",
  "EOF",
  "E2",
  "MARK\nE2\nMARK",
  "\"\nMARK",
  "bash <<'EOF'\nMARK\nEOF",
  "gh-comment 3 <<'EOF'\nMARK\nEOF\nMARK",
];

const DIMENSIONS = [WRAPS, PREFIXES, RECEIVERS, MIDS, HEREDOCS, AFTERS, BODIES, TAILS];

function command([[open, close], prefix, receiver, mid, [operator, terminator], rest, body, tail]) {
  const text = [open + prefix + receiver + mid + operator + rest + close, body, terminator, tail].join("\n");
  // Each mark gets its own number, so a printed one names its line.
  let n = 0;
  return text.replace(/MARK/g, () => `echo MARK_${n++} >&2`);
}

// Every construct once, in a command plain everywhere else: the shape of
// each hole #1450's rounds found, so one that reopens is red at any seed.
const SWEEP = DIMENSIONS.flatMap((list, d) =>
  list.map((value) => command(DIMENSIONS.map((plain, i) => (i === d ? value : plain[0]))))
);

// Constructs in combination, where the unknown holes are. Each part is
// plain half the time: a uniform pick spends the sample on commands with
// four odd parts, which mostly fail to parse and run nothing.
function sample(count, seed) {
  // mulberry32: small, seedable, the same sequence on every node.
  let a = seed >>> 0;
  const random = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  const pick = (list) => (random() < 0.5 ? list[0] : list[Math.floor(random() * list.length)]);
  return Array.from({ length: Math.max(0, count) }, () => command(DIMENSIONS.map(pick)));
}

// The posting scripts as real executables that read stdin and print
// nothing, on PATH and at the repo-relative path the prompts type.
const sandbox = mkdtempSync(join(tmpdir(), "heredoc-differential-"));
after(() => rmSync(sandbox, { recursive: true, force: true }));
mkdirSync(join(sandbox, ".github/scripts"), { recursive: true });
for (const dir of [sandbox, join(sandbox, ".github/scripts")]) {
  for (const name of POSTING) {
    writeFileSync(join(dir, name), "#!/bin/sh\ncat >/dev/null\n");
    chmodSync(join(dir, name), 0o755);
  }
}

// The marks bash printed running `text`, as the Bash tool runs it: one
// `bash -c`. Only a whole stderr line counts, so a mark quoted in a
// syntax error is not a mark that ran.
function ran(text) {
  return new Promise((resolve) => {
    const child = execFile(
      "bash",
      ["-c", text],
      { cwd: sandbox, env: { PATH: `${sandbox}:/usr/bin:/bin` }, timeout: 20_000 },
      (_error, _stdout, stderr) => resolve(stderr.split("\n").filter((line) => /^MARK_\d+$/.test(line))),
    );
    child.stdin.end();
  });
}

function stripAll(commands) {
  const r = spawnSync(
    "python3",
    [
      "-c",
      "import json, sys, heredoc; json.dump([heredoc.without_posted_bodies(c) for c in json.load(sys.stdin)], sys.stdout)",
    ],
    {
      cwd: scripts,
      input: JSON.stringify(commands),
      encoding: "utf8",
      maxBuffer: 1 << 28,
      env: { PATH: process.env.PATH },
    },
  );
  assert.equal(r.status, 0, r.stderr);
  return JSON.parse(r.stdout);
}

// Each command's verdict: the marks bash ran that `strip` left out of
// the scan (the holes), and whether the parser cut anything.
async function differential(commands, strip) {
  const stripped = strip(commands);
  // In batches: every command is a bash and its children, and a wide
  // sample started at once is a fork bomb.
  const printed = [];
  for (let i = 0; i < commands.length; i += 64) {
    printed.push(...await Promise.all(commands.slice(i, i + 64).map(ran)));
  }
  return commands.map((text, i) => ({
    command: text,
    holes: printed[i].filter((mark) => !new RegExp(`${mark}\\b`).test(stripped[i])),
    ran: printed[i].length > 0,
    cut: stripped[i] !== text,
  }));
}

test(`${COUNT} commands, seed ${SEED}: bash runs no line the parser removed`, async (t) => {
  const results = await differential([...SWEEP, ...sample(COUNT - SWEEP.length, SEED)], stripAll);
  const holes = results.filter((r) => r.holes.length > 0);
  assert.deepEqual(holes.map((r) => [r.command, r.holes]), []);
  // Not vacuous: zero holes says something only when the run held both
  // populations a hole lives between, bodies the parser cut and commands
  // bash ran a mark from.
  const cut = results.filter((r) => r.cut).length;
  const live = results.filter((r) => r.ran).length;
  const bash = spawnSync("bash", ["-c", "echo $BASH_VERSION"], { encoding: "utf8" }).stdout.trim();
  t.diagnostic(
    `bash ${bash}: sweep ${SWEEP.length}, the parser cut a body in ${cut} of ${results.length} commands, bash ran a mark in ${live}`,
  );
  assert.ok(cut * 8 >= results.length, `the parser cut a body in only ${cut} of ${results.length} commands`);
  assert.ok(live * 4 >= results.length, `bash ran a mark in only ${live} of ${results.length} commands`);
});

test("the oracle bites: a parser that cuts every body is caught, and the two plain cases read as they should", async () => {
  const cutsEverything = (commands) => commands.map((text) => text.split("\n")[0]);
  const blind = await differential(SWEEP.slice(0, 32), cutsEverything);
  assert.ok(blind.some((r) => r.holes.length > 0), "a parser that keeps only the first line showed no hole");

  const [shell, poster] = await differential(
    ["bash <<'EOF'\necho MARK_0 >&2\nEOF", "gh-comment 1 <<'EOF'\necho MARK_0 >&2\nEOF"],
    stripAll,
  );
  assert.deepEqual(
    [shell.ran, shell.cut, shell.holes],
    [true, false, []],
    "bash runs its body and the parser keeps it",
  );
  assert.deepEqual(
    [poster.ran, poster.cut, poster.holes],
    [false, true, []],
    "the stub runs nothing and the parser cuts the body",
  );
});
