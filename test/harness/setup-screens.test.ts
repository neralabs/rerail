import { describe, expect, it } from "vitest";
import {
  CONFIRM_PACKS_ANSWERS,
  NO_REPO_ANSWERS,
  READ_REPO_ANSWERS,
  readRepoQuestion,
  renderCannotInstall,
  renderBanner,
  renderGitMissing,
  renderInstalled,
  renderOnPath,
  renderAnswerHint,
  renderMenu,
  pickPacksQuestion,
  recommendedPacksQuestion,
  renderPacksPrompt,
  renderQuestion,
  renderQuestionHead,
  renderSessionsDeclined,
  sessionsQuestion,
  renderNoRepoQuestion,
  renderNodeTooOld,
  renderNotNow,
  renderReadRepoQuestion,
  renderRecommendedPacks,
  renderSkipped,
  renderSummary,
  notRunLine,
  renderTips,
  renderUnsupportedPlatform,
  renderWslNote,
  type AgentsConnection,
  type CodingAgent,
  type DashboardLink,
  type RecommendedPacksInput,
  type SetupLane,
  type SummaryInput,
} from "../../src/harness/setup-screens.js";

const ANSI = /\u001b\[/;
const stripAnsi = (text: string): string => text.replace(/\u001b\[[0-9;]*m/g, "");

const CLAUDE: CodingAgent = { id: "claude-code", name: "Claude Code" };
const CURSOR: CodingAgent = { id: "cursor", name: "Cursor" };
const CODEX: CodingAgent = { id: "codex", name: "Codex" };
const WORKS_WITH: readonly CodingAgent[] = [{ id: "omp", name: "OMP" }, { id: "pi", name: "Pi" }, CLAUDE, CODEX, CURSOR];
const CONNECTED: AgentsConnection = { connected: [CLAUDE, CURSOR], anyFound: true, worksWith: WORKS_WITH };
const OPENED: DashboardLink = { url: "http://127.0.0.1:7777/#rules", browserOpened: true };
const NOT_OPENED: DashboardLink = { url: "http://127.0.0.1:7777/#rules", browserOpened: false, noBrowserReason: "this looks like a remote session" };

const PACKS: RecommendedPacksInput = {
  repoName: "acme-web",
  repoPath: "/Users/me/code/acme-web",
  packs: [
    { id: "typescript", name: "TypeScript", ruleCount: 74, reason: "matches the typescript dependency in package.json and *.ts files", packageName: "@neralabs/rerail-pack-typescript", version: "0.1.1", installed: null },
    { id: "acme-api", name: "acme-api", ruleCount: 92, reason: "matches the acme_api package", packageName: "@neralabs/rerail-pack-acme-api", version: "1.2.0", installed: "1.2.0" },
  ],
  available: [
    { id: "typescript", packageName: "@neralabs/rerail-pack-typescript", version: "0.1.1", name: "TypeScript", reason: "matches the typescript dependency in package.json and *.ts files" },
    { id: "acme-api", packageName: "@neralabs/rerail-pack-acme-api", version: "1.2.0", name: "acme-api", reason: "matches the acme_api package" },
    { id: "python", packageName: "@neralabs/rerail-pack-python", version: "0.1.2", name: "Python" },
  ],
  agentsFound: [CLAUDE, CURSOR],
};

const SUMMARY: SummaryInput = {
  repoName: "acme-web",
  packNames: ["TypeScript", "acme-api"],
  ruleCount: 166,
  dashboard: OPENED,
  agents: CONNECTED,
};

const LANES: readonly SetupLane[] = ["terminal", "agent"];

/** Every screen, rendered in one lane, so lane-wide properties can be checked once. */
function everyScreen(lane: SetupLane): Record<string, string> {
  return {
    T2: renderInstalled(lane, []),
    T2p: renderOnPath({ binDir: "/Users/me/.rerail/bin", locations: ["/Users/me/.zshrc"], home: "/Users/me" }, lane),
    T2b: renderQuestion(sessionsQuestion({ carriedArgs: [] }), lane),
    T2x: renderSessionsDeclined(lane),
    T3: renderReadRepoQuestion({ repoName: "acme-web", repoPath: "/Users/me/code/acme-web" }, lane),
    T4: renderRecommendedPacks(PACKS, lane),
    T5: renderNotNow([CLAUDE, CURSOR], lane),
    T6: renderSummary(SUMMARY, lane),
    C6b: renderTips(lane),
    E1: renderCannotInstall({ installCommand: "npx rerail" }, lane),
    E2: renderNodeTooOld({ found: "20.11.1", requiredMajor: 24 }, lane),
    E3: renderNoRepoQuestion({}, lane),
    E5: renderSkipped(CONNECTED, lane, []),
    E6: renderSummary({ ...SUMMARY, dashboard: NOT_OPENED }, lane),
    E7: renderUnsupportedPlatform({ problem: { kind: "musl" }, minGlibc: "2.39" }, lane),
    E8: renderGitMissing({ looked: ["/usr/bin/git"], installCommand: "sudo apt-get install git" }, lane),
    T2w: renderWslNote({ folder: "/mnt/c/code/acme-web" }, lane),
  };
}

describe("both lanes", () => {
  it("the agent lane is plain text and the terminal lane is styled", () => {
    for (const [screen, text] of Object.entries(everyScreen("agent"))) expect(text, screen).not.toMatch(ANSI);
    for (const screen of ["T2", "T3", "T4", "T6", "E2", "E3"]) expect(everyScreen("terminal")[screen], screen).toMatch(ANSI);
  });

  it("no screen mentions /rerail-test, which is not in v1", () => {
    for (const lane of LANES) {
      for (const [screen, text] of Object.entries(everyScreen(lane))) expect(text, `${lane} ${screen}`).not.toContain("rerail-test");
    }
  });

  it("strips control characters from data before printing it", () => {
    const text = renderSummary({ ...SUMMARY, repoName: "acme\u001b]8;;evil\u0007-web" }, "agent");
    expect(text).toContain("Rerail is on in acme]8;;evil-web ·");
    expect(text).not.toMatch(/[\u001b\u0007]/);
  });
});

describe("T2 installed", () => {
  it("says Rerail is installed, nothing is on yet and the code is untouched, leaving the version to the banner", () => {
    expect(stripAnsi(renderInstalled("terminal", []))).toBe(">^ᴥ^<  Rerail installed · nothing is on yet, your code is untouched\n");
    expect(renderInstalled("agent", [])).toBe("Rerail is installed. Nothing is on yet, and your code is untouched.\n");
  });

  it("names the repo Rerail is on in already, or how many, instead of saying nothing is on", () => {
    expect(stripAnsi(renderInstalled("terminal", ["acme-web"]))).toBe(">^ᴥ^<  Rerail installed · already on in acme-web\n");
    expect(renderInstalled("agent", ["acme-web"])).toBe("Rerail is installed. It is already on in acme-web.\n");
    expect(renderInstalled("json", ["acme-web", "acme-api"])).toBe("Rerail is installed. It is already on in 2 repos.\n");
  });

  it("claims neither that nothing is on nor where it is, where the repos Rerail is on in could not be read", () => {
    expect(stripAnsi(renderInstalled("terminal", undefined))).toBe(">^ᴥ^<  Rerail installed\n");
    expect(renderInstalled("agent", undefined)).toBe("Rerail is installed.\n");
    for (const lane of LANES) {
      const text = stripAnsi(renderSkipped(CONNECTED, lane, undefined));
      expect(text).toContain("Rerail is installed\n");
      expect(text).not.toMatch(/not on in any repo|on in \d+ repos|on in acme/u);
    }
  });
});

describe("T2 on PATH", () => {
  it("names the launcher and the startup file from ~, and only a whole home folder becomes ~", () => {
    const input = { binDir: "/Users/me/.rerail/bin", locations: ["/Users/me/.bashrc", "/Users/meg/.profile"], home: "/Users/me/" };
    expect(stripAnsi(renderOnPath(input, "terminal"))).toBe("● You can run `rerail` from any new terminal\n");
    expect(renderOnPath(input, "agent")).toBe("Added ~/.rerail/bin to PATH in ~/.bashrc and /Users/meg/.profile. Open a new terminal to run rerail.\n");
    expect(renderOnPath({ binDir: String.raw`C:\Users\me\.rerail\bin`, locations: [String.raw`HKCU\Environment Path`], home: String.raw`C:\Users\me` }, "agent"))
      .toContain(String.raw`Added ~\.rerail\bin to PATH in HKCU\Environment Path.`);
  });

  it("says what to do when it could not", () => {
    const text = stripAnsi(renderOnPath({ binDir: "/Users/me/.rerail/bin", locations: [], failure: "EACCES: permission denied", home: "/Users/me" }, "terminal"));
    expect(text).toBe("△ Couldn’t add ~/.rerail/bin to PATH (EACCES: permission denied). Add it yourself to run rerail from a terminal.\n");
  });
});

describe("T1 banner", () => {
  it("draws the footer's mark in a terminal, plain under NO_COLOR, and nothing for a coding agent", () => {
    expect(stripAnsi(renderBanner({ version: "0.3.0", depth: "truecolor" }, "terminal"))).toBe("\n  R E R A I L   set-up · 0.3.0\n\n");
    expect(renderBanner({ version: "0.3.0", depth: "none" }, "terminal")).not.toMatch(ANSI);
    expect(renderBanner({ version: "0.3.0", depth: "truecolor" }, "agent")).toBe("");
  });
});

describe("T2b may Rerail read sessions", () => {
  it("never says nothing is sent while a remote is set up: it names each remote's host and how to stop", () => {
    const sent = renderQuestion(sessionsQuestion({ carriedArgs: [], remoteHosts: ["ingest.example.com"] }), "agent");
    expect(sent).not.toContain("Nothing is sent anywhere");
    expect(sent).toContain("  ! Sent to the remote set up on this computer: ingest.example.com.");
    expect(sent).toContain("rerail remote remove <name>");
    const two = renderQuestion(sessionsQuestion({ carriedArgs: [], remoteHosts: ["a.example.com", "b.example.com"] }), "agent");
    expect(two).toContain("Sent to the remotes set up on this computer: a.example.com, b.example.com.");
    const unknown = renderQuestion(sessionsQuestion({ carriedArgs: [], remoteHosts: null }), "agent");
    expect(unknown).not.toContain("Nothing is sent anywhere");
    expect(renderQuestion(sessionsQuestion({ carriedArgs: [], remoteHosts: [] }), "agent")).toContain("  ✓ Stays on this computer. Nothing is sent anywhere.");
  });

  it("says what it sees and why, and its yes carries the folder the run was named", () => {
    const form = sessionsQuestion({ carriedArgs: ["--repo", "/Users/me/code/acme-web"] });
    const text = renderQuestion(form, "agent");
    expect(text).toContain("OK for Rerail to read your coding agent sessions?");
    expect(text).toContain("Rerail checks your coding agent’s work, not you. It reads what you ask\nthe agent, what the agent does, and the files it edits.");
    expect(text).toContain("  ✓ Stays on this computer. Nothing is sent anywhere.");
    expect(text).toContain("  ✓ You’re asked once, for every repo you start Rerail in.\n  ✓ Stop Rerail in a repo anytime: run rerail stop in its folder.");
    expect(text).toContain("1. Yes, that’s OK\n");
    expect(text).toMatch(/2\. Not now, cancel set-up +nothing is connected or started/);
    expect(text).toContain("1. rerail setup --answer allow --repo /Users/me/code/acme-web");
    expect(text).toContain("2. rerail setup --answer decline");
  });

  // Relayed by a coding agent, the person reads the question in a session; most agents read only sessions started after set-up.
  it("asked in a coding agent session, asks about sessions like that one", () => {
    expect(renderQuestion(sessionsQuestion({ carriedArgs: [], inSession: true }), "agent")).toContain("OK for Rerail to read coding agent sessions like this one?");
    expect(renderQuestion(sessionsQuestion({ carriedArgs: [] }), "terminal")).toContain("OK for Rerail to read your coding agent sessions?");
  });

  // Set-up installed Rerail before asking, so "No" does not leave the machine as it was: the screen says so.
  it("after no, says Rerail stays installed and off, and how to remove it", () => {
    expect(renderSessionsDeclined("agent")).toBe([
      "● Set-up stopped. Nothing new was connected or started.",
      "  Rerail needs your sessions to check rules. Run set-up again whenever you want to allow it.",
      "  Rerail stays installed, and off; rerail install --remove takes it off this computer.",
      "",
    ].join("\n"));
  });
});

describe("question steps", () => {
  const form = readRepoQuestion({ repoName: "acme-web", repoPath: "/Users/me/code/acme-web" });

  it("numbers the step before the question in the terminal, only when given one", () => {
    expect(stripAnsi(renderQuestion(form, "terminal", { index: 2, total: 3 }))).toContain("Step 2 of 3 · Find rule packs for acme-web?");
    expect(stripAnsi(renderQuestion(form, "terminal"))).not.toContain("Step");
  });

  it("leaves the step out for a coding agent", () => {
    expect(renderQuestion(form, "agent", { index: 2, total: 3 })).not.toContain("Step");
  });

  it("lines the hints up in one column past the longest answer", () => {
    const rows = stripAnsi(renderQuestion(form, "terminal")).split("\n");
    const other = rows.find(row => row.includes("2. Scan a different repo…")) ?? "";
    const skip = rows.find(row => row.includes("3. Skip, I’ll pick packs")) ?? "";
    expect(other.indexOf("e.g. ~/code/landing-page")).toBe(skip.indexOf("Rerail won’t scan"));
    expect(other).toMatch(/…    e\.g\./);
  });

  it("draws the terminal menu as the question draws its answers, with the cursor where it is moved", () => {
    const question = stripAnsi(renderQuestion(form, "terminal", { index: 2, total: 3 }));
    expect(`${stripAnsi(renderQuestionHead(form, { index: 2, total: 3 }))}${stripAnsi(renderMenu(form, 0))}`)
      .toBe(`${question}\n↑↓ to move, Enter to choose, or type a number: `);
    const rows = stripAnsi(renderMenu(form, 2)).split("\n");
    expect(rows).toHaveLength(form.choices.length + 2);
    expect(rows[0]).toMatch(/^  1\. Yes, scan acme-web/u);
    expect(rows[2]).toMatch(/^❯ 3\. Skip, I’ll pick packs/u);
    expect(rows.at(-2)).toBe("");
  });

  it("says which numbers a typed answer may be", () => {
    expect(stripAnsi(renderAnswerHint(3))).toBe("Type a number from 1 to 3.");
  });
});

describe("T3 / C3 ask before reading", () => {
  const input = { repoName: "acme-web", repoPath: "/Users/me/code/acme-web" };

  it.each(LANES)("names the repo, says what scanning does, and offers three answers (%s)", lane => {
    const text = stripAnsi(renderReadRepoQuestion(input, lane));
    expect(text).toContain("Find rule packs for acme-web?");
    expect(text).toContain("Rule packs are best practices, mostly the same ones linters use\n(ESLint, Ruff, Clippy…).\n");
    expect(text).toContain("Rerail checks while your coding agent writes it, so the agent\nfixes problems in the same turn, before review or CI.");
    expect(text).toContain([
      "  ✓ Your linter and CI stay as they are. Rerail doesn’t change them.",
      "  ✓ Scanning looks at file types and dependencies to suggest packs, not at",
      "    how your code is written. Your code stays on this computer.",
      "  ✓ It also reads the ESLint, oxlint or Ruff config at the repo’s root:",
      "    rules that config turns off start off in Rerail too.",
    ].join("\n"));
    expect(text).toContain([
      "  ✓ Nothing is installed or turned on until you say yes.",
      "",
      "Tip: Rerail can enforce your linter rules as your agent writes. We",
      "recommend turning those rules off in your linter to avoid duplicate checks.",
    ].join("\n"));
    expect(text).toContain("1. Yes, scan acme-web");
    expect(text).toMatch(/2\. Scan a different repo… +e\.g\. ~\/code\/landing-page/);
    expect(text).toMatch(/3\. Skip, I’ll pick packs +Rerail won’t scan/);
  });

  it("puts the terminal cursor on the first answer", () => {
    expect(stripAnsi(renderReadRepoQuestion(input, "terminal"))).toContain("❯ 1. Yes, scan acme-web");
  });

  it("tells the coding agent to ask, not answer, and how to call set-up again for each answer", () => {
    const text = renderReadRepoQuestion(input, "agent");
    expect(READ_REPO_ANSWERS).toEqual(["yes", "other-folder", "pick-myself"]);
    expect(text).toContain("Ask them this, as written, and wait for their reply");
    expect(text).toContain("Do not choose for them.");
    expect(text).toContain("1. rerail setup --answer yes --repo /Users/me/code/acme-web");
    expect(text).toContain("2. rerail setup --repo <the folder they name>");
    expect(text).toContain("3. rerail setup --answer pick-myself --repo /Users/me/code/acme-web");
    expect(text.indexOf("1. Yes, scan acme-web")).toBeLessThan(text.indexOf("1. rerail setup"));
  });

  it("quotes a repo path the shell would split, and uses the given set-up command", () => {
    const setupCommand = { shell: "posix", words: ["npx", "rerail", "setup"] } as const;
    const text = renderReadRepoQuestion({ repoName: "it's mine", repoPath: "/tmp/it's mine", setupCommand }, "agent");
    expect(text).toContain("1. npx rerail setup --answer yes --repo '/tmp/it'\\''s mine'");
  });
});

describe("answer commands for PowerShell", () => {
  // Node and the CLI, as set-up writes a PowerShell answer (`setupAnswerCommand`).
  const words = [String.raw`C:\Program Files\nodejs\node.exe`, String.raw`C:\Users\Alice O'Neil\.rerail\current\dist\cli\cli.js`];
  const setupCommand = { shell: "powershell", words: [...words, "setup", "--relay", "--powershell"] } as const;
  const launcher = String.raw`& 'C:\Program Files\nodejs\node.exe' 'C:\Users\Alice O''Neil\.rerail\current\dist\cli\cli.js' setup --relay --powershell`;

  it("quotes every answer's values for PowerShell, which would split two packs at their comma", () => {
    const text = renderRecommendedPacks({ ...PACKS, repoPath: String.raw`C:\code\acme $web`, setupCommand }, "agent");
    expect(text).toContain(`1. ${launcher} --answer start --repo 'C:\\code\\acme $web' --packs 'typescript@0.1.1,acme-api@1.2.0'\n`);
    expect(text).toContain(`3. ${launcher} --answer not-now\n`);
  });

  it("puts the value the agent writes in single quotes, so the packs it names stay one argument", () => {
    const text = renderRecommendedPacks({ ...PACKS, setupCommand }, "agent");
    expect(text).toContain(`2. To choose the rule packs: ${launcher} --answer choose --repo /Users/me/code/acme-web --packs '<packs>', with`);
    const read = renderReadRepoQuestion({ repoName: "acme-web", repoPath: "/Users/me/code/acme-web", setupCommand }, "agent");
    expect(read).toContain(`2. ${launcher} --repo '<the folder they name>'`);
  });

  // PowerShell ends a single-quoted value at any of the five quote characters, so `--repo 'C:\code\O'Neil'` is a parse
  // error and nothing runs; each written twice stays in the value.
  it("tells the agent to write each of PowerShell's five quotes twice in the folder it writes in", () => {
    const twice = "with each ' \u2018 \u2019 \u201A \u201B in <the folder they name> written twice";
    const read = renderReadRepoQuestion({ repoName: "acme-web", repoPath: "/Users/me/code/acme-web", setupCommand }, "agent");
    expect(read).toContain(`2. ${launcher} --repo '<the folder they name>', ${twice}\n`);
    expect(renderNoRepoQuestion({ setupCommand }, "agent")).toContain(`1. ${launcher} --repo '<the folder they name>', ${twice}\n`);
    // A pack name holds no quote; a POSIX shell's agent quotes the folder as it needs.
    expect(renderRecommendedPacks({ ...PACKS, setupCommand }, "agent")).not.toContain("written twice");
    expect(renderNoRepoQuestion({}, "agent")).not.toContain("written twice");
  });
});

describe("T4 / C4 recommended rule packs", () => {
  it("keeps the blank line before what follows the question in --json, where the question goes out as data", () => {
    const text = renderQuestion(recommendedPacksQuestion(PACKS, "json"), "json");
    expect(text).toContain("work out what went wrong.\n\nWhen your coding agent breaks a rule, Rerail tells it");
    expect(renderQuestion(sessionsQuestion({ carriedArgs: [] }), "json")).not.toMatch(/^\n/u);
  });

  it.each(LANES)("lists each rule pack first, then its rule count, then why it is suggested, then what a yes connects (%s)", lane => {
    const text = stripAnsi(renderRecommendedPacks(PACKS, lane));
    expect(text).toContain("Scanned acme-web. 2 rule packs suggested for what it’s built with:");
    expect(text).toMatch(/Rule pack\s+Rules\s+Why suggested/);
    expect(text).toMatch(/TypeScript\s+74\s+matches the typescript dependency in package\.json and \*\.ts files/);
    expect(text).toMatch(/acme-api\s+92\s+matches the acme_api package/);
    expect(text).not.toContain("Installs from npm");
    expect(text).not.toContain("replaces");
    expect(text).toContain("  Will connect to: Claude Code, Cursor\n  Adds /rerail commands and a status line to each. Connecting is free.\n  The commands load Rerail’s skills: instructions your agent follows to write rules and to work out what went wrong.");
    expect(text).toContain("Start Rerail in acme-web with these 2 rule packs?");
    expect(text).toContain("When your coding agent breaks a rule, Rerail tells it, and the agent fixes\nits own work. Rerail never edits your code itself.");
    expect(text).toContain("1. Yes, start Rerail");
    expect(text).toMatch(/2\. Change rule packs… +here or in the dashboard/);
    expect(text).toMatch(/3\. Not now +nothing is turned on/);
    expect(text).not.toMatch(/Review them first|Type something else|pick rule packs myself|4\. /);
  });

  it("offers start, change and not now, in that order", () => {
    expect(CONFIRM_PACKS_ANSWERS).toEqual(["start", "choose", "not-now"]);
  });

  it("carries the versions shown in the yes, lists every pack for choosing, and changes nothing on not now", () => {
    const text = renderRecommendedPacks(PACKS, "agent");
    expect(text).toContain("1. rerail setup --answer start --repo /Users/me/code/acme-web --packs typescript@0.1.1,acme-api@1.2.0");
    expect(text).toContain("2. To choose the rule packs: rerail setup --answer choose --repo /Users/me/code/acme-web --packs <packs>, with comma-separated packs from: typescript@0.1.1,acme-api@1.2.0,python@0.1.2.");
    expect(text).toContain("3. rerail setup --answer not-now\n");
    expect(text).not.toContain("--agents");
    expect(renderRecommendedPacks({ ...PACKS, packs: [] }, "agent")).toContain("1. rerail setup --answer start --repo /Users/me/code/acme-web\n");
  });

  it("leaves out Change rule packs… when there is no pack to choose from", () => {
    const text = stripAnsi(renderRecommendedPacks({ ...PACKS, packs: [], available: [] }, "terminal"));
    expect(text).not.toContain("Change rule packs");
    expect(text).toMatch(/2\. Not now/);
  });

  it("warns when a yes replaces a version every repo on this computer runs", () => {
    const text = stripAnsi(renderRecommendedPacks({ ...PACKS, packs: [{ ...PACKS.packs[1]!, installed: "1.1.0" }] }, "terminal"));
    expect(text).toContain("  △ @neralabs/rerail-pack-acme-api@1.2.0 replaces 1.1.0, which every repo on this computer uses.");
  });

  it("names a third party's pack with its publisher, and says before a yes that Rerail has not reviewed it", () => {
    const acme = { ...PACKS.packs[0]!, id: "@acme/rerail-pack-sql", name: "Acme SQL", packageName: "@acme/rerail-pack-sql", thirdParty: "@acme" };
    const text = stripAnsi(renderRecommendedPacks({ ...PACKS, packs: [acme, PACKS.packs[1]!] }, "terminal"));

    expect(text).toMatch(/^ {2}Acme SQL \(by @acme\)\s+\d+/mu);
    expect(text).toContain("  △ @acme/rerail-pack-sql is by @acme, not Rerail. Rerail has not reviewed it: its rules run as they are set, and their steer text reaches the coding agent.");
    expect(text.match(/not Rerail/gu)).toHaveLength(1);
  });

  it("aligns the table columns for long rule pack names", () => {
    const text = renderRecommendedPacks({ ...PACKS, packs: [{ ...PACKS.packs[0]!, name: "A very long rule pack name", ruleCount: 12, reason: "the reason" }] }, "agent");
    const header = text.split("\n").find(line => line.includes("Rule pack")) ?? "";
    const row = text.split("\n").find(line => line.includes("A very long")) ?? "";
    expect(row.indexOf("12")).toBe(header.indexOf("Rules"));
    expect(row.indexOf("the reason")).toBe(header.indexOf("Why suggested"));
  });

  it("lists what the lint config did not read, then the rules it starts on, off or configures, counting past eight lines", () => {
    const settings = Array.from({ length: 8 }, (_, index) => ({ ruleId: `eslint-rule-${index}`, folder: index === 0 ? "tests" : "", on: false as const, config: null, explicit: true, because: `.eslintrc.json: "rule-${index}": "off"` }));
    const text = renderRecommendedPacks({
      ...PACKS,
      lintConfig: {
        settings: [
          { ruleId: "typescript-eslint-consistent-type-definitions", folder: "", on: null, config: { option: "type" }, explicit: true, because: ".eslintrc.json: \"x\": [\"error\",\"type\"]" },
          { ruleId: "eslint-no-debugger", folder: "", on: true, config: null, explicit: true, because: ".eslintrc.json: \"no-debugger\": \"error\"" },
          ...settings,
        ],
        notes: ["eslint.config.ts is not read: Rerail never runs your config."],
      },
    }, "agent");
    expect(text).toContain([
      "  From your lint config (read as data, never run):",
      "    eslint.config.ts is not read: Rerail never runs your config.",
      "    typescript-eslint-consistent-type-definitions starts with option = \"type\"  .eslintrc.json: \"x\": [\"error\",\"type\"]",
      "    eslint-no-debugger starts on  .eslintrc.json: \"no-debugger\": \"error\"",
      "    eslint-rule-0 starts off in tests/  .eslintrc.json: \"rule-0\": \"off\"",
      "    eslint-rule-1 starts off  .eslintrc.json: \"rule-1\": \"off\"",
    ].join("\n"));
    expect(text).toContain("    eslint-rule-3 starts off");
    expect(text).not.toContain("eslint-rule-4");
    expect(text).toContain("    …and 4 more.");
    expect(renderRecommendedPacks({ ...PACKS, lintConfig: { settings: [], notes: [] } }, "agent")).not.toContain("lint config");
  });

  it("counts the rules a linter's defaults or a preset decide, one row per reason, within the eight lines", () => {
    const implicit = (index: number, on: boolean, because: string) => ({ ruleId: `eslint-rule-${index}`, folder: "", on, config: null, explicit: false, because });
    const text = renderRecommendedPacks({
      ...PACKS,
      lintConfig: {
        settings: [
          ...Array.from({ length: 87 }, (_, index) => implicit(index, false, "not turned on in eslint.config.js")),
          implicit(100, true, "eslint.config.js: js.configs.recommended"),
          { ruleId: "eslint-no-console", folder: "", on: true, config: { allow: ["warn"] }, explicit: false, because: "eslint.config.js: js.configs.recommended" },
          ...Array.from({ length: 6 }, (_, index) => ({ ruleId: `eslint-off-${index}`, folder: "", on: false, config: null, explicit: true, because: `eslint.config.js: "off-${index}": "off"` })),
        ],
        notes: [],
      },
    }, "agent");
    expect(text).toContain([
      "  From your lint config (read as data, never run):",
      "    87 rules start off  not turned on in eslint.config.js",
      "    1 rule starts on  eslint.config.js: js.configs.recommended",
      "    eslint-no-console starts on with allow = [\"warn\"]  eslint.config.js: js.configs.recommended",
      "    eslint-off-0 starts off  eslint.config.js: \"off-0\": \"off\"",
    ].join("\n"));
    expect(text).not.toContain("eslint-rule-");
    expect(text).toContain("    eslint-off-3 starts off");
    expect(text).not.toContain("eslint-off-4");
    expect(text).toContain("    …and 2 more.");
  });

  it("marks the scan with a bullet in the terminal only", () => {
    expect(stripAnsi(renderRecommendedPacks(PACKS, "terminal"))).toContain("● Scanned acme-web. 2 rule packs suggested for what it’s built with:");
    expect(renderRecommendedPacks(PACKS, "agent")).not.toContain("● Scanned");
  });

  it("speaks of one rule pack in the singular", () => {
    const text = renderRecommendedPacks({ ...PACKS, packs: PACKS.packs.slice(0, 1) }, "agent");
    expect(text).toContain("Scanned acme-web. 1 rule pack suggested for what it’s built with:");
    expect(text).toContain("Start Rerail in acme-web with this rule pack?");
  });

  it("says plainly when no rule pack fits, and when no coding agent was found", () => {
    const text = renderRecommendedPacks({ ...PACKS, packs: [], agentsFound: [] }, "agent");
    expect(text).toContain("Scanned acme-web. No rule pack matches what it’s built with.");
    expect(text).not.toContain("Packs look for");
    expect(text).not.toContain("Rule pack ");
    expect(text).toContain("Start Rerail in acme-web with no rule packs on?");
    expect(text).toContain("  Will connect to: no coding agents found");
    expect(text).not.toContain("Adds /rerail commands");
  });

  type NoFitExplanation = NonNullable<RecommendedPacksInput["nothingFits"]>;
  const NO_FIT: NoFitExplanation = {
    fileCount: 13,
    endings: [{ ending: ".py", fileCount: 9 }, { ending: ".md", fileCount: 4 }],
    notScanned: [{ folder: "fixtures", fileCount: 2 }],
    git: true,
    stoppedEarly: false,
    nearMisses: [{ name: "Python", fileCount: 9, excludedBy: [{ glob: "tests/", fileCount: 6 }, { glob: "scripts/", fileCount: 3 }] }],
    packs: [
      { id: "python", name: "Python", files: ["*.py", "*.pyi"], dependencies: [] },
      { id: "typescript", name: "TypeScript", files: ["*.ts", "*.mts", "*.cts", "*.tsx"], dependencies: ["typescript"] },
      { id: "node", name: "Node.js", files: ["*.cjs"], dependencies: ["express", "koa", "fastify"] },
    ],
  };
  const noFit = (nothingFits: Partial<NoFitExplanation>): string =>
    renderRecommendedPacks({ ...PACKS, packs: [], nothingFits: { ...NO_FIT, ...nothingFits } }, "agent");

  it("says why no rule pack fits: what the scan found and skipped, the pack that came closest, and what each pack looks for", () => {
    const block = [
      "Scanned acme-web. No rule pack matches what it’s built with.",
      "",
      "  Found           .py 9 · .md 4",
      "                  from Git’s list of files, which leaves out what Git ignores",
      "  Not scanned     fixtures/ (2)",
      "  Closest         Python excludes the 9 files it looks for: tests/ (6),",
      "                  scripts/ (3)",
      "  Packs look for  Python      *.py, *.pyi",
      "                  TypeScript  *.ts, *.mts, *.cts, +1 more,",
      "                              dependency: typescript",
      "                  Node.js     *.cjs, dependencies: express, koa, +1 more",
    ].join("\n");
    expect(stripAnsi(renderRecommendedPacks({ ...PACKS, packs: [], nothingFits: NO_FIT }, "terminal"))).toContain(`● ${block}`);
    expect(noFit({})).toContain(block);
  });

  it("lists every file ending, so a lone source file among many others is not hidden", () => {
    const endings = [[".md", 40], [".json", 12], [".yaml", 6], [".toml", 2], [".go", 1]] as const;
    expect(noFit({ endings: endings.map(([ending, fileCount]) => ({ ending, fileCount })) })).toContain("  Found           .md 40 · .json 12 · .yaml 6 · .toml 2 · .go 1\n");
  });

  it("counts the files it found when none has an ending, and says no files only when there were none", () => {
    expect(noFit({ fileCount: 4, endings: [], git: false })).toContain("  Found           4 files, none with an ending\n");
    expect(noFit({ fileCount: 0, endings: [], git: false })).toContain("  Found           no files\n");
  });

  it("says how the scan read the repository: Git's list, or a walk that stopped early", () => {
    expect(noFit({ git: false })).not.toContain("Git’s list");
    expect(noFit({ git: false, stoppedEarly: true, fileCount: 200_000 })).toContain("                  the scan stopped early, after 200,000 files\n");
  });

  it("names the folders it did not scan, and leaves the row out when it skipped none", () => {
    expect(noFit({ notScanned: [{ folder: "node_modules" }, { folder: "fixtures" }], git: false })).toContain("  Not scanned     node_modules/, fixtures/\n");
    expect(noFit({ notScanned: [] })).not.toContain("Not scanned");
  });

  it("names at most two closest packs and three excludes each, counting the other excludes, and leaves the row out when none came close", () => {
    const excludedBy = ["tests/", "scripts/", "docs/", "tools/", "ci/"].map((glob, index) => ({ glob, fileCount: 5 - index }));
    const text = noFit({ nearMisses: [
      { name: "Python", fileCount: 15, excludedBy },
      { name: "Complexity", fileCount: 4, excludedBy: [{ glob: "tests/", fileCount: 4 }] },
      { name: "PHP", fileCount: 1, excludedBy: [{ glob: "tests/", fileCount: 1 }] },
    ] });
    expect(text).toContain("                  scripts/ (4), docs/ (3), +2 more\n");
    expect(text).toContain("Complexity excludes the 4 files it looks for");
    expect(text).not.toContain("PHP excludes");
    expect(noFit({ nearMisses: [] })).not.toContain("Closest");
  });

  it("wraps a long dependency list within the column", () => {
    const packs = [{ id: "web", name: "Third Party Web Framework", files: [], dependencies: ["@nestjs/core", "@feathersjs/feathers", "a", "b"] }];
    const rows = noFit({ packs }).split("\n").filter(row => row.startsWith(" ".repeat(18)) && /@|\+2 more/u.test(row));
    expect(rows.every(row => row.length <= 80)).toBe(true);
    expect(rows.join(" ").replace(/\s+/gu, " ")).toContain("dependencies: @nestjs/core, @feathersjs/feathers, +2 more");
  });

  it("caps the pack name column, giving a name too long for it a row of its own", () => {
    const packs = [{ id: "long", name: "An Exceedingly Long Third Party Pack", files: ["*.x"], dependencies: [] }, NO_FIT.packs[0]!];
    // The column is 24 characters and the gap after it: 26.
    expect(noFit({ packs })).toContain([
      "  Packs look for  An Exceedingly Long Third Party Pack",
      `${" ".repeat(18 + 26)}*.x`,
      `${" ".repeat(18)}${"Python".padEnd(26)}*.py, *.pyi`,
    ].join("\n"));
  });

  it("explains nothing when a pack fits", () => {
    const text = renderRecommendedPacks({ ...PACKS, nothingFits: NO_FIT }, "agent");
    expect(text).not.toContain("Found ");
    expect(text).not.toContain("Packs look for");
  });
});

describe("T5 not now", () => {
  it.each(LANES)("says nothing was installed or turned on, and how to start later (%s)", lane => {
    const text = stripAnsi(renderNotNow([CLAUDE, CURSOR], lane));
    expect(text).toContain("● Set-up stopped. No rule packs were installed and nothing was turned on.");
    expect(text).toContain(`Start Rerail in this repo whenever you’re ready with ${lane === "terminal" ? "rerail start" : "/rerail-start"}.`);
  });

  it("writes the start command as Codex types it when Codex is the only coding agent", () => {
    const text = renderNotNow([CODEX], "agent");
    expect(text).toContain("Start Rerail in this repo whenever you’re ready with $rerail-start.");
    expect(text).not.toContain("/rerail-start");
  });

  it("gives Codex's form too when Codex is one of several coding agents", () => {
    const text = renderNotNow([CLAUDE, CODEX], "agent");
    expect(text).toContain("whenever you’re ready with /rerail-start.\n  In Codex, type $rerail-start.");
  });
});

describe("T6 / C6 summary", () => {
  it.each(LANES)("has every decided line, ending on the link and the other repos (%s)", lane => {
    const text = stripAnsi(renderSummary(SUMMARY, lane));
    expect(text).toContain("● Rerail is on in acme-web · 2 rule packs, 166 rules\n");
    expect(text).toContain("  Try it    Open a new agent session and type /rerail-show-me\n            to watch Rerail catch and fix a broken rule.\n");
    expect(text).toContain("  Manage    http://127.0.0.1:7777/#rules\n            Opening in your browser.\n");
    expect(text).toContain("  Rerail is only on in acme-web. To add another repo, type /rerail-start there.");
    expect(text).toContain("  Type /rerail in any new session for help and every command.");
    expect(text).not.toMatch(/Connected|Rule packs {2}|Your own/);
    expect(text).not.toMatch(/close this/i);
  });

  it.each(LANES)("says which added packs have rules this Rerail does not run, under the count that leaves them out (%s)", lane => {
    const notRun = [{ name: "JavaScript", version: "0.1.9", ruleCount: 4 }, { name: "TypeScript", version: "0.1.8", ruleCount: 2 }];
    const lines = stripAnsi(renderSummary({ ...SUMMARY, ruleCount: 160, notRun }, lane)).split("\n");
    const at = lines.indexOf("● Rerail is on in acme-web · 2 rule packs, 160 rules");
    const note = lines.slice(at + 1, lines.indexOf("", at));
    expect(note.every(line => line.startsWith("  ") && line.length <= 74)).toBe(true);
    expect(note.map(line => line.trim()).join(" ")).toBe(
      "This Rerail does not run 6 rules of JavaScript 0.1.9 (4) and TypeScript 0.1.8 (2): they test a token parsed files now leave out. Each pack's next version runs them again; rerail packs list names them.",
    );
    expect(stripAnsi(renderSummary(SUMMARY, lane))).not.toContain("does not run");
  });

  it("says the same of one rule of one pack in the singular", () => {
    expect(notRunLine([{ name: "Python", version: "0.1.10", ruleCount: 1 }])).toBe(
      "This Rerail does not run 1 rule of Python 0.1.10 (1): it tests a token parsed files now leave out. The pack's next version runs it again; rerail packs list names it.",
    );
    expect(notRunLine([])).toBeUndefined();
  });

  it("puts the tips below the divider, after the link, in the terminal", () => {
    const text = stripAnsi(renderSummary(SUMMARY, "terminal"));
    const link = text.indexOf("Manage");
    const divider = text.indexOf("── Good to know ──");
    expect(divider).toBeGreaterThan(link);
    expect(text).not.toContain("optional");
    expect(text.indexOf("When a rule is broken, Rerail can:")).toBeGreaterThan(divider);
  });

  it("dims every tip line in the terminal", () => {
    const tips = renderTips("terminal").trimEnd().split("\n");
    for (const line of tips) expect(line).toMatch(/^\u001b\[2m.*\u001b\[22m$/);
  });

  it("offers the tips in the agent lane and keeps them for when the person asks", () => {
    const text = renderSummary(SUMMARY, "agent");
    const offer = text.indexOf("Want a few tips for your first session? Just ask.");
    expect(offer).toBeGreaterThan(text.indexOf("Manage"));
    expect(text.indexOf("Only if they ask for tips")).toBeGreaterThan(offer);
    expect(text.indexOf("A few things for your first session.")).toBeGreaterThan(offer);
    expect(text).not.toContain("── Good to know");
  });

  it("names other repos where Rerail is already on, instead of saying it is only on here", () => {
    const text = renderSummary({ ...SUMMARY, otherStartedRepos: ["landing-page", "docs"] }, "agent");
    expect(text).toContain("  Rerail is also on in landing-page and docs. To add another repo, type /rerail-start there.");
    expect(text).not.toContain("only on in");
  });

  it("speaks of one rule pack and one rule in the singular", () => {
    expect(renderSummary({ ...SUMMARY, packNames: ["TSLint"], ruleCount: 1 }, "agent")).toContain("Rerail is on in acme-web · 1 rule pack, 1 rule\n");
  });

  it("says no rule packs are on, not zero of them, where none fit the repo", () => {
    const text = renderSummary({ ...SUMMARY, packNames: [], ruleCount: 0 }, "agent");
    expect(text).toContain("● Rerail is on in acme-web · no rule packs on yet\n");
    expect(text).not.toContain("0 rule packs");
  });

  it("shows the link alone when an earlier run opened it", () => {
    const text = renderSummary({ ...SUMMARY, dashboard: { url: "http://x/#rules", browserOpened: false, linkOnly: true } }, "agent");
    expect(text).toContain("  Manage    http://x/#rules\n\n");
    expect(text).not.toMatch(/browser/);
  });

  it.each(LANES)("writes the commands as Codex takes them, and says to trust its hooks, where Codex is the only agent (%s)", lane => {
    const text = stripAnsi(renderSummary({ ...SUMMARY, agents: { ...CONNECTED, connected: [CODEX], codexTrust: true } }, lane));
    expect(text).toContain("  Codex     Trust Rerail’s hooks once, or Codex runs none of them:\n            in the Codex app, Settings > Hooks; in the Codex CLI, /hooks.\n");
    expect(text).toContain("  Try it    Open a new agent session and type $rerail-show-me\n");
    expect(text).toContain("To add another repo, type $rerail-start there.");
    expect(text).toContain("  Type $rerail in any new session for help and every command.");
    expect(text).toContain("  $rerail-create   write or change a rule, or get suggestions");
    expect(text).not.toMatch(/ \/rerail/u);
  });

  it("says how to remove OMP's plugin install of Rerail when OMP loads it beside the one set-up connected", () => {
    const text = stripAnsi(renderSummary({ ...SUMMARY, agents: { ...CONNECTED, ompPlugin: true } }, "terminal"));
    expect(text).toContain("  OMP       OMP also loads Rerail from its plugin install, so two copies run.\n            Run omp plugin uninstall @neralabs/rerail, then restart OMP.\n");
    expect(stripAnsi(renderSummary(SUMMARY, "terminal"))).not.toContain("omp plugin uninstall");
  });

  it("says Claude Code's hooks start with node, what that costs and how to try cmd.exe again, where cmd.exe ran no command", () => {
    const agents = { ...CONNECTED, nodeHookFallback: true };
    const row = [
      "  Claude    cmd.exe could not run a test command, so Rerail’s hooks start",
      "            with node. Where Claude Code’s PATH finds another Node first,",
      "            each hook event starts a second Node.",
      "            Run rerail install --refresh to try cmd.exe again.\n",
    ].join("\n");
    expect(stripAnsi(renderSummary({ ...SUMMARY, agents }, "terminal"))).toContain(row);
    expect(stripAnsi(renderSkipped(agents, "terminal", []))).toContain(row);
    expect(stripAnsi(renderSummary(SUMMARY, "terminal"))).not.toContain("install --refresh");
  });

  it("names Codex's form of the commands beside the others' where Codex is one of several agents", () => {
    const text = renderSummary({ ...SUMMARY, agents: { ...CONNECTED, connected: [CLAUDE, CODEX] } }, "agent");
    expect(text).toContain("type /rerail-show-me\n            to watch Rerail catch and fix a broken rule.\n            In Codex, type $rerail-show-me.\n");
    expect(text).toContain("  In Codex, type $rerail-create.");
    expect(text).not.toContain("/hooks");
  });

  it.each(LANES)("says the hooks of a coding agent whose hook failed are written, not that its config was left (%s)", lane => {
    const failed = [{ agent: CLAUDE, message: "Claude Code's Rerail hook did not answer within 30 s", registered: true as const }];
    const text = stripAnsi(renderSummary({ ...SUMMARY, agents: { ...CONNECTED, connected: [CLAUDE, CURSOR], failed } }, lane));
    expect(text).toContain([
      "  △ Couldn’t connect Claude Code: Claude Code's Rerail hook did not answer within 30 s",
      "    Rerail’s hooks are written, but they fail. Fix that, then run rerail setup again to connect Claude Code.",
    ].join("\n"));
    expect(text).not.toContain("left its config");
  });

  it.each(LANES)("names a coding agent it could not connect, with the file, why, and what to do (%s)", lane => {
    const failed = [{ agent: CLAUDE, message: "Expected property name or '}' in JSON at position 4", file: "/Users/me/.claude/settings.json" }];
    const text = stripAnsi(renderSummary({ ...SUMMARY, agents: { ...CONNECTED, connected: [CURSOR], failed } }, lane));
    expect(text).toContain([
      "  △ Couldn’t connect Claude Code: /Users/me/.claude/settings.json is not plain JSON",
      "    (Expected property name or '}' in JSON at position 4). Rerail left the file as it is.",
      "    Take out its comments and trailing commas, then run rerail setup again to connect Claude Code.",
    ].join("\n"));
    expect(text).toContain("type /rerail-show-me");
  });

  it.each(LANES)("says no coding agent was found, which ones Rerail works with, and how to connect one, instead of how to try it (%s)", lane => {
    const text = stripAnsi(renderSummary({ ...SUMMARY, agents: { connected: [], anyFound: false, worksWith: WORKS_WITH } }, lane));
    expect(text).toContain([
      "  Agents    No coding agent found on this computer.",
      "            Rerail works with OMP, Pi, Claude Code, Codex and Cursor.",
      "            Install one, then run rerail setup again to connect it.",
    ].join("\n"));
    expect(text).toContain("To add another repo, run rerail start there.");
    expect(text).not.toContain("rerail-show-me");
    expect(text).not.toContain("in any new session");
  });

  it.each([
    ["with Cursor connected", [CLAUDE, CURSOR], "  Restart   Open a new agent session (in Cursor, reload the window or restart Cursor)\n            so newly installed hooks and commands appear.\n"],
    ["without Cursor connected", [CLAUDE], "  Restart   Open a new agent session so newly installed hooks and commands appear.\n"],
  ] as const)("shows the restart step when registration changed (%s)", (_label, connected, row) => {
    const agents = { ...CONNECTED, connected, restartRequired: true };
    expect(stripAnsi(renderSummary({ ...SUMMARY, agents }, "agent"))).toContain(row);
    expect(stripAnsi(renderSkipped(agents, "agent", []))).toContain(row);
    expect(stripAnsi(renderSummary({ ...SUMMARY, agents: { ...CONNECTED, connected, restartRequired: false } }, "agent"))).not.toContain("Restart");
  });

  it("names the coding agents set-up run again connected", () => {
    expect(renderSummary({ ...SUMMARY, agents: { ...CONNECTED, added: [CURSOR] } }, "agent"))
      .toContain("● Rerail is on in acme-web · 2 rule packs, 166 rules\n  Now also connected: Cursor.\n");
  });
});

describe("C6b tips", () => {
  it.each(LANES)("explains Steer and Log only, and lists /rerail-create and /rerail-stop (%s)", lane => {
    const text = stripAnsi(renderTips(lane));
    expect(text).toContain("  When a rule is broken, Rerail can:\n    Steer   tell your agent, so it fixes it      most rules start here\n    Log     only record it, for you to review\n  Change a rule’s mode in the dashboard.");
    expect(text).not.toContain("Block");
    expect(text.match(/^ {2}\/rerail\S*/gm)).toEqual(["  /rerail-create", "  /rerail-stop"]);
    expect(text).toContain("  /rerail-create   write or change a rule, or get suggestions");
    expect(text).toContain("  /rerail-stop     stop Rerail in this repo");
    expect(text).not.toContain("Commands appear in a new session");
  });

  it("adds the new-session hint in tips only when registration changed, naming Cursor reload when Cursor is connected", () => {
    expect(stripAnsi(renderTips("agent", [CLAUDE], true))).toContain(
      "  Commands appear in a new session; open one after set-up to use them.",
    );
    expect(stripAnsi(renderTips("agent", [CLAUDE, CURSOR], true))).toContain(
      "  Commands appear in a new session (in Cursor, reload the window or restart Cursor first).",
    );
    expect(stripAnsi(renderTips("agent", [CLAUDE, CURSOR], false))).not.toContain("Commands appear in a new session");
  });

  it("opens with a line for the person in the agent lane", () => {
    expect(renderTips("agent").startsWith("A few things for your first session.\n")).toBe(true);
  });
});

describe("E1 coding agent can't install", () => {
  it("says nothing was changed and hands over the terminal command", () => {
    const text = renderCannotInstall({ installCommand: "npx rerail" }, "agent");
    expect(text).toContain("✕ Blocked: this session can’t write outside the project folder.");
    expect(text).toContain("Rerail installs into your home folder, so it stopped before changing anything.");
    expect(text).toContain("I couldn’t install Rerail from here. This session is sandboxed, and nothing was changed.");
    expect(text).toContain("Run this in your own terminal instead. It takes a few minutes:");
    expect(text.trimEnd().endsWith("\nnpx rerail")).toBe(true);
  });

  it("names a different blocker when given one", () => {
    expect(renderCannotInstall({ installCommand: "npx rerail", reason: "a company policy blocks npx" }, "agent")).toContain(
      "✕ Blocked: a company policy blocks npx.",
    );
  });
});

describe("E3 no repo here", () => {
  it.each(LANES)("asks which project to start with, folder first (%s)", lane => {
    const text = stripAnsi(renderNoRepoQuestion({}, lane));
    expect(text).toContain("△ No Git repository here.  Rerail needs one project to read.");
    expect(text).toContain("Which project do you want to start with?");
    expect(text).toContain("Rerail reads it on this computer only, to suggest rule packs.");
    expect(text).toMatch(/1\. Type the folder… +for example “~\/code\/acme-web”/);
    expect(text).toMatch(/2\. Skip for now +start Rerail later, in a session/);
    expect(text).not.toContain("pick rule packs");
  });

  it("tells the coding agent how to pass each answer", () => {
    const text = renderNoRepoQuestion({}, "agent");
    expect(NO_REPO_ANSWERS).toEqual(["folder", "skip"]);
    expect(text).toContain("1. rerail setup --repo <the folder they name>");
    expect(text).toContain("2. rerail setup --answer skip");
    expect(text).not.toContain("pick-myself");
  });
});

describe("E4 skip, I’ll pick packs", () => {
  const input = { repoName: "acme-web", repoPath: "/Users/me/code/acme-web", available: PACKS.available, unavailable: [] };

  it("lists the packs once in the terminal, numbered at the prompt after “Choose rule packs…”", () => {
    const question = stripAnsi(renderQuestion(pickPacksQuestion(input, "terminal"), "terminal"));
    expect(question).not.toContain("python@0.1.2");
    expect(question).toContain("Which rule packs should Rerail start with in acme-web?");
    expect(stripAnsi(renderPacksPrompt({ available: PACKS.available }))).toContain("  3. python@0.1.2  Python");
  });

  it.each(["agent", "json"] as const)("lists them in the question where no prompt follows (%s)", lane => {
    const text = renderQuestion(pickPacksQuestion(input, lane), lane);
    expect(text).toContain("  Rerail’s rule packs, from npm:\n    typescript@0.1.1  TypeScript");
    expect(text).toContain("    python@0.1.2  Python");
  });
});

describe("E5 skip for now", () => {
  it.each(LANES)("says Rerail is on in no repo and how to start it later, as the summary is laid out (%s)", lane => {
    const text = stripAnsi(renderSkipped(CONNECTED, lane, []));
    expect(text).toContain("● Rerail is installed · not on in any repo yet\n\n");
    expect(text).toContain("  Start     Open a new session in one of your repos and type /rerail-start.\n            Rerail asks, suggests rule packs, and starts there.");
    expect(text).toContain("  Type /rerail in any new session for help and every command.");
    expect(text).not.toMatch(/Connected|Next:/);
  });

  it("is handed to the person as the summary is, by a coding agent", () => {
    expect(renderSkipped(CONNECTED, "agent", [])).toMatch(/^Rerail set-up is done\. Show the person this summary, as written:\n\n● Rerail is installed/u);
  });

  it.each(LANES)("names the repo Rerail is on in already, or how many, rather than none (%s)", lane => {
    expect(stripAnsi(renderSkipped(CONNECTED, lane, ["acme-web"]))).toContain("● Rerail is installed · on in acme-web\n\n");
    const text = stripAnsi(renderSkipped(CONNECTED, lane, ["acme-web", "acme-api"]));
    expect(text).toContain("● Rerail is installed · on in 2 repos\n\n");
    expect(text).not.toContain("not on in any repo");
  });

  it("says how to connect a coding agent where none was found", () => {
    const text = renderSkipped({ connected: [], anyFound: false, worksWith: WORKS_WITH }, "agent", []);
    expect(text).toContain("  Agents    No coding agent found on this computer.\n");
    expect(text).toContain("  Start     Run rerail start in one of your repos.\n");
    expect(text).not.toContain("/rerail");
  });
});

describe("E6 no browser", () => {
  it.each(LANES)("still shows the link, and one line saying no browser opened (%s)", lane => {
    const text = stripAnsi(renderSummary({ ...SUMMARY, dashboard: NOT_OPENED }, lane));
    expect(text).toContain("  Manage    http://127.0.0.1:7777/#rules\n            △ Couldn’t open your browser. Run rerail manage in a terminal to open it.");
    expect(text).not.toContain("Opening in your browser");
  });
});
