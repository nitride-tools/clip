import assert from "node:assert/strict";
import { test } from "node:test";
import { keyOf } from "./keys.ts";

const press = (key: string, code: string, mods: { shiftKey?: boolean; ctrlKey?: boolean } = {}) => keyOf({ key, code, shiftKey: false, ctrlKey: false, metaKey: false, ...mods });

test("Latin layouts keep what they type", () => {
  assert.equal(press("i", "KeyI"), "i");
  assert.equal(press("z", "KeyY", { ctrlKey: true }), "z"); // German
  assert.equal(press("a", "KeyQ", { ctrlKey: true }), "a"); // AZERTY
  assert.equal(press(",", "KeyM"), ",");
  assert.equal(press("ArrowLeft", "ArrowLeft"), "ArrowLeft");
});

test("other scripts go by the key's position", () => {
  assert.equal(press("ш", "KeyI"), "i");
  assert.equal(press("Ш", "KeyI", { shiftKey: true }), "I");
  assert.equal(press("с", "KeyC", { ctrlKey: true }), "c");
  assert.equal(press("х", "BracketLeft"), "[");
  assert.equal(press("б", "Comma"), ",");
});

test("the AZERTY digit row", () => {
  assert.equal(press("à", "Digit0"), "0");
  assert.equal(press("&", "Digit1", { ctrlKey: true }), "1");
  assert.equal(press("-", "Digit6"), "-");
});
