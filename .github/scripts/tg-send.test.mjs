// tg-send's stdout is a contract a session reads mid-run and acts on. A bare
// integer there was read as HTTP 429 once, retried three times, and posted
// the operator four identical status lines (#535): success and failure must
// not look alike. A local server stands in for Telegram over
// TELEGRAM_API_BASE, and these pin what each exit prints.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

const script = new URL("tg-send", import.meta.url).pathname;

// The token segment of `/bot<token>/sendMessage` selects the reply, so a test
// picks its outcome by picking its token, and the token doubles as the secret
// that must never reach stderr.
const REPLIES = {
  "tok-ok": [200, { ok: true, result: { message_id: 434, date: 1757700000 } }],
  "tok-denied": [400, { ok: false, error_code: 400, description: "Bad Request: chat not found" }],
};
const seen = [];
const server = createServer((req, res) => {
  const token = req.url.split("/")[1].slice("bot".length);
  // A body that echoes the request path is how a token reaches stderr in
  // practice (an edge or proxy error page, never Telegram's own JSON); the
  // scrub is all that stands between that and hard rule 10.
  const [status, reply] = token === "tok-echo"
    ? [502, { ok: false, description: `Bad Gateway: no upstream for ${req.url}` }]
    : (REPLIES[token] ?? [404, { ok: false, description: "Not Found" }]);
  let data = "";
  req.on("data", (chunk) => (data += chunk));
  req.on("end", () => {
    seen.push(JSON.parse(data));
    res.writeHead(status, { "content-type": "application/json" });
    res.end(JSON.stringify(reply));
  });
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
const base = `http://127.0.0.1:${server.address().port}`;
after(() => server.close());

// spawn, never spawnSync: the stub answers on this same event loop, and a
// synchronous child would hold it until the client's 20-second timeout.
function send(token, { body = "wake: schedule, no-op", args = [], api = base, env = {} } = {}) {
  return new Promise((resolve) => {
    const child = spawn("python3", [script, ...args], {
      // No Cloudflare or worker credentials on purpose: the chat-log receipt
      // and the typing decrement both degrade to a stderr note, and neither
      // is what these assert. No session id either, so a suite run from
      // inside a session still sends unsigned unless a case asks.
      env: {
        PATH: process.env.PATH,
        TELEGRAM_API_BASE: api,
        TELEGRAM_BOT_TOKEN: token,
        OPERATOR_TELEGRAM_CHAT_ID: "42",
        ...env,
      },
    });
    let stdout = "";
    let stderr = "";
    child.stdout.setEncoding("utf8").on("data", (chunk) => (stdout += chunk));
    child.stderr.setEncoding("utf8").on("data", (chunk) => (stderr += chunk));
    child.on("close", (status) => resolve({ status, stdout, stderr }));
    child.stdin.end(body);
  });
}

test("a delivered message prints message_id=<n> and nothing else on stdout", async () => {
  const { status, stdout } = await send("tok-ok");
  assert.equal(status, 0);
  assert.equal(stdout, "message_id=434\n");
});

test("a Telegram refusal exits 1 with an empty stdout and the API's reason on stderr", async () => {
  const { status, stdout, stderr } = await send("tok-denied");
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(stderr, /tg-send: HTTP 400: Bad Request: chat not found/);
  assert.doesNotMatch(stderr, /tok-denied/);
});

test("an error body that echoes the request URL reaches stderr with the token redacted", async () => {
  const { status, stdout, stderr } = await send("tok-echo");
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(stderr, /tg-send: HTTP 502: Bad Gateway: no upstream for \/bot<redacted>\/sendMessage/);
  assert.doesNotMatch(stderr, /tok-echo/);
});

test("an unreachable API exits 1 with an empty stdout", async () => {
  const { status, stdout, stderr } = await send("tok-ok", { api: "http://127.0.0.1:1" });
  assert.equal(status, 1);
  assert.equal(stdout, "");
  assert.match(stderr, /^tg-send: /);
});

test("refs become issue links and --reply-to rides as reply_parameters", async () => {
  const { status } = await send("tok-ok", { body: "shipped #535", args: ["--reply-to", "7"] });
  assert.equal(status, 0);
  const payload = seen.at(-1);
  assert.equal(payload.chat_id, "42");
  assert.deepEqual(payload.reply_parameters, { message_id: 7 });
  assert.equal(
    payload.text,
    "shipped <a href=\"https://github.com/bugabinga/mothergod/issues/535\">#535</a>",
  );
});

// Rendering. Agents write the one markdown dialect CLAUDE.md mandates, and
// Telegram speaks HTML, so until tg-send translated, every summary reached the
// operator wearing its own asterisks (operator report, 2026-09-13). These pin
// the subset and, more importantly, the two ways the naive patterns misfire.

test("house markdown becomes Telegram's own markup", async () => {
  const { status } = await send("tok-ok", {
    body: "## Summary\n\n- **done**: shipped _clean_ via `x check`",
  });
  assert.equal(status, 0);
  assert.equal(
    seen.at(-1).text,
    "<b>Summary</b>\n\n• <b>done</b>: shipped <i>clean</i> via <code>x check</code>",
  );
});

// The final response run-notice pipes through here has no writer left to
// rewrite it, so the em dash CLAUDE.md forbids is swapped here, and only here;
// everywhere a writer is still present, deny-em-dash makes them do it.
test("an em dash becomes the comma the house rule names first", async () => {
  const { status } = await send("tok-ok", {
    body: "shipped \u2014 verified\u2014twice\n\u2014 trailing",
  });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "shipped, verified, twice\ntrailing");
});

// A table has no Telegram form, so the pipes reached the phone as typed
// (operator, 2026-10-29). Each body row is one line led by its first cell,
// the rest named by their headers; an empty cell says nothing, and a cell
// past the header's width is dropped as GitHub drops it.
test("a table becomes one line per row, cells named by their header", async () => {
  const { status } = await send("tok-ok", {
    body:
      "| corpus | ours | xz -9e |\n|---|---:|---|\n| Canterbury | **1.347** | 1.403 |\n| Silesia | 2.005 | |\n| | 3.1 | 3.2 | extra |\nafter",
  });
  assert.equal(status, 0);
  assert.equal(
    seen.at(-1).text,
    "• Canterbury: ours <b>1.347</b>, xz -9e 1.403\n• Silesia: ours 2.005\n• ours 3.1, xz -9e 3.2\nafter",
  );
});

// The renderer's job is delivering the operator's text, so the two ways a
// naive table loses content are pinned: a header with nothing under it, and
// a pipe that belongs to a cell (PR #1792 review).
test("a table with no body rows keeps its header as one line", async () => {
  const { status } = await send("tok-ok", { body: "| a | b |\n|---|---|\nafter" });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "a, b\nafter");
});

