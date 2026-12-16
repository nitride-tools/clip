import assert from "node:assert/strict";
import { test } from "node:test";
import { menuEntries, shortName, type Target } from "./suite.ts";

const pdf: Target = { id: "pdf", name: "Nitride PDF", installed: false, actions: [], url: "https://example.test/pdf" };
const clip: Target = {
  id: "clip",
  name: "Nitride Clip",
  installed: true,
  actions: [{ id: "open", label: "Open in Clip" }],
  url: "",
};
const images: Target = {
  id: "images",
  name: "Nitride Images",
  installed: true,
  actions: [
    { id: "open", label: "Open in Images" },
    { id: "compress", label: "Compress in Images" },
  ],
  url: "",
};

test("short name drops the suite prefix", () => {
  assert.equal(shortName("Nitride PDF"), "PDF");
  assert.equal(shortName("Other"), "Other");
});

test("no targets, no entries", () => {
  assert.deepEqual(menuEntries([]), []);
});

test("one entry per action, then a separator, then the get entries", () => {
  const e = menuEntries([pdf, clip, images]);
  assert.deepEqual(
    e.map((x) => x.kind),
    ["send", "send", "send", "separator", "get"],
  );
  assert.deepEqual(
    e.filter((x) => x.kind === "send").map((x) => x.label),
    ["Open in Clip", "Open in Images", "Compress in Images"],
  );
  const get = e[4];
  assert.equal(get.kind === "get" && get.label, "Get Nitride PDF");
  assert.equal(get.kind === "get" && get.id, "pdf");
});

test("no separator with only one group", () => {
  assert.deepEqual(menuEntries([clip]).map((x) => x.kind), ["send"]);
  assert.deepEqual(menuEntries([pdf]).map((x) => x.kind), ["get"]);
});

test("an empty action label falls back to Open in", () => {
  const e = menuEntries([{ ...clip, actions: [{ id: "open", label: "" }] }]);
  assert.equal(e[0].kind === "send" && e[0].label, "Open in Clip");
  assert.equal(e[0].kind === "send" && e[0].action, "open");
});

test("an installed target without actions still opens", () => {
  const e = menuEntries([{ ...clip, actions: [] }]);
  assert.equal(e.length, 1);
  assert.equal(e[0].kind === "send" && e[0].action, null);
});

test("keys are unique", () => {
  const keys = menuEntries([pdf, clip, images]).map((x) => x.key);
  assert.equal(new Set(keys).size, keys.length);
});
