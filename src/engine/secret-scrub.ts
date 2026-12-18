import { createRequire } from "node:module";

const scrubCryptoRequire = createRequire(import.meta.url);
let scrubCryptoModule: typeof import("node:crypto") | undefined;
function scrubCrypto(): typeof import("node:crypto") {
  return (scrubCryptoModule ??= scrubCryptoRequire("node:crypto") as typeof import("node:crypto"));
}

/**
 * Redacts secrets from text Rerail writes to disk: stored session events, session ledgers, steers held for a later
 * hook, audit findings and the daemon log. It is applied where text is written, never where it is matched: rules and
 * steers keep reading the original in memory.
 *
 * Two kinds of rule, run in this order over a string:
 * - Pattern rules for formats a secret is recognizable by on its own (provider token prefixes, Slack webhook URLs,
 *   PEM and PGP private keys, JWTs, the password of a URL, an `Authorization` credential under any scheme). Each
 *   becomes `[redacted:<kind>:<hash>]`, `<hash>` the first 6 hex digits of the secret's SHA-256, so two mentions of
 *   the same secret stay recognizably equal.
 * - The keyed rule: a value assigned to a secret-like key (`password`, `token`, `api_key`, `client_secret`, ... as the
 *   key's last word or the one before it: `DB_PASSWORD`, `SECRET_KEY_BASE`, `AUTH_TOKEN_PROD`; in `key = value`,
 *   `key: value`, `"key": "value"`, env and YAML forms, and each in JSON text, where its double quotes are escaped once
 *   or, for JSON inside a quoted string, twice: `KEY=\"value\"`, `\"key\": \"value\"`, `\\\"key\\\":\\\"value\\\"`;
 *   a quoted value may hold backslash escapes such as `\n`) of at least {@link KEYED_MIN_LENGTH} characters and
 *   {@link KEYED_MIN_ENTROPY} bits of Shannon entropy per character, or of that many digits whatever their entropy,
 *   unless it is a placeholder (`changeme`, `xxx`, `${VAR}`, `<...>`, `***`) or a filesystem path (`PWD=/Users/...`).
 *   A bare value is also kept when it is code: a call, a member path such as `process.env.TOKEN`, an interpolation
 *   such as `$TOKEN` or `$(cat file)`, or an identifier made of words (`getAuthTokenFromHeader`,
 *   `kubernetes-secret-name`). It may be a low-entropy password, so it becomes `[redacted:<kind>]` with no hash a
 *   guess could be checked against.
 *
 * Never redacted, outside an `Authorization` header: 40 and 64 hex digit hashes, UUIDs,
 * `sha1-`/`sha256-`/`sha384-`/`sha512-` integrity strings and `data:` URIs. Nothing is redacted for its entropy alone,
 * outside a secret-like key.
 *
 * Cost: every expression is linear in the string: no nested quantifiers, every repetition bounded, each anchored on a
 * literal or a character class. A rule whose match can fail after a long scan (a JWT without its dots, an OpenAI key
 * without a digit) starts only where its token starts, not after a character of its own class, so no stretch of text
 * is scanned again from every prefix inside it; a string costs a fixed number of passes. A string with none of the
 * rules' anchor words skips them all after one pass. A string longer than {@link MAX_SCRUB_CHARS} is not scanned: it
 * is replaced whole by `[redacted:unscanned]`, failing closed. A marker matches no rule, so scrubbing is idempotent.
 */

/** The longest string scanned; a longer one is replaced whole (fail closed). */
export const MAX_SCRUB_CHARS = 8 * 1024 * 1024;
/** The shortest value the keyed rule redacts. */
const KEYED_MIN_LENGTH = 12;
/**
 * The least Shannon entropy, in bits per character, of a value the keyed rule redacts. Calibrated on short values: a
 * random 12-character password scores about 3.3–3.6 (the most 12 characters can score is log2(12) ≈ 3.58), a
 * dictionary password such as `mysecretpassword` 3.45, a repeated filler such as `aaaaaaaaaaaa` 0 and
 * `hunter2hunter2` 2.81. A secret-like key is evidence enough, so the bar only drops fillers and repetition.
 */
const KEYED_MIN_ENTROPY = 3.0;
/** Deeper structures are not walked: the value there is replaced (fail closed). */
const MAX_DEPTH = 256;
const MARKER = "[redacted:";

/**
 * The secret-like terms the keyed rule recognizes in a key name, as its last word (`DB_PASSWORD`, `authToken`) or the
 * one before it. A key may end in `key` after its term (`SECRET_KEY`), then in one more word set off by `_` or `-`
 * ({@link KEY_LAST_WORD}: `SECRET_KEY_BASE`, `AUTH_TOKEN_PROD`), unless that word names something about the secret
 * rather than the secret ({@link KEY_ROLE_WORD}: `NEXTAUTH_URL`, `token_uri`); a word joined in camelCase or with no
 * separator (`passwordField`, `tokenizer`) names something else.
 */
