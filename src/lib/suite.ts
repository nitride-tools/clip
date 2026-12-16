/** Hand-off between Nitride apps: turns the targets the backend reports into menu entries. Identical in every app. */

export type TargetAction = { id: string; label: string };

export type Target = {
  id: string;
  name: string;
  installed: boolean;
  actions: TargetAction[];
  url: string;
};

export type Launch = { from: string | null; action: string | null; paths: string[] };

export type Entry =
  | { kind: "send"; key: string; id: string; action: string | null; label: string }
  | { kind: "separator"; key: string }
  | { kind: "get"; key: string; id: string; label: string };

/** "Nitride PDF" -> "PDF". */
export const shortName = (name: string): string => name.replace(/^Nitride\s+/, "");

export function menuEntries(targets: Target[]): Entry[] {
  const send: Entry[] = [];
  const get: Entry[] = [];
  for (const t of targets) {
    if (t.installed) {
      if (t.actions.length === 0) {
        send.push({ kind: "send", key: `${t.id}:`, id: t.id, action: null, label: `Open in ${shortName(t.name)}` });
      }
      for (const a of t.actions) {
        send.push({ kind: "send", key: `${t.id}:${a.id}`, id: t.id, action: a.id, label: a.label || `Open in ${shortName(t.name)}` });
      }
    } else {
      get.push({ kind: "get", key: `get:${t.id}`, id: t.id, label: `Get ${t.name}` });
    }
  }
  return send.length > 0 && get.length > 0 ? [...send, { kind: "separator", key: "sep" }, ...get] : [...send, ...get];
}
