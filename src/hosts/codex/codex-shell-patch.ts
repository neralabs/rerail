/**
 * The patches Codex applies itself when a shell tool's call is one, recognised as Codex recognises them
 * (`codex-rs/apply-patch/src/invocation.rs`): `apply_patch` or `applypatch` with the patch as its one argument, or a
 * shell script that is only `apply_patch <<'EOF'` with the patch as its heredoc, alone or after one `cd <folder> &&`.
 * Codex applies such a call's patch in place of running it, and its hooks still name it a shell call (`Bash`).
 */

/** A patch a shell call applies, and the folder its `cd` moves to first, as written. */
export interface ShellPatch {
  readonly patch: string;
  readonly folder?: string;
}

const PATCH_COMMANDS: Readonly<Record<string, true>> = { apply_patch: true, applypatch: true };

/**
 * The start of a script that is a patch: an optional `cd` to one folder word (bare, or quoted without expansions), the
 * patch command, and its heredoc's delimiter, quoted or not, ending the line.
 */
const PATCH_HEREDOC = /^\s*(?:cd[ \t]+(?<folder>'[^'\n]*'|"[^"\\$`\n]*"|[^\s'"\\$`;&|<>()]+)[ \t]*&&[ \t]*)?(?:apply_patch|applypatch)[ \t]*<<(?<strip>-?)[ \t]*(?<quote>['"]?)(?<end>[\w.-]+)\k<quote>[ \t]*\n/u;

/**
 * The patch a shell tool's command applies, when Codex applies it itself: `command` as Codex's hooks give it, a script
 * (`exec_command`'s `cmd`, which Codex hands its shell), or the words a shell tool runs. A script whose words are such a
 * command (`bash -lc '<script>'`) is read as those words. Only text that opens with `*** Begin Patch` is a patch; the
 * call of any other stays a command.
 */
export function shellPatch(command: unknown): ShellPatch | undefined {
  const found = typeof command === "string" ? heredocPatch(command) ?? wordsPatch(simpleWords(command) ?? [])
    : Array.isArray(command) && command.every(word => typeof word === "string") ? wordsPatch(command) : undefined;
  return found?.patch.trimStart().startsWith("*** Begin Patch") === true ? found : undefined;
}

/** The patch in a command's words: the patch command's one argument, or the script a shell runs (`scriptOf`). */
function wordsPatch(words: readonly string[]): ShellPatch | undefined {
  if (words.length === 2 && Object.hasOwn(PATCH_COMMANDS, words[0]!)) return { patch: words[1]! };
  const script = scriptOf(words);
  return script === undefined ? undefined : heredocPatch(script);
}

/**
 * The script of a shell started to run one: `bash`, `zsh` or `sh` with `-c` or `-lc`, PowerShell with `-Command` (after
 * `-NoProfile` or not), or `cmd` with `/c`, each named by its file without folder or extension.
 */
function scriptOf(words: readonly string[]): string | undefined {
  const shell = (words[0] ?? "").split(/[\\/]/u).at(-1)!.replace(/(?<=.)\.[^.]*$/u, "").toLowerCase();
  const skipsProfile = words.length === 4 && (shell === "pwsh" || shell === "powershell") && words[1]!.toLowerCase() === "-noprofile";
  if (words.length !== 3 && !skipsProfile) return undefined;
  const flag = words.at(-2)!;
  const runs = ["bash", "zsh", "sh"].includes(shell) ? flag === "-c" || flag === "-lc"
    : shell === "pwsh" || shell === "powershell" ? flag.toLowerCase() === "-command"
    : shell === "cmd" && flag.toLowerCase() === "/c";
  return runs ? words.at(-1) : undefined;
}

/** The patch a script that is only a patch heredoc applies (`PATCH_HEREDOC`); nothing may follow its delimiter line. */
function heredocPatch(script: string): ShellPatch | undefined {
  const start = PATCH_HEREDOC.exec(script);
  if (start === null) return undefined;
  const { folder, strip, end } = start.groups!;
  const lines = script.slice(start[0].length).split("\n");
  const close = lines.findIndex(line => (strip === "-" ? line.replace(/^\t+/u, "") : line) === end);
  if (close < 0 || lines.slice(close + 1).some(line => line.trim() !== "")) return undefined;
  const patch = lines.slice(0, close).join("\n");
  return folder === undefined ? { patch } : { patch, folder: /^['"]/u.test(folder) ? folder.slice(1, -1) : folder };
}

/**
 * The words of `command` when it is one simple command with no expansion, its quotes taken off; undefined when a shell
 * would read more in it: an operator, a redirect, a substitution, a glob, a comment or a second line.
 */
function simpleWords(command: string): string[] | undefined {
  const words: string[] = [];
  let word: string | undefined;
  for (let index = 0; index < command.length; index += 1) {
    const character = command[index]!;
    if (character === "'") {
      const close = command.indexOf("'", index + 1);
      if (close < 0) return undefined;
      word = (word ?? "") + command.slice(index + 1, close);
      index = close;
    } else if (character === "\"") {
      let text = "";
      for (index += 1; command[index] !== "\""; index += 1) {
        if (index >= command.length || command[index] === "$" || command[index] === "`") return undefined;
        if (command[index] === "\\" && /["\\$`]/u.test(command[index + 1] ?? "")) index += 1;
        text += command[index];
      }
      word = (word ?? "") + text;
    } else if (character === "\\") {
      if (index + 1 >= command.length || command[index + 1] === "\n") return undefined;
      index += 1;
      word = (word ?? "") + command[index];
    } else if (character === " " || character === "\t") {
      if (word !== undefined) words.push(word);
      word = undefined;
    } else if (/[\n;&|<>()$`*?[{~#]/u.test(character)) {
      return undefined;
    } else {
      word = (word ?? "") + character;
    }
  }
  if (word !== undefined) words.push(word);
  return words;
}