const KEY_TERMS = "password|passwd|pwd|secret|token|api[_-]?key|access[_-]?key|private[_-]?key|client[_-]?secret|auth";
/**
 * Not before a last word that names where a secret is used, what kind it is, what names it, how many there are or how
 * long it lasts: the value under such a key is that, not the secret. `id` right after `secret` is no such word: a
 * secret ID (`VAULT_SECRET_ID`, Vault's AppRole credential) is a secret, where an API key's or a token's ID is not.
 */
const KEY_ROLE_WORD = "(?!(?:url|uri|endpoint|host|type|name|path|file|dir|(?<!secret[_-])id|count|length|ttl|expiry|expires)s?(?![a-z0-9]))";
/** The word a key may end in after its secret-like term. */
const KEY_LAST_WORD = /[_-][a-z0-9]{1,24}$/i;
const SECRET_KEY_NAME = new RegExp(`(?:${KEY_TERMS})(?:[_-]?key)?(?:[_-]${KEY_ROLE_WORD}[a-z0-9]{1,24})?$`, "i");

/** One pass over a string decides whether any rule can apply: every rule needs one of these. */
const ANCHORS = new RegExp(
  `AKIA|ASIA|gh[pousr]_|github_pat_|glpat-|xox[abprs]-|_live_|AIza|sk-|npm_|pypi-|PRIVATE KEY|eyJ|://|hooks\\.slack\\.com|Bearer|Basic|${KEY_TERMS}`,
  "i",
);

type Replacer = (match: string, ...groups: Array<string | undefined>) => string;

interface PatternRule {
  readonly kind: string;
  readonly pattern: RegExp;
  /** The redacted form of a match; by default the whole match is the secret. */
  readonly replace?: (kind: string) => Replacer;
}

/** The marker for a pattern rule's match: its kind and the first 6 hex digits of the secret's SHA-256. */
function marker(kind: string, secret: string): string {
  return `${MARKER}${kind}:${scrubCrypto().createHash("sha256").update(secret).digest("hex").slice(0, 6)}]`;
}

const whole = (kind: string): Replacer => match => marker(kind, match);

/** Group 1 is kept, group 2 is the secret, the rest of the match follows it unchanged. */
const afterPrefix = (kind: string): Replacer => (match, prefix = "", secret = "") =>
  `${prefix}${marker(kind, secret)}${match.slice(prefix.length + secret.length)}`;

/** The most text one PEM private key block spans: an 8192-bit RSA key is about 6.5 KB. */
const MAX_PEM_CHARS = 20_000;
/** A PEM private key's armor line, or a PGP one's (`PRIVATE KEY BLOCK`), whose body is base64 as a PEM key's is. */
const PEM_BEGIN = /-----BEGIN[A-Z0-9 ]{0,40} PRIVATE KEY(?: BLOCK)?-----/g;
const PEM_END = /-----END[A-Z0-9 ]{0,40} PRIVATE KEY(?: BLOCK)?-----/y;
/**
 * What a PEM block cut off before its END line runs on with: base64, its headers, and escaped line breaks. A backslash
 * goes with the character after it, unless that is a quote, or alone when it ends the text: in JSON text a block cut
 * off right before a quote is followed by `\"`, whose backslash is the quote's, so the text stays JSON, while `\\"`
 * is an escaped backslash of the block before its string's closing quote.
 */
