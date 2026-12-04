import { createHash } from "node:crypto";
import { setFlagsFromString } from "node:v8";
import { runInThisContext } from "node:vm";
import { describe, expect, it } from "vitest";
import { containsSecret, MAX_SCRUB_CHARS, scrubSecrets, scrubValue } from "../../src/engine/secret-scrub.js";

const hash = (secret: string): string => createHash("sha256").update(secret).digest("hex").slice(0, 6);
/**
 * A fake secret assembled from parts, so the literal never sits whole in this file: secret scanners (GitHub push
 * protection) refuse a push that holds anything shaped like a real key, fake or not.
 */
const fake = (...parts: string[]): string => parts.join("");
const AWS_ID = fake("AKIA", "Z3MPLE7Q2XK4RT6W");
const AWS_STS_ID = fake("ASIA", "Y7Q2XK4RT6WZ3MPL");
const AWS_SECRET = fake("wJalrXUtnFEMI", "/K7MDENG", "/bPxRfiCYzQ8xLp2Vt9");
const GITHUB_PAT_CLASSIC = fake("ghp_", "1A2b3C4d5E6f7G8h9I0jKlMnOpQrStUvWxYz");
const GITHUB_OAUTH = fake("gho_", "Zy9Xw8Vu7Ts6Rq5Po4Nm3Lk2Ji1Hg0FeDcBa");
const GITHUB_PAT = fake("github_pat_", "11ABCDE2F0aBcDeFgHiJkL_mNoPqRsTuVwXyZ0123456789");
const GITLAB = fake("glpat", "-x7Kq2mZ9vL4pR8tN1wB6");
const SLACK = fake("xoxb", "-2048-4096-Zq8Lm2Vx9Rt");
const STRIPE = fake("sk_live", "_4eC39HqLyjWDarjtT1zdp7dc");
const STRIPE_RESTRICTED = fake("rk_live", "_51Hx2mZ9vL4pR8tN1wB6Kq");
const GOOGLE = fake("AIza", "SyD4x7Kq2mZ9vL4pR8tN1wB6cJ5dS0gYa-_");
const OPENAI_PROJECT = fake("sk-", "proj-Q7f2LmZ9xV4pR8tK1wN6bH3cJ5dS0gYa");
const OPENAI = fake("sk-", "T3Blbk", "FJ9xV4pR8tK1wN6bH3cJ5dS0gYaQ7f2LmZ");
const ANTHROPIC = fake("sk-ant-", "api03-Zq8Lm2Vx9Rt4Kp7Wn1");
const NPM = fake("npm_", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
const PYPI = fake("pypi-", "AgEIcHlwaS5vcmcCJGE4ZjM2ZTJiLWI1ZDMtNGY3Ny1hMjQxLWQ2YzFmMmE5YjQ0NwACKlsz");

/** Each recognized format: the text around it, and the secret the marker stands for. */
const PATTERN_SECRETS: ReadonlyArray<{ kind: string; text: string; secret: string }> = [
  { kind: "aws-access-key", text: `aws_access_key_id = ${AWS_ID}`, secret: AWS_ID },
  { kind: "aws-access-key", text: `export AWS_ACCESS_KEY_ID=${AWS_STS_ID}`, secret: AWS_STS_ID },
  { kind: "aws-secret-key", text: `aws_secret_access_key = ${AWS_SECRET}`, secret: AWS_SECRET },
  { kind: "github-token", text: `token ${GITHUB_PAT_CLASSIC}`, secret: GITHUB_PAT_CLASSIC },
  { kind: "github-token", text: GITHUB_OAUTH, secret: GITHUB_OAUTH },
  { kind: "github-token", text: `GH_TOKEN=${GITHUB_PAT}`, secret: GITHUB_PAT },
  { kind: "gitlab-token", text: GITLAB, secret: GITLAB },
  { kind: "slack-token", text: `SLACK=${SLACK}`, secret: SLACK },
  { kind: "stripe-key", text: `stripe.api_key = ${STRIPE}`, secret: STRIPE },
  { kind: "stripe-key", text: STRIPE_RESTRICTED, secret: STRIPE_RESTRICTED },
  { kind: "google-api-key", text: `key=${GOOGLE}`, secret: GOOGLE },
  { kind: "openai-key", text: `OPENAI=${OPENAI_PROJECT}`, secret: OPENAI_PROJECT },
  { kind: "openai-key", text: OPENAI, secret: OPENAI },
  { kind: "anthropic-key", text: `x-api-key: ${ANTHROPIC}`, secret: ANTHROPIC },
  { kind: "npm-token", text: `//registry.npmjs.org/:_authToken=${NPM}`, secret: NPM },
  { kind: "pypi-token", text: `password = ${PYPI}`, secret: PYPI },
  {
    kind: "private-key",
    text: "-----BEGIN RSA PRIVATE KEY-----\nProc-Type: 4,ENCRYPTED\nMIIEpAIBAAKCAQEA7x9Kq2mZ\nvL4pR8tN1wB6==\n-----END RSA PRIVATE KEY-----\nnext line",
    secret: "-----BEGIN RSA PRIVATE KEY-----\nProc-Type: 4,ENCRYPTED\nMIIEpAIBAAKCAQEA7x9Kq2mZ\nvL4pR8tN1wB6==\n-----END RSA PRIVATE KEY-----",
  },
  {
    kind: "jwt",
    text: "Cookie: session=eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U",
    secret: "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U",
  },
  { kind: "authorization", text: "Authorization: Bearer 9f2c7Kq2mZ9vL4pR8tN1wB6x", secret: "9f2c7Kq2mZ9vL4pR8tN1wB6x" },
  { kind: "authorization", text: `Authorization: Basic ${Buffer.from("deploy:Zq8Lm2Vx9Rt").toString("base64")}`, secret: Buffer.from("deploy:Zq8Lm2Vx9Rt").toString("base64") },
];

setFlagsFromString("--allow-natives-syntax");
/**
 * A copy of an expression whose search fails once it has backtracked `limit` times. V8 counts every backtrack of a
 * search, and a test reads that count only through this intrinsic; a count, unlike a time, does not move with load.
 */
const withBacktrackLimit = runInThisContext("(source, flags, limit) => %NewRegExpWithBacktrackLimit(source, flags, limit)") as
  (source: string, flags: string, limit: number) => RegExp;
/** The backtracks a search may make for each character it moves past. */
const BACKTRACKS_PER_CHARACTER = 16;
/** The backtracks any one search may make beyond that: its tries at the place it stops. */
const BACKTRACKS_PER_SEARCH = 256;
/** The characters the scrubber's own loops may read for each character of the text. */
const LOOP_READS_PER_CHARACTER = 4;

/** One search the scrubber makes: an expression's `exec` (which `replace` and `test` call too), or an `indexOf`. */
type ScrubSearch =
  | { kind: "exec"; expression: RegExp; subject: string; found: RegExpExecArray | null }
  | { kind: "indexOf"; subject: string; target: string; position: number; found: number };

/**
 * Runs scrubSecrets over `text` and gives `seen` each search it makes, with what that search found. The two methods
 * are put back when the scrub ends, however it ends.
 */
function scrubWatchingSearches(text: string, seen: (search: ScrubSearch) => void): void {
  const exec = RegExp.prototype.exec;
  const indexOf = String.prototype.indexOf;
  RegExp.prototype.exec = function (this: RegExp, subject: string) {
    const found = exec.call(this, subject);
    seen({ kind: "exec", expression: this, subject, found });
    return found;
  };
  String.prototype.indexOf = function (this: string, target: string, position = 0) {
    const found = indexOf.call(this, target, position);
    seen({ kind: "indexOf", subject: this, target, position, found });
    return found;
  };
  try {
    scrubSecrets(text);
  } finally {
    RegExp.prototype.exec = exec;
    String.prototype.indexOf = indexOf;
  }
}

/**
 * Each expression scrubSecrets runs over `text` itself, not over a match or a key. `text` must be one no rule redacts,
 * so that every rule reads that same string: a redaction gives the rules after it a new one.
 */
function expressionsOver(text: string): RegExp[] {
  const expressions = new Set<RegExp>();
  scrubWatchingSearches(text, search => {
    if (search.kind === "exec" && search.subject === text) expressions.add(search.expression);
  });
  return [...expressions];
}

/**
 * Each string each of `expressions` searches while scrubSecrets scrubs `text`. A redaction gives the rules after it the
 * redacted text, so a rule may search a string other than `text`.
 */
function subjectsOver(expressions: readonly RegExp[], text: string): Array<{ expression: RegExp; subject: string }> {
  const subjects = new Map(expressions.map(expression => [expression, new Set<string>()]));
  scrubWatchingSearches(text, search => {
    if (search.kind === "exec") subjects.get(search.expression)?.add(search.subject);
  });
  return [...subjects].flatMap(([expression, seen]) => [...seen].map(subject => ({ expression, subject })));
}

/**
 * The first repetition of `source` with no upper bound (`*`, `+` or `{n,}`), or undefined when each has one. V8 does
 * not count every step of such a repetition: a look-ahead of one class with no bound kept about one backtrack a
 * character while its search scanned to the end of the text from every start, so it could fit any budget.
 */
function unboundedRepetition(source: string): string | undefined {
  // An escaped character and a character class repeat nothing: each becomes one plain character first.
  const outsideClasses = source.replace(/\\.|\[(?:\\.|[^\]\\])*\]/g, "_");
  return /[*+]|\{\d+,\}/.exec(outsideClasses)?.[0];
}

