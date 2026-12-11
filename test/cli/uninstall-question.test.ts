import { describe, expect, it, vi } from "vitest";
import { askAtTerminal } from "../../src/cli/uninstall-question.js";

/** Strips the terminal's colour and weight codes, to read what the person sees. */
const visible = (text: string): string => text.replace(/\u001b\[[0-9;]*m/gu, "");

/** The menu set-up's terminal reader is handed, as `askAtTerminal` hands it. */
type ChoiceMenu = Parameters<Parameters<typeof askAtTerminal>[1]["choose"]>[0];

/**
 * Set-up's terminal reader, answering each menu in turn with the next of `indexes` (undefined: the person ended input)
 * after drawing it once.
 */
function answering(...indexes: Array<number | undefined>): { reader: { choose(menu: ChoiceMenu): Promise<number | undefined> }; frames: string[] } {
  const frames: string[] = [];
  return {
    frames,
    reader: {
      choose: async menu => {
        expect(menu.count).toBe(2);
        frames.push(visible(menu.frame(0)));
        return indexes[frames.length - 1];
      },
    },
  };
}

/** What removing everything deletes, as the uninstall lists it. */
const DELETES = ["/home/me/.rerail/rerail.sqlite (rules and every repository's history)"];

describe("the uninstall's question at a terminal", () => {
  it("asks whether to keep the data, saying where it is, with keeping it under the cursor", async () => {
    const written: string[] = [];
    const { reader, frames } = answering(0);

    const deletes = vi.fn(() => DELETES);

    expect(await askAtTerminal("/home/me/.rerail", reader, text => written.push(text), deletes)).toBe("keep");

    expect(visible(written.join(""))).toBe("\nUninstall Rerail from this computer?\nYour data is the rules kept on this computer, the history and the settings, in /home/me/.rerail.\n\n");
    expect(frames).toEqual([[
      "❯ 1. Uninstall and keep my data    it stays in /home/me/.rerail; set Rerail up again to get it back",
      "  2. Remove everything             deletes it too; this cannot be undone",
      "",
      "↑↓ to move, Enter to choose, Ctrl-C to cancel, or type a number: ",
    ].join("\n")]);
    // What removing everything deletes is read only for that answer.
    expect(deletes).not.toHaveBeenCalled();
  });

  it("asks once more before removing everything, listing what it deletes, with changing nothing under the cursor", async () => {
    const written: string[] = [];
    const { reader, frames } = answering(1, 1);

    expect(await askAtTerminal("/home/me/.rerail", reader, text => written.push(text), () => DELETES)).toBe("delete");

    expect(visible(written.slice(1).join(""))).toBe(`\nRemove everything? This cannot be undone.\nIt deletes:\n  ${DELETES[0]}\n\n`);
    expect(frames[1]).toBe(["❯ 1. No, change nothing", "  2. Yes, remove everything", "", "↑↓ to move, Enter to choose, Ctrl-C to cancel, or type a number: "].join("\n"));
  });

  it.each([
    [[undefined], undefined],
    [[1, 0], undefined],
    [[1, undefined], undefined],
  ] as const)("answers %j as %j: cancelled, so nothing changes", async (indexes, data) => {
    expect(await askAtTerminal("/home/me/.rerail", answering(...indexes).reader, () => {}, () => DELETES)).toBe(data);
  });
});
