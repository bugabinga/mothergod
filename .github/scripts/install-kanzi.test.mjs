// install-kanzi's contract (#2396): the commit is pinned in the script
// alone, as a full SHA, and field-tools restores the build from a cache
// keyed on the script and the image. A key without the script serves the
// old build after a pin bump; one without the image hands a binary linked
// against a newer glibc to an older runner.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../..", import.meta.url).pathname;
const script = readFileSync(join(root, ".github/scripts/install-kanzi"), "utf8");
const action = readFileSync(join(root, ".github/actions/field-tools/action.yml"), "utf8");

test("the script pins one full commit SHA and the action repeats none", () => {
  assert.match(script, /^COMMIT=[0-9a-f]{40}$/m);
  const pin = /^COMMIT=([0-9a-f]{12})/m.exec(script)[1];
  assert.ok(!action.includes(pin), "the pin lives in the script alone");
});

test("the action restores the build, keyed on script and image, before it runs the script", () => {
  const key = "key: kanzi-${{ steps.image.outputs.id }}-${{ hashFiles('.github/scripts/install-kanzi') }}";
  assert.ok(action.includes(key), "no cache keyed on the image and the script's hash");
  assert.ok(action.includes("path: ~/.field-tools\n"), "the cache holds another directory");
  assert.ok(script.includes("bin=\"$HOME/.field-tools/kanzi\""), "the script builds elsewhere");
  const run = action.indexOf("run: .github/scripts/install-kanzi");
  assert.ok(action.indexOf(key) < run, "the cache restores after the script ran");
});