type BudgetedSearch = (from: number, characters: number) => RegExpExecArray | null;

/**
 * A search of `text` from a place with a twin of `expression` that may backtrack BACKTRACKS_PER_CHARACTER times for
 * each of `characters`, plus BACKTRACKS_PER_SEARCH. The twin also matches at the end of the text, so a search past the
 * last match ends in a match too and comes back null only when its backtrack limit cuts it.
 */
function budgetedSearch(expression: RegExp, text: string): BudgetedSearch {
  const source = `(?:${expression.source})|(?![\\s\\S])`;
  const flags = `${expression.flags.replace(/[gy]/g, "")}g`;
  const twins = new Map<number, RegExp>();
  return (from, characters) => {
    const limit = BACKTRACKS_PER_CHARACTER * characters + BACKTRACKS_PER_SEARCH;
    let twin = twins.get(limit);
    if (twin === undefined) {
      twin = withBacktrackLimit(source, flags, limit);
      twins.set(limit, twin);
    }
    twin.lastIndex = from;
    return twin.exec(text);
  };
}

/**
 * Where the search after the one from `from` starts, or undefined when that one backtracks more than its budget. It
 * first gets the budget of the whole text, so a rule that would scan for hours stops there; the match it finds is
 * then held to the budget of the characters it moved past.
 */
