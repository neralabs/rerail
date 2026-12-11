/**
 * The uninstall's question at a terminal: `rerail install --remove` with neither `--keep-data` nor `--delete-data`
 * asks the person whether to keep their data, before anything changes. "Remove everything" cannot be undone, so it
 * lists what it deletes and asks once more, as the OMP and Pi command does.
 */
import { MENU_KEYS_WITH_CANCEL, renderChoiceMenu, renderPromptHead } from "../harness/setup-screens.js";
import { UNINSTALL_ANSWERS, UNINSTALL_QUESTION, uninstallDataLine } from "../harness/rerail-commands.js";
import { TerminalInput } from "./setup-menu.js";

/** What the uninstall does with the person's data: the rules kept on this computer, the history and the settings. */
export type UninstallData = "keep" | "delete";

/**
 * Asks the person what to do with their data in the Rerail home `home`; undefined when they cancel. `deletes` lists
 * what removing everything deletes, each as `<path> (<what>)`, read only if they answer that.
 */
export type UninstallQuestion = (home: string, deletes: () => readonly string[]) => Promise<UninstallData | undefined>;

/** The answers' data choices, in {@link UNINSTALL_ANSWERS}' order. */
const CHOICES: readonly UninstallData[] = UNINSTALL_ANSWERS.map(answer => (answer.flag === "--keep-data" ? "keep" : "delete"));

/** The question and the line under it, ending on the blank line the menu follows. */
export function renderUninstallQuestion(home: string): string {
  return renderPromptHead(UNINSTALL_QUESTION, [uninstallDataLine(home)]);
}

/** The menu, with the cursor on `highlight`. */
export function renderUninstallMenu(home: string, highlight: number): string {
  return renderChoiceMenu(UNINSTALL_ANSWERS.map(answer => ({ label: answer.label, hint: answer.hint(home) })), highlight, MENU_KEYS_WITH_CANCEL);
}

/** The second question, after "Remove everything": what it deletes, then whether to go on. */
export function renderRemoveEverythingQuestion(deletes: readonly string[]): string {
  return renderPromptHead("Remove everything? This cannot be undone.", deletes.length === 0 ? ["There are no rules or history to delete."] : ["It deletes:", ...deletes.map(each => `  ${each}`)]);
}

/** The second question's answers: changing nothing first, under the cursor. */
const CONFIRMATIONS = [{ label: "No, change nothing" }, { label: "Yes, remove everything" }];

/**
 * Asks at a terminal through `reader`, set-up's own: Enter takes the cursor's answer, end of input cancels. "Remove
 * everything" is asked once more, with the list `deletes` gives; any answer there but yes cancels.
 */
export async function askAtTerminal(home: string, reader: Pick<TerminalInput, "choose">, write: (text: string) => void, deletes: () => readonly string[]): Promise<UninstallData | undefined> {
  write(renderUninstallQuestion(home));
  const index = await reader.choose({ count: CHOICES.length, frame: highlight => renderUninstallMenu(home, highlight) });
  const data = index === undefined ? undefined : CHOICES[index];
  if (data !== "delete") return data;
  write(renderRemoveEverythingQuestion(deletes()));
  const confirmed = await reader.choose({ count: CONFIRMATIONS.length, frame: highlight => renderChoiceMenu(CONFIRMATIONS, highlight, MENU_KEYS_WITH_CANCEL) });
  return confirmed === 1 ? "delete" : undefined;
}

/**
 * The question at this process's terminal, or undefined when there is none to ask at: stdin and stdout must both be a
 * TTY, so a coding agent's shell, CI or a pipe never waits on an answer nobody types.
 */
export function terminalUninstallQuestion(): UninstallQuestion | undefined {
  if (!process.stdin.isTTY || !process.stdout.isTTY) return undefined;
  return async (home, deletes) => {
    const write = (text: string): void => {
      process.stdout.write(text);
    };
    const reader = new TerminalInput(process.stdin, write, undefined, () => process.stdout.columns);
    try {
      return await askAtTerminal(home, reader, write, deletes);
    } finally {
      reader.close();
    }
  };
}
