// install-kanzi's contract (#2396): the commit is pinned in the script
// alone, as a full SHA, and field-tools restores the build from a cache
// keyed on the script and the image. A key without the script serves the
// old build after a pin bump; one without the image hands a binary linked
// against a newer glibc to an older runner. The save runs inside the
// action, because a post-step save would store what a seat's session left
// at the path, and the release build runs none of this.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../..", import.meta.url).pathname;
const script = readFileSync(join(root, ".github/scripts/install-kanzi"), "utf8");
const action = readFileSync(join(root, ".github/actions/field-tools/action.yml"), "utf8");
const rustCi = readFileSync(join(root, ".github/actions/rust-ci/action.yml"), "utf8");
const release = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");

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

test("a miss is saved by the action's own last step, never by a post step at job end", () => {
  assert.doesNotMatch(action, /uses: actions\/cache@/, "actions/cache saves after the session ran");
  const steps = action.slice(action.indexOf("  steps:\n")).split(/^    - /m).slice(1);
  const at = (needle) => steps.findIndex((step) => step.includes(needle));
  const restore = at("uses: actions/cache/restore@");
  const run = at("run: .github/scripts/install-kanzi");
  const save = at("uses: actions/cache/save@");
  assert.ok(restore !== -1 && restore < run && run < save, "the order is not restore, build, save");
  assert.match(steps[save], /^if: steps\.cache\.outputs\.cache-hit != 'true'$/m);
  assert.ok(steps[save].includes("key: ${{ steps.cache.outputs.cache-primary-key }}"));
});

test("the release build restores and installs no field tool", () => {
  const steps = rustCi.split(/^    - /m);
  const step = steps.find((s) => s.includes("uses: ./.github/actions/field-tools"));
  assert.match(step, /^if: .*runner\.os == 'Linux' && inputs\.cache == 'true' && /m);
  const call = release.slice(release.indexOf("uses: ./.github/actions/rust-ci"));
  assert.match(call.split(/^      - /m)[0], /^          cache: "false"$/m);
});