function nextSearch(search: BudgetedSearch, from: number, length: number): number | undefined {
  const found = search(from, length);
  if (found === null) return undefined;
  const moved = found.index + found[0].length - from;
  if (moved < length && search(from, moved) === null) return undefined;
  return found.index + Math.max(found[0].length, 1);
}

/**
 * Where the first search of `expression` over `text` starts that backtracks more than its budget, searching from each
 * match to the next as the scrubber does (once, from the start, for an expression with no global flag); undefined when
 * none does.
 */
function searchOverBudget(expression: RegExp, text: string): number | undefined {
  const search = budgetedSearch(expression, text);
  for (let from = 0; from <= text.length;) {
    const next = nextSearch(search, from, text.length);
    if (next === undefined) return from;
    if (!expression.global) return undefined;
    from = next;
  }
  return undefined;
}

/**
 * The characters one search of the scrubber's own loops reads: an `indexOf` from where it starts to the end of what it
 * finds, or of the text; a sticky expression its match; any other search nothing.
 */
function charactersRead(search: ScrubSearch): number {
  if (search.kind === "indexOf") return (search.found === -1 ? search.subject.length : search.found + search.target.length) - search.position;
  return search.expression.sticky && search.found !== null ? search.found[0].length : 0;
}

/** The characters the scrubber's own loops read while it scrubs `text`. */
function loopReads(text: string): number {
  let read = 0;
  scrubWatchingSearches(text, search => {
    read += charactersRead(search);
  });
  return read;
}

