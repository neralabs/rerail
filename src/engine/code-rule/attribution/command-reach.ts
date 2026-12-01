import { isAbsolute, resolve, sep } from "node:path";
import type { Shell } from "../../command-line.js";

/**
 * Where a command runs and which files it writes by name, read from its text (docs/attribution-registry.md,
 * "Attribution order"): each folder a part of it runs in, as a leading `cd`, `pushd` or `git -C` moves it from the folder
 * the call started in, and each file a redirect, `tee`, `sed -i`, `perl -i`, a copy's or move's destination, `touch`,
 * `truncate`, `rm` or `dd of=` names. A command it cannot read says nothing more than the folder it started in: it never
 * guesses, so a script that writes without naming its output names no file.
 */
export interface CommandReach {
  /** Each folder (absolute) a part of the command runs in, in order, without repeats. */
  readonly folders: readonly string[];
  /** Each file or folder (absolute) the command writes by name: a write to the file, or to anything under the folder. */
  readonly targets: readonly string[];
}

/** One simple command: its words, and the files its output redirects name. */
interface Part {
  readonly words: readonly string[];
  readonly redirects: readonly string[];
}

/** The reach of `command`, run in `shell` from `folder` (absolute). */
export function commandReach(command: string, shell: Shell, folder: string): CommandReach {
  const parts = shell === "powershell" ? powershellParts(command) : posixParts(command);
  const folders: string[] = [];
  const targets: string[] = [];
  let at = folder;
  for (const part of parts) {
    const words = withoutPrefixes(part.words);
    const name = (words[0] ?? "").toLowerCase();
    if (CHANGE_FOLDER.has(name)) {
      const to = words.slice(1).find(word => !word.startsWith("-"));
      // `cd` alone, or to a folder named by a variable, leaves Rerail not knowing where the rest runs: it stays put.
      if (to !== undefined && !to.includes("$") && to !== "~" && !to.startsWith("~/")) at = resolve(at, to);
      continue;
    }
    const runsIn = name === "git" ? gitFolder(words, at) : at;
    if (words.length > 0 || part.redirects.length > 0) folders.push(runsIn);
    for (const target of [...part.redirects, ...writeTargets(name, words)]) {
      if (target.includes("$") || target === "/dev/null" || target.startsWith("/dev/")) continue;
      targets.push(isAbsolute(target) ? target : resolve(runsIn, target));
    }
  }
  return { folders: [...new Set(folders.length === 0 ? [folder] : folders)], targets: [...new Set(targets)] };
}

/** Whether `path` (absolute) is `target`, or under it. */
export function reaches(target: string, path: string): boolean {
  return path === target || path.startsWith(`${target}${sep}`);
}

const CHANGE_FOLDER = new Set(["cd", "pushd", "chdir", "set-location", "sl", "push-location"]);

/** Words that run the command after them: `env FOO=1 make`, `sudo make`, `time make`. */
const PREFIX_COMMANDS = new Set(["env", "sudo", "time", "nohup", "command", "exec", "nice", "stdbuf"]);

/** `words` without leading variable assignments and prefix commands. */
function withoutPrefixes(words: readonly string[]): readonly string[] {
  let start = 0;
  while (start < words.length) {
    const word = words[start]!;
    if (/^[A-Za-z_][A-Za-z0-9_]*=/u.test(word) || PREFIX_COMMANDS.has(word)) start += 1;
    else if (start > 0 && PREFIX_COMMANDS.has(words[start - 1]!) && word.startsWith("-")) start += 1;
    else break;
  }
  return words.slice(start);
}

/** The folder `git -C <folder> …` runs in. */
function gitFolder(words: readonly string[], at: string): string {
  const index = words.indexOf("-C");
  const folder = index >= 0 ? words[index + 1] : undefined;
  return folder === undefined || folder.includes("$") ? at : resolve(at, folder);
}

/** The arguments of `words` that are not options. */
function operands(words: readonly string[]): string[] {
  const rest = words.slice(1);
  const end = rest.indexOf("--");
  const before = (end < 0 ? rest : rest.slice(0, end)).filter(word => !word.startsWith("-"));
  return end < 0 ? before : [...before, ...rest.slice(end + 1)];
}

/** The files the command `name` (with `words`) writes by name, as its arguments say. */
function writeTargets(name: string, words: readonly string[]): string[] {
  switch (name) {
    case "tee":
    case "touch":
    case "truncate":
    case "rm":
    case "out-file":
    case "set-content":
    case "add-content":
    case "new-item":
    case "remove-item":
      return pathOperands(words);
    case "cp":
    case "mv":
    case "install":
    case "ln":
    case "copy-item":
    case "move-item": {
      const destination = operands(words).at(-1);
      return destination === undefined || operands(words).length < 2 ? [] : [destination];
    }
    case "sed":
    case "perl":
      return inPlaceFiles(words);
    case "dd":
      return words.flatMap(word => (word.startsWith("of=") ? [word.slice(3)] : []));
    default:
      return [];
  }
}

/** A PowerShell cmdlet's `-Path`/`-FilePath`/`-LiteralPath` value, else its operands. */
function pathOperands(words: readonly string[]): string[] {
  const named = words.flatMap((word, index) => (/^-(?:path|filepath|literalpath)$/iu.test(word) && words[index + 1] !== undefined ? [words[index + 1]!] : []));
  return named.length > 0 ? named : operands(words);
}