test("an escaped pipe and a pipe in a code span stay inside their cell", async () => {
  const { status } = await send("tok-ok", {
    body: "| cmd | note |\n|---|---|\n| `a|b` | x\\|y |",
  });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "• <code>a|b</code>: note x|y");
});

test("piped lines without a delimiter row of the header's width stay the text they are", async () => {
  const { status } = await send("tok-ok", {
    body: "| not a table |\nplain\n| a | b |\n|---|\n| 1 | 2 |",
  });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "| not a table |\nplain\n| a | b |\n|---|\n| 1 | 2 |");
});

test("a code span is literal, markup and refs inside it included", async () => {
  const { status } = await send("tok-ok", { body: "`**x**` and `#1` stay literal" });
  assert.equal(status, 0);
  assert.equal(
    seen.at(-1).text,
    "<code>**x**</code> and <code>#1</code> stay literal",
  );
});

// The budget footer tg-send carries every week is `seven_day: ... 44% left`.
// An italic rule that ignores word boundaries runs from that underscore to
// whichever one comes next and italicizes the paragraph between them.
test("underscores inside identifiers are not emphasis", async () => {
  const { status } = await send("tok-ok", {
    body: "seven_day: 56% used, 44% left, five_hour resets soon",
  });
  assert.equal(status, 0);
  assert.equal(
    seen.at(-1).text,
    "seven_day: 56% used, 44% left, five_hour resets soon",
  );
});

