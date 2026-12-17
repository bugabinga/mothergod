// Fixtures for video-intel, the watch behind the operator's 2026-12-16
// directive (a watched channel posts, the factory reads and changes).
//
// The property that matters is the one every reader script here owes:
// "nothing pending" and "could not look" never read alike. A feed that
// parses to no entry, a response with no text and a missing key are each
// a failed read, and each is pinned below as one. The pure functions take
// their inputs as arguments so none of this touches the network.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const scriptsDir = new URL(".", import.meta.url).pathname;
const script = `${scriptsDir}video-intel`;

const driver = `
import importlib.machinery, importlib.util, json, sys
loader = importlib.machinery.SourceFileLoader("video_intel", sys.argv[1] + "/video-intel")
spec = importlib.util.spec_from_loader("video_intel", loader)
mod = importlib.util.module_from_spec(spec)
loader.exec_module(mod)
call = json.loads(sys.stdin.read())
try:
    if call["fn"] == "pending":
        out = mod.pending(mod.entries(call["feed"]), mod.judged(call["sources"]))
    else:
        out = mod.transcript_text(call["response"])
    print(json.dumps({"ok": out}))
except mod.Unreadable as err:
    print(json.dumps({"unreadable": str(err)}))
`;

const call = (payload) => {
  const res = spawnSync("python3", ["-c", driver, scriptsDir], {
    input: JSON.stringify(payload),
    encoding: "utf-8",
  });
  assert.equal(res.status, 0, res.stderr);
  return JSON.parse(res.stdout);
};

const entry = (id, published, title) => `
  <entry>
    <yt:videoId>${id}</yt:videoId>
    <title>${title}</title>
    <published>${published}</published>
  </entry>`;

const feed = (...rows) => `<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns:yt="http://www.youtube.com/xml/schemas/2015" xmlns="http://www.w3.org/2005/Atom">
  <title>A channel</title>${rows.join("")}
</feed>`;

const NEWER = entry("bbbbbbbbbbb", "2026-12-16T13:00:17+00:00", "Newer");
const OLDER = entry("aaaaaaaaaaa", "2026-12-01T21:22:13+00:00", "Older");

test("pending is the feed minus what the sources file cites, oldest first", () => {
  const all = call({ fn: "pending", feed: feed(NEWER, OLDER), sources: "no citation here" });
  assert.deepEqual(
    all.ok.map((v) => v.id),
    ["aaaaaaaaaaa", "bbbbbbbbbbb"],
  );
  assert.equal(all.ok[0].channel, "A channel");

  const one = call({
    fn: "pending",
    feed: feed(NEWER, OLDER),
    sources: "- 2026-12-18: A channel, \"Older\" (https://youtu.be/aaaaaaaaaaa). REJECTED: ...",
  });
  assert.deepEqual(
    one.ok.map((v) => v.id),
    ["bbbbbbbbbbb"],
  );
});

test("a video mentioned without its youtu.be link is still pending", () => {
  // The citation is the state. A title or a bare id in prose must not
  // clear a video, or a sentence about a video would silently judge it.
  const res = call({
    fn: "pending",
    feed: feed(OLDER),
    sources: "Theo posted \"Older\", id aaaaaaaaaaa, worth a look",
  });
  assert.equal(res.ok.length, 1);
});

test("a feed with no video entry is unreadable, never caught up", () => {
  assert.match(call({ fn: "pending", feed: feed(), sources: "" }).unreadable, /no video entry/);
  assert.match(call({ fn: "pending", feed: "<html>Sign in", sources: "" }).unreadable, /not XML/);
});

test("a transcript is the text of the documented response shape", () => {
  const res = call({
    fn: "text",
    response: {
      status: "completed",
      steps: [
        { content: [{ type: "thought", text: "planning" }] },
        { content: [{ type: "text", text: "First part." }] },
        { content: [{ type: "text", text: "Second part." }] },
      ],
    },
  });
  assert.equal(res.ok, "First part.\n\nSecond part.");
});

test("an error, an unfinished or an empty response is unreadable, never an empty transcript", () => {
  assert.match(
    call({ fn: "text", response: { error: { code: 403, message: "API key not valid" } } })
      .unreadable,
    /API key not valid/,
  );
  assert.match(
    call({ fn: "text", response: { status: "in_progress", steps: [] } }).unreadable,
    /status in_progress/,
  );
  assert.match(call({ fn: "text", response: [] }).unreadable, /not a JSON object/);
});

test("transcript without the key says UNREADABLE and exits 1 before any request", () => {
  const env = { ...process.env };
  delete env.GEMINI_API_KEY;
  const res = spawnSync(script, ["transcript", "aaaaaaaaaaa"], { env, encoding: "utf-8" });
  assert.equal(res.status, 1);
  assert.match(res.stdout, /UNREADABLE, GEMINI_API_KEY is not set/);
});

test("a malformed id is refused as usage, not sent anywhere", () => {
  const res = spawnSync(script, ["transcript", "../../etc/passwd"], { encoding: "utf-8" });
  assert.equal(res.status, 2);
  assert.match(res.stdout, /is not a video id/);
});
