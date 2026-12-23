import assert from "node:assert/strict";
import { test } from "node:test";
import { api } from "./api.ts";
import { clipFiles, type ClipState } from "./clip-files.ts";

/** Clip A open, with a file operation that waits until told. */
function app() {
  const calls: string[] = [];
  const asked = { current: { path: "/a.mp4" } as { path: string } | null };
  const state = {
    mediaRef: { current: { path: "/a.mp4", name: "a.mp4" } },
    asked,
    durationRef: { current: 10 },
    segMemory: { current: {} },
    segsRef: { current: { list: [], active: 0 } },
    reelRef: { current: { list: [] } },
    hist: { current: { undo: [], redo: [], seq: 0 } },
    player: { current: null },
    resume: { current: null },
    setSelection: () => {},
    commitReel: () => {},
    editReel: () => {},
    openFile: async (path: string) => void calls.push(`open ${path}`),
    closeFile: () => calls.push("close"),
    changed: () => {},
  } as unknown as ClipState;
  let finish = (_: unknown) => {};
  const wait = () => new Promise<never>((done) => (finish = done as (_: unknown) => void));
  const settle = async (value?: unknown) => {
    await new Promise((done) => setTimeout(done, 80));
    finish(value);
  };
  return { files: clipFiles(state), calls, asked, wait, settle };
}

test("trashing the open clip closes it, unless another was asked for meanwhile", async () => {
  for (const other of [false, true]) {
    const a = app();
    api.trashFile = a.wait;
    const done = a.files.trash("/a.mp4");
    if (other) a.asked.current = { path: "/b.mp4" };
    await a.settle();
    await done;
    assert.deepEqual(a.calls, other ? [] : ["close"]);
  }
});

test("a slow rename does not jump back to the renamed clip", async () => {
  for (const other of [false, true]) {
    const a = app();
    api.renameFile = a.wait;
    const done = a.files.rename("/a.mp4", "c.mp4");
    if (other) a.asked.current = { path: "/b.mp4" };
    await a.settle("/c.mp4");
    await done;
    assert.deepEqual(a.calls, other ? [] : ["open /c.mp4"]);
  }
});