/** The files `sed -i` or `perl -i` edits in place: its operands after the script, when it edits in place at all. */
function inPlaceFiles(words: readonly string[]): string[] {
  const options = words.slice(1).filter(word => word.startsWith("-"));
  if (!options.some(option => /^-[a-zA-Z]*i/u.test(option) || option.startsWith("--in-place"))) return [];
  // A script given with -e, -f or --expression leaves every operand a file; else the first operand is the script.
  const scriptOption = options.some(option => /^-[a-zA-Z]*[ef]$/u.test(option) || option.startsWith("--expression") || option.startsWith("--file"));
  const rest = words.slice(1);
  const files: string[] = [];
  for (let index = 0; index < rest.length; index += 1) {
    const word = rest[index]!;
    if (word.startsWith("-")) {
      // The value of -e or -f is the script, not a file.
      if (/^-[a-zA-Z]*[ef]$/u.test(word)) index += 1;
      continue;
    }
    files.push(word);
  }
  return scriptOption ? files : files.slice(1);
}

/** The simple commands of a POSIX shell command, with each one's output redirects; heredoc bodies are data, not commands. */
function posixParts(command: string): Part[] {
  const parts: Part[] = [];
  let words: string[] = [];
  let redirects: string[] = [];
  let word = "";
  let inWord = false;
  let redirect: "out" | "in" | undefined;
  const heredocs: string[] = [];
  const endWord = (): void => {
    if (!inWord) return;
    if (redirect === "out") redirects.push(word);
    else if (redirect === "in") heredocs.push(word);
    else words.push(word);
    redirect = undefined;
    word = "";
    inWord = false;
  };
  const endPart = (): void => {
    endWord();
    if (words.length > 0 || redirects.length > 0) parts.push({ words, redirects });
    words = [];
    redirects = [];
  };
  let index = 0;
  while (index < command.length) {
    const character = command[index]!;
    if (character === "'") {
      const close = command.indexOf("'", index + 1);
      word += command.slice(index + 1, close < 0 ? command.length : close);
      inWord = true;
      index = close < 0 ? command.length : close + 1;
    } else if (character === "\"") {
      index += 1;
      while (index < command.length && command[index] !== "\"") {
        if (command[index] === "\\" && index + 1 < command.length) index += 1;
        word += command[index];
        index += 1;
      }
      inWord = true;
      index += 1;
    } else if (character === "\\" && index + 1 < command.length) {
      word += command[index + 1];
      inWord = true;
      index += 2;
    } else if (character === "\n") {
      endPart();
      index += 1;
      // A heredoc's body runs from the next line to its delimiter, alone on its line.
      for (const delimiter of heredocs.splice(0)) {
        const lines = command.slice(index).split("\n");
        const close = lines.findIndex(line => line.trim() === delimiter);
        index += close < 0 ? command.length : lines.slice(0, close + 1).join("\n").length + 1;
      }
    } else if (character === "#" && !inWord) {
      const lineEnd = command.indexOf("\n", index);
      index = lineEnd < 0 ? command.length : lineEnd;
    } else if (/[;&|()]/u.test(character)) {
      // `&>` and `>&` are redirects; every other run of these ends a simple command.
      if (character === "&" && command[index + 1] === ">") {
        endWord();
        redirect = "out";
        index += command[index + 2] === ">" ? 3 : 2;
        continue;
      }
      endPart();
      index += 1;
    } else if (character === ">" || character === "<") {
      // A file descriptor before it (`2>`) is part of the operator, not a word.
      if (inWord && /^\d+$/u.test(word)) {
        word = "";
        inWord = false;
      } else {
        endWord();
      }
      if (character === "<" && command[index + 1] === "<") {
        redirect = "in";
        index += command[index + 2] === "-" ? 3 : 2;
      } else if (character === ">") {
        index += command[index + 1] === ">" || command[index + 1] === "|" ? 2 : 1;
        // `>&2` duplicates a descriptor: it names no file.
        if (command[index] === "&") {
          index += 1;
          while (index < command.length && /\d/u.test(command[index]!)) index += 1;
          continue;
        }
        redirect = "out";
      } else {
        redirect = undefined;
        index += 1;
        // An input redirect's file is read, not written: its word is skipped as an operand of nothing.
        while (index < command.length && /\s/u.test(command[index]!)) index += 1;
        while (index < command.length && !/[\s;&|()<>]/u.test(command[index]!)) index += 1;
      }
    } else if (/\s/u.test(character)) {
      endWord();
      index += 1;
    } else {
      word += character;
      inWord = true;
      index += 1;
    }
  }
  endPart();
  return parts;
}

/** The simple commands of a PowerShell command: parts split at `;`, `|` and `&&`, `>`/`>>` redirects taken as writes. */
function powershellParts(command: string): Part[] {
  return command.split(/;|\|\||&&|\||\r?\n/u).flatMap(text => {
    const redirects: string[] = [];
    const words: string[] = [];
    const tokens = text.match(/"[^"]*"|'[^']*'|>>?|[^\s>]+/gu) ?? [];
    for (let index = 0; index < tokens.length; index += 1) {
      const token = tokens[index]!;
      if (token === ">" || token === ">>") {
        const target = tokens[index + 1];
        if (target !== undefined) redirects.push(unquote(target));
        index += 1;
      } else {
        words.push(unquote(token));
      }
    }
    return words.length > 0 || redirects.length > 0 ? [{ words, redirects }] : [];
  });
}

function unquote(token: string): string {
  return /^(["']).*\1$/u.test(token) ? token.slice(1, -1) : token;
}
