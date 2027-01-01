import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const probe = fileURLToPath(new URL("probe", import.meta.url));

test("probe passes requested test depth but not credentials, child selection or fixture writes", () => {
  for (const knobs of [{}, { MOTHERGOD_TORTURE: "1", PROPTEST_CASES: "512" }]) {
    const env = {
      PATH: process.env.PATH,
      GH_TOKEN: "fixture",
      MOTHERGOD_TORTURE_CHILD: "fixture",
      MOTHERGOD_BLESS_CLAIMS: "1",
      ...knobs,
    };
    const child = execFileSync(probe, [process.execPath, "-p", "JSON.stringify(process.env)"], { env });
    const actual = JSON.parse(child);
    for (const key of Object.keys(env)) {
      if (key !== "PATH") assert.equal(actual[key], knobs[key], key);
    }
  }
});
