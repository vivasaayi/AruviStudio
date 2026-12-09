import assert from "node:assert/strict";
import { test } from "node:test";
import { fixtureWordErrors } from "./voice-transcript-check.mjs";

test("recognition comparison counts whole-sentence word errors", () => {
  const expected = "The quick brown fox jumps over the lazy dog.";
  assert.equal(fixtureWordErrors(expected.toLowerCase(), expected), 0);
  assert.equal(fixtureWordErrors("the quick brown fox jumps over the lazy doll", expected), 1);
  assert.equal(fixtureWordErrors("the quick brown fox jumps over the lazy dog dog", expected), 1);
  assert.equal(fixtureWordErrors("fox dog", expected), 7);
  assert.equal(fixtureWordErrors("", expected), 9);
});