describe("scrubSecrets", () => {
  it.each(PATTERN_SECRETS)("redacts a $kind with a marker that names it and hashes it, and keeps nothing of it", ({ kind, text, secret }) => {
    const scrubbed = scrubSecrets(text);
    expect(scrubbed).toContain(`[redacted:${kind}:${hash(secret)}]`);
    expect(scrubbed).not.toContain(secret);
    // No prefix of the secret survives beside the marker.
    expect(scrubbed).not.toContain(secret.slice(0, 8));
    expect(scrubSecrets(scrubbed)).toBe(scrubbed);
  });

  it("gives one secret the same marker wherever it appears, and another secret another", () => {
    const first = GITHUB_PAT_CLASSIC;
    const second = fake("ghp_", "9Z8y7X6w5V4u3T2s1R0qPoNmLkJiHgFeDcBa");
    const once = scrubSecrets(`a ${first}`);
    expect(scrubSecrets(`b ${first} c`)).toContain(once.slice(2));
    expect(scrubSecrets(second)).not.toBe(once.slice(2));
  });

  it("redacts only the password of a URL, never a placeholder there", () => {
    expect(scrubSecrets("DATABASE_URL=postgres://app:Zq8Lm2Vx9Rt4@db.internal:5432/app"))
      .toBe(`DATABASE_URL=postgres://app:[redacted:url-password:${hash("Zq8Lm2Vx9Rt4")}]@db.internal:5432/app`);
    expect(scrubSecrets("postgres://app:${DB_PASSWORD}@db/app")).toBe("postgres://app:${DB_PASSWORD}@db/app");
    expect(scrubSecrets("git clone git@github.com:acme/app.git && open https://github.com/acme/app")).toBe(
      "git clone git@github.com:acme/app.git && open https://github.com/acme/app",
    );
  });

  it("redacts a cut-off private key as far as its base64 runs", () => {
    const scrubbed = scrubSecrets("-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAABG5vbmU (output truncated)");
    expect(scrubbed).toMatch(/^\[redacted:private-key:[0-9a-f]{6}\]\(output truncated\)$/u);
  });

  it("ends a cut-off private key before an escaped quote, so JSON text still parses, and takes a backslash of its own", () => {
    // JSON text escapes each quote and backslash of a value: a block cut off right before a quote is followed by `\"`,
    // whose backslash is the quote's; a block that ends in a backslash is followed by `\\"`, both backslashes its own.
    const block = "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0B\nZq8Lm2Vx9Rt4Kp7Wn1Xc5Ty3";
    for (const [value, secret] of [
      [{ command: `printf '%s\\n' "${block}" > key.pem`, description: "Write the key" }, block],
      [{ content: `export const key = "${block.replaceAll("\n", "\\n")}";\n` }, block.replaceAll("\n", "\\n")],
      [{ note: `${block}\\` }, `${block}\\`],
    ] as const) {
      const text = JSON.stringify(value);
      const secretText = JSON.stringify(secret).slice(1, -1);
      const scrubbed = scrubSecrets(text);
      expect(scrubbed, text).toBe(text.replace(secretText, `[redacted:private-key:${hash(secretText)}]`));
      expect(() => JSON.parse(scrubbed) as unknown, text).not.toThrow();
    }
    // A text cut off right after a backslash still ends in the block.
    expect(scrubSecrets(`${block}\\`)).toBe(`[redacted:private-key:${hash(`${block}\\`)}]`);
  });

  it("redacts a value assigned to a secret-like key without a hash, in every assignment form", () => {
    for (const [text, expected] of [
      ["DB_PASSWORD=Tr0ub4dor&3xyzQ", "DB_PASSWORD=[redacted:password]"],
      ["password: mysecretpassword", "password: [redacted:password]"],
      ['"client_secret": "a8Kz2mQ9vLp4Rt7X"', '"client_secret": "[redacted:secret]"'],
      ["api_key = 'Zx9qL2mK8vP4rT7w'", "api_key = '[redacted:api-key]'"],
      ["  authToken: Zx9qL2mK8vP4rT7wQ", "  authToken: [redacted:token]"],
      ["$config = ['db_pwd' => 'hunter2Hunter9!'];", "$config = ['db_pwd' => '[redacted:password]'];"],
    ] as const) expect(scrubSecrets(text), text).toBe(expected);
  });

  it("leaves placeholders, short or repetitive values and code under a secret-like key", () => {
    for (const text of [
      "password: changeme_please",
      "password = ${PASSWORD}",
      "token: <your-token-here>",
      "secret: ************",
      "API_KEY=xxxxxxxxxxxxxxxx",
      "password=hunter2",
      "password=aaaaaaaaaaaaaaaa",
      "token: process.env.GITHUB_TOKEN_VALUE",
      "apiKey: config.get('apiKey')",
      "password: z.string().min(12)",
      "token: string;",
      "def login(password: Optional[str] = None):",
    ]) expect(scrubSecrets(text), text).toBe(text);
  });

  it("leaves identifiers, interpolations and filesystem paths under a secret-like key", () => {
    for (const text of [
      "PWD=/Users/me/code/rerail/review-pr-368",
      "OLDPWD=/Users/me/code/rerail",
      "const token = getAuthTokenFromHeader;",
      "auth: authMiddlewareFactory",
      "secret: kubernetes-secret-name",
      "auth_token: oauth2ClientFactory",
      "client_secret: MY_CLIENT_SECRET_NAME",
      "token = $(cat ~/.config/rerail/token)",
      "token_path: ~/.config/rerail/token",
    ]) expect(scrubSecrets(text), text).toBe(text);
  });

  it("still redacts a generated value: one with a `$` inside, one shaped like no identifier, one beside a word", () => {
    for (const [text, expected] of [
      ["DB_PASSWORD=Zk9$xQ2mP7vLw8s", "DB_PASSWORD=[redacted:password]"],
      ["API_TOKEN=Zk9xQ2mP7vLw8s", "API_TOKEN=[redacted:token]"],
      ["API_TOKEN=ZkxQmPvLwsTrBn", "API_TOKEN=[redacted:token]"],
      ["API_TOKEN=AB12CD34EF56GH", "API_TOKEN=[redacted:token]"],
      ["SECRET_KEY=hjkqwertpoiuzxmnbv", "SECRET_KEY=[redacted:secret]"],
      ["Server=db;Uid=sa;Pwd=Zk9xQ2mP7vLw8s;", "Server=db;Uid=sa;Pwd=[redacted:password];"],
      ["auth: Bearer-Zk9xQ2mP7vLw8s", "auth: [redacted:auth]"],
    ] as const) expect(scrubSecrets(text), text).toBe(expected);
  });

  it("redacts a value in escaped quotes, as JSON text holds a command or a JSON file, and keeps the text JSON", () => {
    // A tool call's input kept as text, and a JSON file read as text, escape each double quote they hold.
    for (const [value, expected] of [
      [
        { command: 'PGPASSWORD="Zk9xQ2mP7vLw8s" psql -h localhost -c "select 1"' },
        { command: 'PGPASSWORD="[redacted:password]" psql -h localhost -c "select 1"' },
      ],
      [{ content: '{"password": "Zk9xQ2mP7vLw8s"}' }, { content: '{"password": "[redacted:password]"}' }],
      [{ command: 'PGPASSWORD="hunter2" psql; TOKEN="${GH_TOKEN}" gh' }, { command: 'PGPASSWORD="hunter2" psql; TOKEN="${GH_TOKEN}" gh' }],
    ] as const) expect(scrubSecrets(JSON.stringify(value)), JSON.stringify(value)).toBe(JSON.stringify(expected));
  });

  it("redacts a secret inside a quoted value it keeps, as one running from a key's closing quote to the next string", () => {
    // `"token:"` ends in a key, so its closing quote opens a value that runs to `"x"`: another rule's marker or a
    // placeholder word in it keeps that value, and the password after them is redacted as it is outside quotes.
    const token = `[redacted:github-token:${hash(GITHUB_PAT_CLASSIC)}]`;
    for (const [command, expected] of [
      [`grep "token:" .env && GITHUB_TOKEN=${GITHUB_PAT_CLASSIC} DB_PASSWORD=Zk9xQ2mP7vLw8s ./run "x"`, `grep "token:" .env && GITHUB_TOKEN=${token} DB_PASSWORD=[redacted:password] ./run "x"`],
      [`grep "token:" .env && echo changeme && DB_PASSWORD=Zk9xQ2mP7vLw8s ./run "x"`, `grep "token:" .env && echo changeme && DB_PASSWORD=[redacted:password] ./run "x"`],
    ] as const) {
      expect(scrubSecrets(JSON.stringify({ command })), command).toBe(JSON.stringify({ command: expected }));
      expect(scrubSecrets(command), command).toBe(expected);
      expect(scrubSecrets(command.replaceAll('"', "'")), command).toBe(expected.replaceAll('"', "'"));
    }
  });

  it("ends a bare value before an escaped quote, so JSON text still parses, and keeps any other backslash in it", () => {
    const text = JSON.stringify({ command: 'echo "TOKEN=Zk9xQ2mP7vLw8s"' });
    expect(JSON.parse(scrubSecrets(text))).toEqual({ command: 'echo "TOKEN=[redacted:token]"' });
    // A value ending in a backslash is followed by `\\"` in JSON text: both backslashes are the value's.
    const backslash = JSON.stringify({ command: "TOKEN=Zk9xQ2mP7vLw8s\\" });
    expect(JSON.parse(scrubSecrets(backslash))).toEqual({ command: "TOKEN=[redacted:token]" });
    expect(scrubSecrets("DB_PASSWORD=Zk9x\\Q2mP7vLw8s")).toBe("DB_PASSWORD=[redacted:password]");
  });

  it("never redacts hashes, UUIDs, integrity strings or data URIs, even under a secret-like key", () => {
    for (const text of [
      'token = "a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"',
      "secret: 9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
      "session_token: 3f2b8c1e-4d5a-4b6c-8e7f-9a0b1c2d3e4f",
      'auth: "sha512-RdJUflcE3cUzKiMqQgsCu06FPu9UdIJO0beYbPhHN4k6apgJtifcoCtT9bcxOpYBtpD2kCM6Sbzg4CausW/PKQ=="',
      'token: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="',
    ]) expect(scrubSecrets(text), text).toBe(text);
  });

  it("leaves a lockfile, a git log and minified code as they are", () => {
    const packageLock = JSON.stringify({
      name: "app",
      lockfileVersion: 3,
      packages: {
        "node_modules/js-tokens": {
          version: "4.0.0",
          resolved: "https://registry.npmjs.org/js-tokens/-/js-tokens-4.0.0.tgz",
          integrity: "sha512-RdJUflcE3cUzKiMqQgsCu06FPu9UdIJO0beYbPhHN4k6apgJtifcoCtT9bcxOpYBtpD2kCM6Sbzg4CausW/PKQ==",
        },
        "node_modules/@octokit/auth-token": {
          version: "4.0.0",
          resolved: "https://registry.npmjs.org/@octokit/auth-token/-/auth-token-4.0.0.tgz",
          integrity: "sha512-tY/msAuJo6ARbK6SPIxZrPBms3xPbfwBrulZe0Wtr/DIY9lje2HeV1uoebShn6mx7SjCHif6EjMvoREj+gZ+SA==",
          engines: { node: ">= 18" },
        },
      },
    }, null, 2);
    const pnpmLock = [
      "packages:",
      "  /@octokit/auth-token@4.0.0:",
      "    resolution: {integrity: sha512-tY/msAuJo6ARbK6SPIxZrPBms3xPbfwBrulZe0Wtr/DIY9lje2HeV1uoebShn6mx7SjCHif6EjMvoREj+gZ+SA==}",
      "    engines: {node: '>= 18'}",
      "  /jsonwebtoken@9.0.2:",
      "    resolution: {integrity: sha512-PRp66vJ865SSqOlgqS8hujT5U4AOgMfhrwYIuIhfKaoQmfQnkYa/jl7sdd+L/iDENbBoB5O05hWhSlPRZE5saQ==}",
    ].join("\n");
    const yarnLock = [
      '"@auth/core@0.18.0":',
      '  version "0.18.0"',
      '  resolved "https://registry.yarnpkg.com/@auth/core/-/core-0.18.0.tgz#4f4ba8b4d5a3cbe85c8fa3b3d1d9e9f2a0b2c8d1"',
      "  integrity sha512-QnGLtZp1Dcjx0hYmxfBnHq5zBShbKLbK4Ej3KJ3gQ2k7aOBJiZ9i8dL2eZVJGk7ZgQ6t5yIPw8q7x4XlYmQhTQ==",
    ].join("\n");
    const gitLog = [
      "commit 3b18e512dba79e4c8300dd08aeb37f8e728b8dad",
      "Merge: 1a2b3c4 5d6e7f8",
      "Author: Jane Doe <jane@example.com>",
      "Date:   Mon Oct 27 10:00:00 2026 +0000",
      "",
      "    Rotate auth token handling; rename password field",
      "",
      "    Change-Id: I8473b95934b5732ac55d26311a706c9c2bde9940",
      "    Signed-off-by: Jane Doe <jane@example.com>",
    ].join("\n");
    const minified = 'function n(e){var t=e.token,r=e.password||"",o={apiKey:n.apiKey||"",secret:t,auth:function(e){return e.authToken}};'
      + 'return fetch(u,{headers:{Authorization:"Bearer "+t}})}var a="0123456789abcdef0123456789abcdef",i=crypto.randomUUID(),'
      + "s={accessKeyId:c.accessKeyId,secretAccessKey:c.secretAccessKey,sessionToken:c.sessionToken};";
    for (const text of [packageLock, pnpmLock, yarnLock, gitLog, minified, "Bearer authentication is described in RFC 6750"]) {
      expect(scrubSecrets(text)).toBe(text);
    }
  });

  it("replaces a string too long to scan whole, and redacts many unterminated key headers", () => {
    expect(scrubSecrets("a".repeat(MAX_SCRUB_CHARS + 1))).toBe("[redacted:unscanned]");
    expect(scrubSecrets("-----BEGIN RSA PRIVATE KEY-----!".repeat(100_000))).not.toContain("-----BEGIN");
  });

  // Each run starts a candidate match every few characters; none may make the scrubber's work grow faster than the
  // text. The work is counted, not timed, so a busy runner cannot fail the case. Each expression scrubSecrets runs over
  // the text searches again each string it searched while the scrubber scrubbed a megabyte of the run (the run as the
  // rules before it redacted it), from each match to the next as the scrubber does, and each search may make
  // BACKTRACKS_PER_CHARACTER backtracks for each character it moves past, where the rules make a few. A JWT
  // rule that started after `\b` would scan up to 4096 characters again from each `eyJ` of `eyJ-eyJ-...` and make
  // hundreds, and its search stops at the limit. A repetition with no bound fails the case before any search, since V8
  // does not count all of its work. The scrubber's own loop over private key headers is held to
  // LOOP_READS_PER_CHARACTER characters read for each character of the text.
  it.each([
    "eyJ-", ".eyJ", `eyJ${"a".repeat(10)}.`, ` eyJ${"a".repeat(5000)}`, "sk-", ` sk-${"a".repeat(300)}`, "AIza-",
    `-sk_live_${"a".repeat(300)}_`, "glpat-", "xoxb-", "pypi-", "a.a.a.a.a.a.a.a.a.a://u:", `a://${"a".repeat(255)}:${"a".repeat(255)} `,
    "Bearer ", "token=", "aws_secret_access_key=", "-----END PRIVATE KEY-----", "-----BEGIN RSA PRIVATE KEY-----!",
    `token=\\"${"a".repeat(600)} `, '\\"token\\":\\"',
    // JSON inside a string kept as JSON text, escaped values, a key's last word, any `Authorization` scheme, a Slack
    // webhook route with no path and PGP key headers.
    '\\\\\\"password\\\\\\":\\\\\\"', 'password="a\\n', 'token=\\"a\\\\n', "AUTH_TOKEN_", "Authorization: ", "Authorization: Token ",
    "hooks.slack.com/services/", "-----BEGIN PGP PRIVATE KEY BLOCK-----!",
    // Key headers before an END line 32 KiB on, past the 20,000 characters a block may span: the loop finds that line
    // once, and each header too far from it for one block reuses it.
    `-----END RSA PRIVATE KEY-----${"-----BEGIN RSA PRIVATE KEY-----!".repeat(1024)}`,
  ].map(unit => ({ unit, shown: JSON.stringify(unit.length > 24 ? `${unit.slice(0, 24)}...` : unit) })))("scrubs a megabyte of $shown repeated in linear time", ({ unit }) => {
    const text = (size: number): string => unit.repeat(Math.ceil(size / unit.length)).slice(0, size);
    const whole = text(1024 * 1024);
    // Every rule runs over a text that holds an anchor, and `eyJ` after a dot is one no rule redacts. A sticky
    // expression tries one place, which the scrubber's loop gives it: loopReads counts what it reads.
    const sample = ".eyJ".repeat(16 * 1024);
    expect(scrubSecrets(sample)).toBe(sample);
    const searches = expressionsOver(sample).filter(expression => !expression.sticky);
    expect(searches.length).toBeGreaterThan(10);
    const unbounded = searches.map(expression => ({ expression: String(expression), repetition: unboundedRepetition(expression.source) }));
    expect(unbounded.filter(({ repetition }) => repetition !== undefined)).toEqual([]);
    const overBudget = subjectsOver(searches, whole)
      .map(({ expression, subject }) => ({ expression: String(expression), from: searchOverBudget(expression, subject) }));
    expect(overBudget.filter(({ from }) => from !== undefined)).toEqual([]);
    expect(loopReads(whole)).toBeLessThanOrEqual(LOOP_READS_PER_CHARACTER * whole.length);
  });

  it("finds a search over its backtrack budget, and a repetition with no bound", () => {
    // The JWT rule started after `\b`: it scans up to 4096 characters again from each `eyJ`.
    const rescanning = /\beyJ[A-Za-z0-9_-]{8,4096}\.eyJ[A-Za-z0-9_-]{8,8192}\.[A-Za-z0-9_-]{10,4096}/g;
    expect(searchOverBudget(rescanning, "eyJ-".repeat(16 * 1024))).toBe(0);
    expect(unboundedRepetition("a{2,}")).toBe("{2,}");
  });

  it("tells whether text holds a secret", () => {
    expect(containsSecret(`API_KEY = "${OPENAI_PROJECT}"`)).toBe(true);
    expect(containsSecret("const answer = 42;")).toBe(false);
  });
});