// Escaping runs before rendering, so a body cannot smuggle markup through.
test("markup characters in the body stay text", async () => {
  const { status } = await send("tok-ok", { body: "5 < 6 <b>not a tag</b>" });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "5 &lt; 6 &lt;b&gt;not a tag&lt;/b&gt;");
});

// The scrubber's marker is three asterisks a side and the bold rule is two,
// so a redacted body reached the operator as `*<b>REDACTED</b>*` (#598): the
// secret was gone, the message looked broken. The marker is matched whole,
// ahead of bold, and travels as typed. The token is assembled, never spelled,
// so no scanner reads this file as a leak.
test("the redaction marker is literal text, not a bold run", async () => {
  const { status, stderr } = await send("tok-ok", {
    body: "token ghp_" + "A1".repeat(12) + " leaked",
  });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "token ***REDACTED*** leaked");
  assert.match(stderr, /redacted 1 credential-shaped/);
});

// A fenced block is quoted text, so what the operator copies from the phone
// is what was sent: no form touches its lines, and it arrives as one pre
// block (#1794). Escaping still runs, because Telegram's HTML demands it.
test("a fenced block arrives as one pre block, its lines as typed", async () => {
  const { status } = await send("tok-ok", {
    body: "before\n```sh\n# comment <x>\n- item **x** #1\n| a | b |\n|---|---|\n| 1 | 2 |\n```\nafter **b**",
  });
  assert.equal(status, 0);
  assert.equal(
    seen.at(-1).text,
    "before\n<pre># comment &lt;x&gt;\n- item **x** #1\n| a | b |\n|---|---|\n| 1 | 2 |</pre>\nafter <b>b</b>",
  );
});

// GFM's two fence rules, pinned: a closing fence is at least as long as the
// opening one, so a fence can show a fence, and an unclosed fence runs to
// the end of the body.
test("a shorter backtick run inside a fence is content, and an unclosed fence runs to the end", async () => {
  const { status } = await send("tok-ok", { body: "````\n```\ncode\n```\n````\n```\ntail" });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "<pre>```\ncode\n```</pre>\n<pre>tail</pre>");
});

// A tilde fence is a fence too, and the two kinds do not close each other
// (#1805): a heading inside `~~~` reached the phone bold where GitHub draws
// it as code. A tilde fence's info string may hold a backtick.
test("a tilde fence is a pre block, and a backtick run inside it is content", async () => {
  const { status } = await send("tok-ok", { body: "~~~ `sh`\n# c\n```\n~~~\n**z**" });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "<pre># c\n```</pre>\n<b>z</b>");
});

// A CRLF body's closing fence ended in a carriage return `$` never saw, so
// the fence ran to the end of the body (#1805). Line endings are made one
// ahead of every line pattern, and none reaches the phone.
test("a CRLF body closes its fence and carries no carriage return", async () => {
  const { status } = await send("tok-ok", { body: "a\r\n```\r\nx **b**\r\n```\r\nz **c**" });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "a\n<pre>x **b**</pre>\nz <b>c</b>");
});

// GFM ends a line on a lone carriage return as well, so one is a line
// ending here too and never reaches the phone.
test("a lone carriage return is a line ending", async () => {
  const { status } = await send("tok-ok", { body: "a\rb\n```\nx\r```\rz **c**" });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "a\nb\n<pre>x</pre>\nz <b>c</b>");
});

// A table's chat lines name every cell by its header, several times the
// source for a table nobody would say in a chat: 120 rows of three cells went
// in at 2006 chars and came out at 7330, over Telegram's cap, and the notice
// was refused (#1795). Past the cap every table goes as typed, one pre block,
// the form a human pastes a big table in; the prose around it keeps its forms.
test("a table whose chat lines would pass the cap is pasted as one pre block", async () => {
  const rows = Array.from({ length: 120 }, (_, i) => `| f${i} | **1** | #${i} |`);
  const table = [
    "| name | compressed size bytes | decompression time seconds |",
    "|---|---|---|",
    ...rows,
  ].join("\n");
  const { status } = await send("tok-ok", { body: `# sizes\n${table}\nsee #1` });
  assert.equal(status, 0);
  assert.equal(
    seen.at(-1).text,
    `<b>sizes</b>\n<pre>${table}</pre>\nsee <a href="https://github.com/bugabinga/mothergod/issues/1">#1</a>`,
  );
});

