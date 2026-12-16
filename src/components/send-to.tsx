/**
 * Send to: hands files to the other Nitride apps. Clip's version of the template's send-to.tsx
 * (same entries from `menuEntries`), built on Clip's dropdown menu and icon buttons. Everything
 * here renders nothing while no other app takes the files.
 */
import { ExternalLink, Forward } from "lucide-react";
import { Fragment, useEffect, useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Kbd } from "@/components/ui/misc";
import { Tooltip } from "@/components/ui/tooltip";
import { KEYS } from "@/lib/clip-menu";
import { type Entry, menuEntries } from "@/lib/suite";
import { errorText, suiteApi } from "@/lib/suite-api";

const mod = navigator.userAgent.includes("Mac") ? "⌘" : "Ctrl";
const keyNames = KEYS.send.map((k) => (k === "Mod" ? mod : k));

/** Targets depend on the kinds of file and on single vs several, not on the names: one lookup serves every row. */
const cache = new Map<string, { at: number; entries: Promise<Entry[]> }>();
const FRESH_MS = 10_000;

function cacheKey(paths: string[]): string {
  const exts = new Set(paths.map((p) => (/\.([^.\\/]+)$/.exec(p)?.[1] ?? "").toLowerCase()));
  return `${paths.length === 1 ? "1" : "n"}:${[...exts].sort().join(",")}`;
}

/** Menu entries for `paths` (installed apps first, then public ones to get). Never rejects. */
export function sendEntries(paths: string[]): Promise<Entry[]> {
  if (paths.length === 0) return Promise.resolve([]);
  const key = cacheKey(paths);
  const hit = cache.get(key);
  if (hit && Date.now() - hit.at < FRESH_MS) return hit.entries;
  const entries = suiteApi
    .targets(paths)
    .then(menuEntries)
    .catch(() => [] as Entry[]);
  cache.set(key, { at: Date.now(), entries });
  return entries;
}

/** Entries for `paths`; null until they arrive. */
export function useSendEntries(paths: string[]): Entry[] | null {
  const [entries, setEntries] = useState<Entry[] | null>(null);
  const key = paths.join("\n");
  // biome-ignore lint/correctness/useExhaustiveDependencies: key stands for paths
  useEffect(() => {
    let gone = false;
    void sendEntries(paths).then((e) => {
      if (!gone) setEntries(e);
    });
    return () => {
      gone = true;
    };
  }, [key]);
  return entries;
}

function EntryItems({ entries, paths }: { entries: Entry[]; paths: string[] }) {
  const fail = (e: unknown) => toast.error(errorText(e));
  return (
    <>
      {entries.map((e) => {
        if (e.kind === "separator") return <DropdownMenuSeparator key={e.key} />;
        if (e.kind === "get")
          return (
            <DropdownMenuItem key={e.key} onSelect={() => void suiteApi.get(e.id).catch(fail)}>
              <span className="min-w-0 flex-1 truncate">{e.label}</span>
              <ExternalLink className="ml-auto" />
            </DropdownMenuItem>
          );
        return (
          <DropdownMenuItem key={e.key} onSelect={() => void suiteApi.send(e.id, e.action, paths).catch(fail)}>
            <span className="min-w-0 flex-1 truncate">{e.label}</span>
          </DropdownMenuItem>
        );
      })}
    </>
  );
}

/** "Send to" with a submenu, inside an open dropdown (the clip menu). `open` opens the submenu from the keyboard. */
export function SendToSub({ paths, label, open }: { paths: string[]; label: string; open?: boolean }) {
  const entries = useSendEntries(paths);
  const [shown, setShown] = useState(false);
  const has = !!entries?.length;
  // Once the menu has taken focus and the entries are in.
  useEffect(() => {
    if (!open || !has) return;
    const f = requestAnimationFrame(() => setShown(true));
    return () => cancelAnimationFrame(f);
  }, [open, has]);
  if (!entries?.length) return null;
  return (
    <DropdownMenuSub open={shown} onOpenChange={setShown}>
      <DropdownMenuSubTrigger>
        <Forward />
        <span className="min-w-0 flex-1 truncate">{label}</span>
        <DropdownMenuShortcut className="mr-2">{keyNames.join("+")}</DropdownMenuShortcut>
      </DropdownMenuSubTrigger>
      <DropdownMenuSubContent className="max-h-80 min-w-48 overflow-y-auto">
        <EntryItems entries={entries} paths={paths} />
      </DropdownMenuSubContent>
    </DropdownMenuSub>
  );
}

/** Icon button with the Send to dropdown, for finished exports. `open`/`onOpenChange` let a shortcut open it. */
export function SendToButton({ paths, open, onOpenChange }: { paths: string[]; open?: boolean; onOpenChange?: (v: boolean) => void }) {
  const entries = useSendEntries(paths);
  if (!entries?.length) return null;
  return (
    <DropdownMenu open={open} onOpenChange={onOpenChange}>
      <Tooltip label={<>Send to{keyNames.map((k) => <Fragment key={k}> <Kbd>{k}</Kbd></Fragment>)}</>}>
        <DropdownMenuTrigger asChild>
          <Button size="icon-sm" variant="ghost" aria-label="Send to">
            <Forward />
          </Button>
        </DropdownMenuTrigger>
      </Tooltip>
      <DropdownMenuContent align="end" className="min-w-48" onContextMenu={(e) => e.preventDefault()}>
        <EntryItems entries={entries} paths={paths} />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
