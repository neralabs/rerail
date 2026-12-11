import { describe, expect, it } from "vitest";
import { askAtTerminal } from "../../src/cli/uninstall-question.js";

/** Strips the terminal's colour and weight codes, to read what the person sees. */
const visible = (text: string): string => text.replace(/\u001b\[[0-9;]*m/gu, "");

/** The menu set-up's terminal reader is handed, as `askAtTerminal` hands it. */
type ChoiceMenu = Parameters<Parameters<typeof askAtTerminal>[1]["choose"]>[0];

/** Set-up's terminal reader, answering with `index` (undefined: the person ended input) after drawing the menu once. */
function answering(index: number | undefined): { reader: { choose(menu: ChoiceMenu): Promise<number | undefined> }; frames: string[] } {
  const frames: string[] = [];
  return {
    frames,
    reader: {
      choose: async menu => {
        expect(menu.count).toBe(2);
        frames.push(visible(menu.frame(0)));
        return index;
      },
    },
  };
}

describe("the uninstall's question at a terminal", () => {
  it("asks whether to keep the data, saying where it is, with keeping it under the cursor", async () => {
    const written: string[] = [];
    const { reader, frames } = answering(0);

    expect(await askAtTerminal("/home/me/.rerail", reader, text => written.push(text))).toBe("keep");

    expect(visible(written.join(""))).toBe("\nUninstall Rerail from this computer?\nYour data is the rules kept on this computer, the history and the settings, in /home/me/.rerail.\n\n");
    expect(frames).toEqual([[
      "❯ 1. Uninstall and keep my data    it stays in /home/me/.rerail; set Rerail up again to get it back",
      "  2. Remove everything             deletes it too; this cannot be undone",
      "",
      "↑↓ to move, Enter to choose, or type a number: ",
    ].join("\n")]);
  });

  it.each([[1, "delete"], [undefined, undefined]] as const)("answers %j as %j", async (index, data) => {
    expect(await askAtTerminal("/home/me/.rerail", answering(index).reader, () => {})).toBe(data);
  });
});
