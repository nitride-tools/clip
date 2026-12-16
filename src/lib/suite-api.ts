import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";
import type { Launch, Target } from "./suite.ts";

/** Typed wrappers for the suite commands. Identical in every app. */
export const suiteApi = {
  targets: (paths: string[]) => invoke<Target[]>("suite_targets", { paths }),
  send: (id: string, action: string | null, paths: string[]) => invoke<void>("suite_send", { id, action, paths }),
  get: (id: string) => invoke<void>("suite_get", { id }),
  takePendingLaunch: () => invoke<Launch[]>("take_pending_launch"),
};

/** Readable text of whatever a rejected invoke threw. */
export const errorText = (e: unknown): string => (e instanceof Error ? e.message : String(e));

/** Calls `onLaunch` for every launch handed to this app: at startup and whenever another app or a second start sends files. */
export function usePendingLaunch(onLaunch: (l: Launch) => void) {
  const ref = useRef(onLaunch);
  ref.current = onLaunch;
  useEffect(() => {
    let gone = false;
    const take = () =>
      suiteApi
        .takePendingLaunch()
        .then((ls) => {
          if (!gone) for (const l of ls) ref.current(l);
        })
        .catch(() => {});
    void take();
    const un = listen("launch-pending", () => void take());
    return () => {
      gone = true;
      void un.then((f) => f());
    };
  }, []);
}