describe("scrubValue", () => {
  it("scrubs every string of a payload, judging a string under a secret-like key as an assignment", () => {
    const payload = {
      kind: "call",
      input: { command: "curl -H 'Authorization: Bearer 9f2c7Kq2mZ9vL4pR8tN1wB6x' https://api", env: { API_TOKEN: "Zx9qL2mK8vP4rT7wQ" } },
      outputs: ["ok", GITLAB],
      count: 3,
    };
    expect(scrubValue(payload)).toEqual({
      kind: "call",
      input: {
        command: `curl -H 'Authorization: Bearer [redacted:authorization:${hash("9f2c7Kq2mZ9vL4pR8tN1wB6x")}]' https://api`,
        env: { API_TOKEN: "[redacted:token]" },
      },
      outputs: ["ok", `[redacted:gitlab-token:${hash(GITLAB)}]`],
      count: 3,
    });
    expect(payload.outputs[1]).toBe(GITLAB);
  });

  it("returns a payload without secrets as it is, cycles included, and keeps a scrubbed copy's cycles", () => {
    const clean: Record<string, unknown> = { text: "hello", count: 7n, env: { PWD: "/Users/me/code/rerail/review-pr-368" } };
    clean.self = clean;
    expect(scrubValue(clean)).toBe(clean);
    const leaky: Record<string, unknown> = { text: GITHUB_PAT_CLASSIC };
    leaky.self = leaky;
    const scrubbed = scrubValue(leaky);
    expect(scrubbed.self).toBe(scrubbed);
    expect(scrubbed.text).toMatch(/^\[redacted:github-token:/u);
  });

  it("scrubs an object's and a map's keys as it scrubs strings, keeping the value under each key", () => {
    const payload = { input: { grants: { [GITHUB_PAT_CLASSIC]: "read", admin: "write" } }, scopes: new Map([[GITLAB, ["api"]]]) };
    expect(scrubValue(payload)).toEqual({
      input: { grants: { [`[redacted:github-token:${hash(GITHUB_PAT_CLASSIC)}]`]: "read", admin: "write" } },
      scopes: new Map([[`[redacted:gitlab-token:${hash(GITLAB)}]`, ["api"]]]),
    });
    expect(Object.keys(payload.input.grants)).toEqual([GITHUB_PAT_CLASSIC, "admin"]);
    const clean = { grants: { read: "all" }, scopes: new Map([["api", 1]]) };
    expect(scrubValue(clean)).toBe(clean);
  });

  it("keeps an own __proto__ key a key", () => {
    const parsed = JSON.parse(`{"__proto__": {"note": "${GITHUB_PAT_CLASSIC}"}}`) as Record<string, unknown>;
    const scrubbed = scrubValue(parsed);
    expect(Object.getPrototypeOf(scrubbed)).toBe(Object.prototype);
    expect(JSON.stringify(scrubbed)).toContain("[redacted:github-token:");
  });
});
