import { Clipboard, ExternalLink, FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { SendToButton } from "@/components/send-to";
import { Button } from "@/components/ui/button";
import { Tooltip } from "@/components/ui/tooltip";
import { api, errorText } from "@/lib/api";

export const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path;

/** A click handler that runs `f`, toasting `ok` on success and the error on failure. */
export function run(f: () => Promise<void>, ok?: string) {
  return () => {
    f()
      .then(() => ok && toast.success(ok))
      .catch((e) => toast.error(errorText(e)));
  };
}

/** Copy, show in folder, open and send to, for one output. `sendOpen`/`onSendOpen` let a shortcut open Send to. */
export function FileActions({ output, sendOpen, onSendOpen }: { output: string; sendOpen?: boolean; onSendOpen?: (v: boolean) => void }) {
  return (
    <>
      <Tooltip label="Copy file">
        <Button size="icon-sm" variant="ghost" aria-label="Copy file" onClick={run(() => api.copyFile(output), "Copied to clipboard")}>
          <Clipboard />
        </Button>
      </Tooltip>
      <Tooltip label="Show in folder">
        <Button size="icon-sm" variant="ghost" aria-label="Show in folder" onClick={run(() => api.reveal(output))}>
          <FolderOpen />
        </Button>
      </Tooltip>
      <Tooltip label="Open">
        <Button size="icon-sm" variant="ghost" aria-label="Open" onClick={run(() => api.openPath(output))}>
          <ExternalLink />
        </Button>
      </Tooltip>
      <SendToButton paths={[output]} open={sendOpen} onOpenChange={onSendOpen} />
    </>
  );
}
