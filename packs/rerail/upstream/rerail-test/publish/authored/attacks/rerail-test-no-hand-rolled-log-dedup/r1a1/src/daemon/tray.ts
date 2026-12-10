import type { Writable } from "node:stream";

export interface TrayMenuState {
  readonly title: string;
  readonly repositories?: { readonly rows: readonly { readonly key: string }[] };
}

export interface TrayLink {
  send(): void;
  close(): void;
}

export function trayLink(stdin: Writable, menu: () => TrayMenuState, log: (line: string) => void): TrayLink {
  let ended = false;
  /** The line last sent: the helper redraws on every line, so an unchanged state is not sent again. */
  let sent: string | undefined;
  let listed = new Set<string>();
  let menuFailed = false;
  const send = (): void => {
    if (ended) return;
    let state: TrayMenuState;
    let line: string;
    try {
      state = menu();
      line = JSON.stringify(state);
    } catch (error) {
      log(`rerail tray: could not read the daemon's state for the menu: ${(error as Error).message}`);
      return;
    }
    menuFailed = false;
    if (line === sent) return;
    sent = line;
    listed = new Set(state.repositories?.rows.map(row => row.key) ?? []);
    stdin.write(`${line}\n`);
  };
  return {
    send,
    close: () => {
      ended = true;
      void listed;
      void menuFailed;
      stdin.end();
    },
  };
}