const PEM_BODY = /(?:[A-Za-z0-9+/=\s:,.-]|\\(?:[^"]|$)){0,20000}/y;

/**
 * Every PEM private key block, through its END line within {@link MAX_PEM_CHARS}, else (cut off) as far as its base64
 * runs. A scan rather than one expression: the next private key END line is found once and reused by every BEGIN
 * before it, and positions only move forward, so many BEGINs without an END cost one pass, not one per BEGIN.
 */
function redactPrivateKeys(text: string): string {
  let redacted = "";
  let copied = 0;
  /** The next private key END line at or after the current block's body, its end, or -1 when there is none. */
  let end = { at: -1, to: -1 };
  let searchFrom = 0;
  PEM_BEGIN.lastIndex = 0;
  for (let begin = PEM_BEGIN.exec(text); begin !== null; begin = PEM_BEGIN.exec(text)) {
    const bodyStart = begin.index + begin[0].length;
    if (end.at < bodyStart && searchFrom !== -1) {
      searchFrom = Math.max(searchFrom, bodyStart);
      end = { at: -1, to: -1 };
      for (let at = text.indexOf("-----END", searchFrom); at !== -1; at = text.indexOf("-----END", at + 1)) {
        PEM_END.lastIndex = at;
        if (PEM_END.test(text)) {
          end = { at, to: PEM_END.lastIndex };
          break;
        }
      }
      searchFrom = end.at === -1 ? -1 : end.at;
    }
    let blockEnd = end.at >= bodyStart && end.at - begin.index <= MAX_PEM_CHARS ? end.to : -1;
    if (blockEnd === -1) {
      PEM_BODY.lastIndex = bodyStart;
      PEM_BODY.test(text);
      blockEnd = PEM_BODY.lastIndex;
    }
    redacted += text.slice(copied, begin.index) + marker("private-key", text.slice(begin.index, blockEnd));
    copied = blockEnd;
    PEM_BEGIN.lastIndex = blockEnd;
  }
  return copied === 0 ? text : redacted + text.slice(copied);
}

/**
 * An `Authorization` header's value: its scheme when it names one (`Token`, `Bearer`, `ApiKey`, `AWS4-HMAC-SHA256`),
 * then its credential.
 */
const AUTHORIZATION_VALUE = String.raw`((?:[A-Za-z][A-Za-z0-9-]{0,31}[ \t]{1,8})?)([A-Za-z0-9._~+/-]{8,4096}={0,2})`;

/**
 * An `Authorization` header's credential, whatever its scheme. Group 1 (the header's name and separator) and group 2
 * (its scheme) are kept.
 */
const authorizationHeader = (kind: string): Replacer => (match, header = "", scheme = "", secret = "") =>
  (headerCredential(scheme, secret) ? `${header}${scheme}${marker(kind, secret)}` : match);

const PATTERN_RULES: readonly PatternRule[] = [
  { kind: "aws-access-key", pattern: /\b(?:AKIA|ASIA)[0-9A-Z]{16}\b/g },
  {
    kind: "aws-secret-key",
    pattern: /((?:aws_?secret_?access_?key|aws_?secret_?key|secret_?access_?key)["']?\s{0,8}(?:=>|:=|=|:)\s{0,8}["']?)([A-Za-z0-9/+]{40})(?![A-Za-z0-9/+])/gi,
    replace: afterPrefix,
  },
  { kind: "github-token", pattern: /\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{36,255}\b/g },
  { kind: "github-token", pattern: /\bgithub_pat_[A-Za-z0-9_]{22,255}\b/g },
  { kind: "gitlab-token", pattern: /\bglpat-[A-Za-z0-9_-]{20,255}/g },
  { kind: "slack-token", pattern: /\bxox[abprs]-[A-Za-z0-9-]{10,255}/g },
  // A Slack webhook or workflow URL: its path is the secret; the host and route stay readable.
  {
    kind: "slack-webhook",
    pattern: /(\bhooks\.slack\.com\/(?:services|workflows|triggers)\/)([A-Za-z0-9_/-]{8,256})/gi,
    replace: afterPrefix,
  },
  { kind: "stripe-key", pattern: /\b(?:sk|rk)_live_[A-Za-z0-9]{16,255}\b/g },
  // A token starts where no character of its class precedes it: after `-`, as `\b` allowed, every `AIza` in a run of
  // `AIza-AIza-...` would scan the next 35 characters.
  { kind: "google-api-key", pattern: /(?<![0-9A-Za-z_-])AIza[0-9A-Za-z_-]{35}(?![0-9A-Za-z_-])/g },
  { kind: "anthropic-key", pattern: /\bsk-ant-[A-Za-z0-9_-]{20,255}/g },
  // `sk-proj-`, `sk-svcacct-`, `sk-admin-` and the original `sk-` keys; a digit tells a key from a kebab-case name. The
  // digit look-ahead scans up to 255 characters, so a key starts only where no character of its class precedes it.
  { kind: "openai-key", pattern: /(?<![A-Za-z0-9_-])sk-(?!ant-)(?=[A-Za-z0-9_-]{0,255}\d)[A-Za-z0-9_-]{20,255}/g },
  { kind: "npm-token", pattern: /\bnpm_[A-Za-z0-9]{36}\b/g },
  { kind: "pypi-token", pattern: /\bpypi-[A-Za-z0-9_-]{50,1000}/g },
  // A JWT starts where no base64url character precedes it: with `\b`, every `eyJ` after a `-` in `eyJ-eyJ-...` began
  // a scan of up to 4096 characters for a dot that never came. Each segment stops at the first character outside its
  // class, and a match can start only past the end of the previous start's first segment, so each run of base64url is
  // scanned at most three times (as a header, a payload and a signature).
  { kind: "jwt", pattern: /(?<![A-Za-z0-9_-])eyJ[A-Za-z0-9_-]{8,4096}\.eyJ[A-Za-z0-9_-]{8,8192}\.[A-Za-z0-9_-]{10,4096}/g },
  // `scheme://user:password@host`: only the password. The scheme starts where no scheme character precedes it, so a
  // run such as `a.a.a.a://` is one start, not one per letter.
  {
    kind: "url-password",
    pattern: /((?<![A-Za-z0-9+.-])[a-z][a-z0-9+.-]{1,20}:\/\/[^\s:/?#@"'<>]{1,256}:)([^\s/?#@"'<>]{1,256})@/gi,
    replace: kind => (match, prefix = "", secret = "") => (placeholder(secret) ? match : `${prefix}${marker(kind, secret)}@`),
  },
  {
    kind: "authorization",
    pattern: /(\b(?:Bearer|Basic)\s{1,8})([A-Za-z0-9._~+/-]{16,4096}={0,2})/g,
    replace: kind => (match, prefix = "", secret = "") => (credential(prefix, secret) ? `${prefix}${marker(kind, secret)}` : match),
  },
  // An `Authorization` header (`-H 'Authorization: Token ...'`, `"Authorization": "..."`, in escaped quotes in JSON
  // text too) under any scheme or none. The rule above redacts a `Bearer` or `Basic` credential first, and its marker
  // is no credential here.
  {
    kind: "authorization",
    pattern: new RegExp(String.raw`(\bAuthorization\\{0,3}["']?[ \t]{0,8}[:=][ \t]{0,8}(?:\\{0,3}["'])?)${AUTHORIZATION_VALUE}`, "gi"),
    replace: authorizationHeader,
  },
];

/**
 * A key with a secret-like term as its last word or the one before it ({@link KEY_TERMS}), its separator (with the
 * key's closing quote, plain or escaped as `\"` or `\\\"`) and its value: double-quoted, in escaped double quotes,
 * single-quoted or bare up to white space or punctuation that ends a value. Escaped quotes are how JSON text holds a
 * quoted value (`{"command":"PGPASSWORD=\"...\" psql"}`), as a tool call's input kept as text and a JSON file read as
 * text do, and `\\\"` how it holds one in JSON inside such a string (`curl -d "{\"password\":\"...\"}"` kept as JSON
 * text); a bare value stops before one and takes an escaped backslash (`\\`) whole, so the text stays JSON.
 * A quoted value holds backslash escapes (`"...\n"`): in plain quotes a backslash and the character after it, in
 * escaped quotes one backslash more than the quotes' own, as the escape `\n` is `\\n` in JSON text. No value holds its
 * own quote, escaped or not, and an escaped value no line break (`\n` in JSON text), so it stays on one line.
 * The trailing word of the key and each quoted value are read in one pass: a look-ahead takes the run of their
 * characters (up to 24 and 512), a search never gives back characters a look-ahead took, and a back-reference reads
 * that run again. Only the whole run can be followed by the separator or the closing quote, since a shorter one is
 * followed by another character of the run, so each matches what the run without a look-ahead would, without its tries
 * of shorter runs at each place a search starts.
 */
const KEYED = new RegExp(
  String.raw`(?<![A-Za-z0-9_-])([A-Za-z0-9_-]{0,64}?(?:${KEY_TERMS})(?:[_-]?key)?(?:[_-]${KEY_ROLE_WORD}(?=([A-Za-z0-9]{1,24}))\2)?)`
    + String.raw`((?:\\{0,3}["'])?[ \t]{0,8}(?:=>|:=|=|:)[ \t]{0,8})`
    + String.raw`(?:"(?=((?:[^"\\\r\n]|\\[^"\r\n]){1,512}))\4"`
    + String.raw`|(\\(?:\\\\)?)"(?=((?:[^"\\\r\n]|\5\\[^"\\\r\n]){1,512}))\6\5"`
    + String.raw`|'(?=((?:[^'\\\r\n]|\\[^'\r\n]){1,512}))\7'`
    + String.raw`|((?:[^\s"'\x60,;)\]}\\]|\\\\|\\(?!["\\])){1,512}))`,
  "gi",
);

/** True for a value that stands in for a secret rather than being one. */
function placeholder(value: string): boolean {
  const lower = value.toLowerCase();
  return /^(?:x{3,}|\*{3,}|\.{3,}|-{3,}|_{3,})$/.test(lower)
    || /change[-_]?me/.test(lower)
    || /^\$\{[^}]*\}$/.test(value)
    || /^\$[A-Za-z_][A-Za-z0-9_]*$/.test(value)
    || /^<[^>]*>$/.test(value)
    || /^\{\{[^}]*\}\}$/.test(value)
    || /^%\([^)]*\)s$/.test(value)
    || value.includes(MARKER);
}

/** A UUID: an ID, never redacted, unless a secret ID key holds it ({@link keyedSecret}). */
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** True for values the scrubber never redacts: hashes, UUIDs, integrity strings and `data:` URIs. */
function exempt(value: string): boolean {
  return /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/i.test(value)
    || UUID.test(value)
    || /^sha(?:1|256|384|512)-[A-Za-z0-9+/=]+$/.test(value)
    || /^data:/i.test(value);
}

/**
 * True for a filesystem path: absolute with two or more segments (`/Users/alex/project`, as `PWD` and `OLDPWD` hold),
 * home- or dot-relative (`~/.config`, `./certs/dev`), or under a Windows drive. Its segments hold no `+`, `=`, `$` or
 * other symbol a generated secret is made of.
 */
function filesystemPath(value: string): boolean {
  return /^(?:\/[\w.@-]+){2,}\/?$/.test(value)
    || /^(?:~|\.{1,2})(?:\/[\w.@-]*)+$/.test(value)
    || /^[A-Za-z]:(?:[\\/][\w .@-]*)+$/.test(value);
}

/** A vowel or `y`: every word of an identifier holds one, unless it is a short acronym. */
const VOWEL = /[aeiouy]/i;

/**
 * True for an identifier made of words, as code names things: `getAuthTokenFromHeader`, `authMiddlewareFactory`,
 * `kubernetes-secret-name`, `MY_SECRET_NAME`, `oauth2Client`. Split at `_`, `-`, `.` and camelCase humps, it has two or
 * more words of letters, three letters long on average, one of them three or more letters with a vowel. Every word has
 * two or more letters, holds a vowel and no run of five other letters, or is an acronym of up to five capitals (`XML`,
 * `HTTP`), one at most beside lower-case words; a longer run of capitals is a word only in a part with no lower-case
 * letter (`SECRET` in `MY_SECRET_NAME`). A digit run ends a word, so no lower-case letter follows a digit. A generated
 * secret splits into one-letter humps, vowel-less fragments, runs of capitals and digits inside a lower-case run
 * (`Zk9xQ2mP7vLw8s` gives `Zk`, `9`, `x`, ...), so it is not one: about 1 in 1,000 random 16-character alphanumeric
 * strings passes. One word on its own (`mysecretpassword`) is judged as any other value.
 */
function wordIdentifier(value: string): boolean {
  if (!/^[A-Za-z_][A-Za-z0-9_]*(?:[.-][A-Za-z0-9_]+)*$/.test(value) || /\d[a-z]/.test(value)) return false;
  let words = 0;
  let letters = 0;
  let camelCaseAcronyms = 0;
  let voweledWord = false;
  for (const part of value.split(/[._-]+/)) {
    const camelCase = /[a-z]/.test(part);
    for (const word of part.match(/[A-Z]+(?![a-z])|[A-Z]?[a-z]+/g) ?? []) {
      const acronym = /^[A-Z]+$/.test(word);
      const vowel = VOWEL.test(word);
      if (word.length < 2) return false;
      if (acronym ? word.length > 5 && (camelCase || !vowel) : !vowel || /[^aeiouy]{5}/i.test(word)) return false;
      if (acronym && camelCase && ++camelCaseAcronyms > 1) return false;
      words += 1;
      letters += word.length;
      voweledWord ||= vowel && word.length >= 3;
    }
  }
  return words >= 2 && letters >= 3 * words && voweledWord;
}

/**
 * True for a bare value that is code, not a literal: a call, an index, a logical operator, a member path, an
 * interpolation (`$TOKEN`, `${TOKEN}`, `$(cat file)`: a `$` that starts the value; one inside a generated password
 * such as `Zk9$xQ2mP7vLw8s` is part of it) or an identifier made of words.
 */
function code(value: string): boolean {
  return /^\$|[([{<]|\|\||&&|\?\?|\?\./.test(value)
    || /^[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)+$/.test(value)
    || wordIdentifier(value);
}

/** True for a `Basic` credential: the base64 of `user:password`. */
function basicCredential(token: string): boolean {
  const decoded = Buffer.from(token, "base64").toString("utf8");
  return /^[\x20-\x7e]+:[\x20-\x7e]*$/.test(decoded);
}

/** True for a `Bearer` token or `Basic` credential, not prose such as "Bearer authentication". */
function credential(prefix: string, token: string): boolean {
  if (placeholder(token) || exempt(token)) return false;
  return /^basic/i.test(prefix) ? basicCredential(token) : /\d/.test(token) && /[A-Za-z]/.test(token);
}

/**
 * True for the credential of an `Authorization` header under `scheme` (empty for none), not prose such as
 * "Authorization: required". The header names it a credential, so one shaped as a hash or a UUID (a 40 hex digit API
 * token, a UUID API key) is one too.
 */
function headerCredential(scheme: string, token: string): boolean {
  if (placeholder(token)) return false;
  return /^basic\s/i.test(scheme) ? basicCredential(token) : /\d/.test(token) && /[A-Za-z]/.test(token);
}

/** Bits of Shannon entropy per character. */
function shannonEntropy(value: string): number {
  const counts = new Map<string, number>();
  for (const character of value) counts.set(character, (counts.get(character) ?? 0) + 1);
  let entropy = 0;
  const length = [...value].length;
  for (const count of counts.values()) {
    const p = count / length;
    entropy -= p * Math.log2(p);
  }
  return entropy;
}

/** The kind a key whose last word is a secret-like term names, or undefined when that word is none of them. */
function lastWordKind(lowerKey: string): string | undefined {
  if (/(?:password|passwd|pwd)$/.test(lowerKey)) return "password";
  if (/api[_-]?key$/.test(lowerKey)) return "api-key";
  if (/access[_-]?key$/.test(lowerKey)) return "access-key";
  if (/private[_-]?key$/.test(lowerKey)) return "private-key";
  if (/token(?:[_-]?key)?$/.test(lowerKey)) return "token";
  if (/auth(?:[_-]?key)?$/.test(lowerKey)) return "auth";
  if (/secret(?:[_-]?key)?$/.test(lowerKey)) return "secret";
  return undefined;
}

/**
 * The kind a secret-like key names, for its marker: `password`, `token`, `api-key`, `access-key`, `private-key`,
 * `secret` or `auth`, read from its last word, else from the one before it (`AUTH_TOKEN_PROD` names a token).
 */
function keyKind(key: string): string {
  const lower = key.toLowerCase();
  return lastWordKind(lower) ?? lastWordKind(lower.replace(KEY_LAST_WORD, "")) ?? "secret";
}

/** A value of digits only: a PIN, an account or card number, a numeric API key. */
const DIGITS = /^\d{1,512}$/;
/** A key naming a secret ID (`secret_id`, `VAULT_SECRET_ID`): a credential, such as Vault's AppRole one, issued as a UUID. */
const SECRET_ID_KEY = /secret[_-]id$/i;

/**
 * True for a value assigned to `key`, a secret-like key, that the keyed rule redacts. One of digits only is, whatever
 * its entropy: with ten kinds of character, a random one often scores below {@link KEYED_MIN_ENTROPY}. A UUID is one
 * only under a secret ID key.
 */
function keyedSecret(key: string, value: string, quoted: boolean): boolean {
  if (SECRET_ID_KEY.test(key) && UUID.test(value)) return true;
  if (value.length < KEYED_MIN_LENGTH || placeholder(value) || exempt(value) || filesystemPath(value)) return false;
  if (DIGITS.test(value)) return true;
  if (!quoted && code(value)) return false;
  return shannonEntropy(value) >= KEYED_MIN_ENTROPY;
}

/**
 * A value the keyed rule redacts becomes its marker. A quoted value it keeps may run from one string's closing quote
 * to the next one's opening quote (`grep "token:" .env && DB_PASSWORD=... ./run "x"`), so it is scanned for keyed
 * values of its own. No value holds its own quote, so a scan inside one finds fewer kinds of quote, and no character
 * is scanned more than three times. `replace` finds every match of `KEYED` before it calls this, so the scan may use
 * `KEYED` again.
 */
const keyedReplacer: Replacer = (match, key = "", _lastWord, separator = "", double, escapes = "", escaped, single, bare) => {
  const value = double ?? escaped ?? single ?? bare ?? "";
  if (bare !== undefined) return keyedSecret(key, value, false) ? `${key}${separator}${MARKER}${keyKind(key)}]` : match;
  const inside = keyedSecret(key, value, true)
    ? `${MARKER}${keyKind(key)}]`
    : value.replace(KEYED, keyedReplacer as (substring: string, ...args: unknown[]) => string);
  const quote = double !== undefined ? "\"" : escaped !== undefined ? `${escapes}"` : "'";
  return `${key}${separator}${quote}${inside}${quote}`;
};

/** `text` with every secret the rules recognize redacted; the same string when there is none. */
export function scrubSecrets(text: string): string {
  if (text.length > MAX_SCRUB_CHARS) return `${MARKER}unscanned]`;
  if (!ANCHORS.test(text)) return text;
  let scrubbed = redactPrivateKeys(text);
  for (const rule of PATTERN_RULES) {
    rule.pattern.lastIndex = 0;
    scrubbed = scrubbed.replace(rule.pattern, (rule.replace ?? whole)(rule.kind) as (substring: string, ...args: unknown[]) => string);
  }
  KEYED.lastIndex = 0;
  return scrubbed.replace(KEYED, keyedReplacer as (substring: string, ...args: unknown[]) => string);
}

/** True when `text` holds a secret the rules recognize. */
export function containsSecret(text: string): boolean {
  return scrubSecrets(text) !== text;
}

function plainObject(value: object): value is Record<string, unknown> {
  const prototype = Object.getPrototypeOf(value) as unknown;
  return prototype === Object.prototype || prototype === null;
}

/** The children of a structure {@link scrubValue} walks, each with its key; undefined for any other value. */
function children(value: object): Array<readonly [unknown, unknown]> | undefined {
  if (Array.isArray(value)) return value.map((item: unknown, index) => [index, item] as const);
  if (value instanceof Map) return [...(value as Map<unknown, unknown>)];
  if (value instanceof Set) return [...(value as Set<unknown>)].map(item => [undefined, item] as const);
  if (plainObject(value)) return Object.entries(value);
  return undefined;
}

/** A key naming an `Authorization` header: the string under it is that header's value. */
const AUTHORIZATION_KEY = /^(?:proxy-)?authorization$/i;
/** An `Authorization` header's value held under its name, as the header rule reads one after the name (group 1, empty). */
const AUTHORIZATION_HEADER_VALUE = new RegExp(`^()${AUTHORIZATION_VALUE}`);

/**
 * A string as stored under `key`: a secret-like key makes it the value of an assignment, as the keyed rule judges one,
 * and an `Authorization` key the value of that header.
 */
function scrubbedString(key: unknown, text: string): string {
  if (typeof key !== "string") return scrubSecrets(text);
  if (SECRET_KEY_NAME.test(key) && keyedSecret(key, text, true) && !containsSecret(text)) return `${MARKER}${keyKind(key)}]`;
  const scrubbed = scrubSecrets(text);
  if (!AUTHORIZATION_KEY.test(key)) return scrubbed;
  return scrubbed.replace(AUTHORIZATION_HEADER_VALUE, authorizationHeader("authorization") as (substring: string, ...args: unknown[]) => string);
}

/**
 * The marker for a number stored under a secret-like key that the keyed rule redacts as a value (`{ password:
 * 918273645546372 }`), or undefined for any other number.
 */
function numberMarker(key: unknown, value: number | bigint): string | undefined {
  return typeof key === "string" && SECRET_KEY_NAME.test(key) && keyedSecret(key, String(value), true) ? `${MARKER}${keyKind(key)}]` : undefined;
}

/** Whether scrubbing changes anything in `value`; `seen` holds the structures already judged, so a cycle ends. */
function changes(value: unknown, key: unknown, depth: number, seen: Set<object>): boolean {
  if (typeof value === "string") return scrubbedString(key, value) !== value;
  if (typeof value === "number" || typeof value === "bigint") return numberMarker(key, value) !== undefined;
  if (value === null || typeof value !== "object" || seen.has(value)) return false;
  return structureChanges(value, depth, seen);
}

/**
 * Whether scrubbing changes anything in `value` when it is a structure {@link children} walks, a key included, as
 * {@link scrubbedStructure} scrubs one; false for any other object.
 */
function structureChanges(value: object, depth: number, seen: Set<object>): boolean {
  const entries = children(value);
  if (entries === undefined) return false;
  if (depth >= MAX_DEPTH) return true;
  seen.add(value);
  return entries.some(([childKey, item]) => changes(childKey, undefined, depth + 1, seen) || changes(item, childKey, depth + 1, seen));
}

/** A structure {@link scrubbedStructure} fills: an array, a map, a set or an object. */
type Structure = unknown[] | Map<unknown, unknown> | Set<unknown> | Record<string, unknown>;

/** An empty structure of `value`'s kind; an object takes `value`'s prototype. */
function emptyLike(value: object): Structure {
  if (Array.isArray(value)) return [];
  if (value instanceof Map) return new Map<unknown, unknown>();
  if (value instanceof Set) return new Set<unknown>();
  return Object.create(Object.getPrototypeOf(value) as object | null) as Record<string, unknown>;
}

/** Puts `item` in `structure` as {@link children} gave it: last in an array or a set, under `key` in a map or an object. */
function put(structure: Structure, key: unknown, item: unknown): void {
  if (Array.isArray(structure)) structure.push(item);
  else if (structure instanceof Map) structure.set(key, item);
  else if (structure instanceof Set) structure.add(item);
  // Defined, not assigned: an own `__proto__` key (as `JSON.parse` makes one) stays a key, never a prototype.
  else Object.defineProperty(structure, key as string, { value: item, enumerable: true, writable: true, configurable: true });
}

/** A scrubbed copy of `value`; `copies` maps each structure copied to its copy, so a cycle or a shared one stays so. */
function scrubbedCopy(value: unknown, key: unknown, depth: number, copies: Map<object, unknown>): unknown {
  if (typeof value === "string") return scrubbedString(key, value);
  if (typeof value === "number" || typeof value === "bigint") return numberMarker(key, value) ?? value;
  if (value === null || typeof value !== "object") return value;
  return copies.has(value) ? copies.get(value) : scrubbedStructure(value, depth, copies);
}

/**
 * A scrubbed copy of `value` when it is a structure {@link children} walks, else `value` itself. Each key is scrubbed as
 * a string held under no key is, since an object's or a map's key may hold a secret too (`{ "<token>": "read" }`); the
 * item under it is judged under the key as it was. Two keys that scrub to the same text keep the later one's item.
 */
function scrubbedStructure(value: object, depth: number, copies: Map<object, unknown>): unknown {
  const entries = children(value);
  if (entries === undefined) return value;
  if (depth >= MAX_DEPTH) return `${MARKER}too-deep]`;
  const structure = emptyLike(value);
  copies.set(value, structure);
  for (const [key, item] of entries) {
    put(structure, scrubbedCopy(key, undefined, depth + 1, copies), scrubbedCopy(item, key, depth + 1, copies));
  }
  return structure;
}

/**
 * `value` with every string in it scrubbed ({@link scrubSecrets}), through arrays, plain objects, maps and sets, their
 * keys included; a string or a number under a secret-like key is judged as the keyed rule judges an assignment
 * (`{ "apiKey": "..." }`, `{ "password": 918273645546372 }`: a number it redacts becomes its marker), and a string under
 * an `Authorization` key as that header's value. Returns `value` itself when nothing changes, else a copy that keeps its
 * cycles and shared parts; other objects (dates, buffers, class instances) are kept as they are. A structure nested
 * deeper than {@link MAX_DEPTH} is replaced.
 */
export function scrubValue<T>(value: T): T {
  return changes(value, undefined, 0, new Set()) ? scrubbedCopy(value, undefined, 0, new Map()) as T : value;
}

/**
 * `record` with every string in it scrubbed as {@link scrubValue} scrubs one, under whatever key and at whatever depth,
 * keys included, but the values of its own keys in `kept`, which stay as `record` holds them: what a store keeps as
 * written, such as what identifies a record. `kept` names keys of `record`'s own type, so only a record whose keys it
 * names is taken: a list or a class instance would come back a plain object. `record` itself when nothing changes.
 */
export function scrubValueBut<Item extends object>(record: Item, kept: ReadonlySet<keyof Item & string>): Item {
  const keeps: ReadonlySet<string> = kept;
  const entries = Object.entries(record);
  // Each kept value stands aside as null while the rest is scrubbed, so the copy keeps the record's order of keys.
  const texts = Object.fromEntries(entries.map(([key, value]) => [key, keeps.has(key) ? null : value]));
  const scrubbed = scrubValue(texts);
  if (scrubbed === texts) return record;
  const values = new Map(entries);
  const stored = Object.entries(scrubbed).map(([key, value]) => [key, keeps.has(key) ? values.get(key) : value] as const);
  // `record`'s keys, a kept key being a plain word the scrub leaves as it is, each with its value or a scrubbed copy.
  return Object.fromEntries(stored) as Item;
}

/**
 * Makes everything written to `stream` go through {@link scrubSecrets}: the daemon's stdout and stderr are
 * `daemon.log`, so a logged error that quotes a secret is written redacted. Each write is scrubbed on its own: Rerail
 * writes a log line in one call, and a secret split across two writes is not seen whole. Output written to the file
 * descriptor directly, as the native code's `eprintln!` and Node's report of an uncaught error do, passes unscrubbed.
 */
export function scrubWrites(stream: NodeJS.WriteStream): void {
  const write = stream.write.bind(stream) as (chunk: unknown, ...rest: unknown[]) => boolean;
  stream.write = ((chunk: unknown, ...rest: unknown[]) => {
    // A string in another encoding (`base64`, `hex`) is not text to scrub.
    const encoding = typeof rest[0] === "string" ? rest[0].toLowerCase() : "utf8";
    if (typeof chunk === "string" && (encoding === "utf8" || encoding === "utf-8")) return write(scrubSecrets(chunk), ...rest);
    if (chunk instanceof Uint8Array) {
      const text = Buffer.from(chunk.buffer, chunk.byteOffset, chunk.byteLength).toString("utf8");
      const scrubbed = scrubSecrets(text);
      return write(scrubbed === text ? chunk : Buffer.from(scrubbed, "utf8"), ...rest);
    }
    return write(chunk, ...rest);
  }) as typeof stream.write;
}