// The signature. The operator reads these on a phone and asked to see which
// model wrote each one (2027-01-01); the ladder falls back and thrifts, so
// the seat alone does not say. The model is read from the harness's
// transcript of the session, whose layout is the harness's to change: these
// pin the one shape tg-send reads and what happens the day it is gone.
function session(lines) {
  const home = mkdtempSync(join(tmpdir(), "tg-send-"));
  const project = join(home, ".claude", "projects", "-work");
  mkdirSync(project, { recursive: true });
  if (lines) {
    writeFileSync(join(project, "s1.jsonl"), lines.map((line) => JSON.stringify(line)).join("\n"));
  }
  return { HOME: home, CLAUDE_CODE_SESSION_ID: "s1", ROLE: "bdfl" };
}
const turn = (model, extra = {}) => ({ type: "assistant", message: { model }, ...extra });

test("a session's message is signed with its seat and its newest turn's model", async () => {
  const env = session([
    turn("claude-opus-5-5"),
    turn("claude-fable-5-2"),
    // Neither is a turn this session wrote: a sub-agent's, and the harness's
    // stand-in for a turn the API never produced.
    turn("claude-haiku-5-5", { isSidechain: true }),
    turn("<synthetic>"),
    { type: "user", message: { role: "user" } },
  ]);
  const { status, stderr } = await send("tok-ok", { body: "**Nothing changed.**", env });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "<b>Nothing changed.</b>\n<i>bdfl, claude-fable-5-2</i>");
  assert.doesNotMatch(stderr, /unsigned/);
});

// The signature joins the rendered text, never the body: appended to the
// body it was the body's to swallow, and an unclosed fence, which runs to the
// end by design, drew it as code inside the block (#2353).
test("the signature follows an unclosed fence instead of joining it", async () => {
  const env = session([turn("claude-fable-5-2")]);
  const { status } = await send("tok-ok", { body: "```\ncode\n", env });
  assert.equal(status, 0);
  assert.equal(seen.at(-1).text, "<pre>code</pre>\n<i>bdfl, claude-fable-5-2</i>");
});

// The signature spends from the same cap as the body. A chat form that fits
// only unsigned falls back to pasted tables; counted after the fallback was
// decided, the signature pushed it over and the message was refused.
test("a table's chat form yields to the pasted one where the signature passes the cap", async () => {
  const signature = "\n<i>bdfl, claude-fable-5-2</i>";
  const env = session([turn("claude-fable-5-2")]);
  const rows = Array.from({ length: 30 }, (_, i) => `| f${i} | **1** | #${i} |`);
  const table = ["| name | bytes | issue |", "|---|---|---|", ...rows].join("\n");
  await send("tok-ok", { body: `${table}\ny` });
  const room = 4096 - signature.length - seen.at(-1).text.length + 1;

  const fits = await send("tok-ok", { body: `${table}\n${"y".repeat(room)}`, env });
  assert.equal(fits.status, 0);
  assert.equal(seen.at(-1).text.length, 4096);
  assert.doesNotMatch(seen.at(-1).text, /<pre>/);

  const over = await send("tok-ok", { body: `${table}\n${"y".repeat(room + 1)}`, env });
  assert.equal(over.status, 0);
  assert.equal(seen.at(-1).text, `<pre>${table}</pre>\n${"y".repeat(room + 1)}${signature}`);
});

test("a session whose transcript names no model still sends, unsigned, and says so", async () => {
  const { status, stdout, stderr } = await send("tok-ok", { body: "shipped", env: session() });
  assert.equal(status, 0);
  assert.equal(stdout, "message_id=434\n");
  assert.equal(seen.at(-1).text, "shipped");
  assert.match(stderr, /tg-send: this session's transcript names no model/);
});
