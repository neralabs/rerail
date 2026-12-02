import { lstatSync, readFileSync, statSync } from "node:fs";
import { basename, isAbsolute, join, resolve, sep } from "node:path";
import type { Shell } from "../../command-line.js";

/**
 * Where a command runs and which files it writes by name, read from its text (docs/attribution-registry.md,
 * "Attribution order"): each folder a part of it runs in, as a leading `cd`, `pushd` or `git -C` moves it from the folder
 * the call started in (a subshell's only within it), and each file a redirect, `tee`, `sed -i`, `perl -i`, a copy's or
 * move's destination (each source's name in a destination folder), `touch`, `truncate`, `rm` or `dd of=` names. A
 * command it cannot read says nothing more than the folder it started in: it never guesses, so a script that writes
 * without naming its output names no file, and after a `cd` it cannot follow no relative file is named.
 */
export interface CommandReach {
  /** Each folder (absolute) a part of the command runs in, in order, without repeats. */
  readonly folders: readonly string[];
  /** Each file or folder (absolute) the command writes by name: a write to the file, or to anything under the folder. */
  readonly targets: readonly string[];
}

/** One simple command: its words, and the files its output redirects name; or where a subshell, `( … )`, opens or closes. */
type Part =
  | { readonly words: readonly string[]; readonly redirects: readonly string[]; readonly subshell?: undefined }
  | { readonly subshell: "open" | "close" };

/** Where a part runs: the folder, and whether a `cd` Rerail could not follow left it not knowing (`lost`). */
interface Place {
  readonly at: string;
  readonly lost: boolean;
}

/** The reach of `command`, run in `shell` from `folder` (absolute). */
export function commandReach(command: string, shell: Shell, folder: string): CommandReach {
  const folders: string[] = [];
  const targets: string[] = [];
  for (const { name, words, redirects, runsIn } of placedParts(command, shell, folder)) {
    if (runsIn !== undefined && (words.length > 0 || redirects.length > 0)) folders.push(runsIn);
    for (const target of [...redirects, ...writeTargets(name, words, runsIn)]) {
      if (target === "" || target.includes("$") || target.startsWith("/dev/")) continue;
      // In the platform's form, as its folders are: a Windows path a POSIX shell names with forward slashes too.
      if (isAbsolute(target)) targets.push(resolve(target));
      else if (runsIn !== undefined) targets.push(resolve(runsIn, target));
    }
  }
  return { folders: [...new Set(folders.length === 0 ? [folder] : folders)], targets: [...new Set(targets)] };
}

/**
 * The stash entries `command`, run in `shell` from `folder`, applies (`git stash pop`, `git stash apply`, `git stash
 * branch`), each with the folder its Git runs in, named as the stash list was before the command ran: `stash@{0}` where
 * it names none, `stash@{N}` for `N`. The command's own stash commands move the list as Git does: a pop, drop or branch
 * takes an entry out, a push or store puts one on top, and a clear empties it, so `git stash pop && git stash pop` names
 * the first two entries. Git keeps one list for a repository, its worktrees' included, so the list is followed per
 * repository (`stashListOf`), whichever of its folders a command runs in. An entry the command itself made is left out,
 * as is a Git run where Rerail cannot tell the folder, a stash named any other way, and an entry deeper than
 * `MAX_STASH_DEPTH`.
 */
export function stashesApplied(command: string, shell: Shell, folder: string): Array<{ readonly ref: string; readonly folder: string }> {
  const applied: Array<{ ref: string; folder: string }> = [];
  // By repository, the stash list as the command moved it: each entry's index before the command, or null for one it made.
  const lists = new Map<string, Array<number | null>>();
  for (const { name, words, runsIn } of placedParts(command, shell, folder)) {
    if (name !== "git" || runsIn === undefined) continue;
    const [subcommand, action, ...rest] = gitArguments(words).filter(word => !word.startsWith("-"));
    if (subcommand !== "stash") continue;
    const repository = stashListOf(runsIn);
    let list = lists.get(repository);
    if (list === undefined) lists.set(repository, list = Array.from({ length: MAX_STASH_DEPTH }, (_, index) => index));
    if (action === "list" || action === "show" || action === "create") continue;
    if (action === "clear") {
      list.length = 0;
      continue;
    }
    // `git stash` alone, `push`, `save`, `store`, or a push's own words (`git stash -m wip`, a pathspec) put one on top.
    if (action !== "pop" && action !== "apply" && action !== "drop" && action !== "branch") {
      list.unshift(null);
      continue;
    }
    const named = action === "branch" ? rest[1] : rest[0];
    const index = named === undefined ? 0 : /^\d+$/u.test(named) ? Number(named) : /^stash@\{(\d+)\}$/u.exec(named)?.[1];
    if (index === undefined) continue;
    const at = Number(index);
    const before = list[at];
    if (action !== "apply") list.splice(at, 1);
    if (action !== "drop" && typeof before === "number") applied.push({ ref: `stash@{${before}}`, folder: runsIn });
  }
  return applied;
}

/** How deep in the stash list `stashesApplied` follows an entry. */
const MAX_STASH_DEPTH = 64;

/**
 * Whose stash list a Git run in `folder` reads, as a key: the repository's common Git folder, which its worktrees share,
 * found from the nearest `.git` above the folder (a folder, or a file naming a worktree's Git folder under the common
 * one's `worktrees`). The folder itself where none is found or it cannot be read; Git's own lookup is not asked.
 */
function stashListOf(folder: string): string {
  for (let at = resolve(folder); ; at = resolve(at, "..")) {
    const dotGit = join(at, ".git");
    try {
      const entry = lstatSync(dotGit, { throwIfNoEntry: false });
      if (entry?.isDirectory() === true) return dotGit;
      if (entry?.isFile() === true) {
        const named = /^gitdir: (.+?)\s*$/mu.exec(readFileSync(dotGit, "utf8"))?.[1];
        if (named === undefined) return folder;
        const gitFolder = resolve(at, named);
        return basename(resolve(gitFolder, "..")) === "worktrees" ? resolve(gitFolder, "..", "..") : gitFolder;
      }
    } catch {
      return folder;
    }
    if (resolve(at, "..") === at) return folder;
  }
}

/** `git`'s words after its own options (`-C <folder>`, `-c <key=value>`, `--no-pager`): the subcommand and its words. */
function gitArguments(words: readonly string[]): readonly string[] {
  let index = 1;
  while (index < words.length && words[index]!.startsWith("-")) index += words[index] === "-C" || words[index] === "-c" ? 2 : 1;
  return words.slice(index);
}

/** A simple command of a command line: its name, words and redirects, and the folder it runs in where Rerail can tell. */
interface PlacedPart {
  readonly name: string;
  readonly words: readonly string[];
  readonly redirects: readonly string[];
  readonly runsIn: string | undefined;
}

/** Each simple command of `command`, run in `shell` from `folder`, with where it runs as a leading `cd` moves it. */
function* placedParts(command: string, shell: Shell, folder: string): Generator<PlacedPart> {
  const parts = shell === "powershell" ? powershellParts(command) : posixParts(command);
  let place: Place = { at: folder, lost: false };
  // A subshell's `cd` moves only the subshell: what follows it runs where it began.
  const outside: Place[] = [];
  for (const part of parts) {
    if (part.subshell === "open") outside.push(place);
    if (part.subshell !== undefined) {
      if (part.subshell === "close") place = outside.pop() ?? place;
      continue;
    }
    // An empty word (`sed -i '' …`) names nothing: as a file it would be the folder itself.
    const words = withoutPrefixes(part.words.filter(word => word !== ""));
    const name = (words[0] ?? "").toLowerCase();
    if (CHANGE_FOLDER.has(name)) {
      const to = words.slice(1).find(word => !word.startsWith("-"));
      // `cd` alone, `cd -`, or to a folder named by a variable or `~`, leaves Rerail not knowing where the rest runs: it
      // names no folder or relative file there, as it would have to guess (`lost`), until a `cd` to an absolute folder.
      if (to === undefined || to.includes("$") || to === "~" || to.startsWith("~/")) place = { ...place, lost: true };
      else if (isAbsolute(to)) place = { at: resolve(to), lost: false };
      else if (!place.lost) place = { at: resolve(place.at, to), lost: false };
      continue;
    }
    const runsIn = name === "git" ? gitFolder(words, place) : place.lost ? undefined : place.at;
    yield { name, words, redirects: part.redirects, runsIn };
  }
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

/** The folder `git -C <folder> …` runs in from `place`; undefined where Rerail cannot tell it without guessing. */
function gitFolder(words: readonly string[], place: Place): string | undefined {
  const index = words.indexOf("-C");
  const folder = index >= 0 ? words[index + 1] : undefined;
  if (folder !== undefined && !folder.includes("$") && isAbsolute(folder)) return resolve(folder);
  if (place.lost) return undefined;
  return folder === undefined || folder.includes("$") ? place.at : resolve(place.at, folder);
}

/** The arguments of `words` that are not options. */
function operands(words: readonly string[]): string[] {
  const rest = words.slice(1);
  const end = rest.indexOf("--");
  const before = (end < 0 ? rest : rest.slice(0, end)).filter(word => !word.startsWith("-"));
  return end < 0 ? before : [...before, ...rest.slice(end + 1)];
}

/** The files the command `name` (with `words`), run in `runsIn` (undefined where unknown), writes by name, as its arguments say. */
function writeTargets(name: string, words: readonly string[], runsIn: string | undefined): string[] {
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
    case "move-item":
      return copyTargets(operands(words), runsIn);
    case "sed":
    case "perl":
      return inPlaceFiles(words);
    case "dd":
      return words.flatMap(word => (word.startsWith("of=") ? [word.slice(3)] : []));
    default:
      return [];
  }
}

/**
 * What a copy, move, install or link with `operands` (its sources, then its destination) writes, run in `runsIn`: into
 * a destination that is a folder (one that exists, ends in a separator, or takes several sources) each source's name
 * there, not the whole folder; else the destination itself.
 */
function copyTargets(operands: readonly string[], runsIn: string | undefined): string[] {
  const destination = operands.at(-1);
  const sources = operands.slice(0, -1);
  if (destination === undefined || sources.length === 0) return [];
  const at = isAbsolute(destination) ? destination : runsIn === undefined ? undefined : resolve(runsIn, destination);
  const folder = sources.length > 1 || /[\\/]$/u.test(destination) || (at !== undefined && isFolder(at));
  return folder ? sources.map(source => join(destination, basename(source))) : [destination];
}

/** Whether `path` is a folder now; false where it cannot be told (not there, not permitted, a loop of links). */
function isFolder(path: string): boolean {
  try {
    return statSync(path, { throwIfNoEntry: false })?.isDirectory() === true;
  } catch {
    return false;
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
        // Inside double quotes a backslash escapes only `$`, a backtick, `"`, `\` and a line break: before anything
        // else it stays, as in a quoted Windows path.
        if (command[index] === "\\" && /[$`"\\\n]/u.test(command[index + 1] ?? "")) index += 1;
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
      // A subshell, `( … )` or `$( … )`, moves only itself: where it opens and closes is kept.
      if (character === "(") parts.push({ subshell: "open" });
      else if (character === ")") parts.push({ subshell: "close" });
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
