import { createPublicKey, randomBytes, verify } from "node:crypto";
import { readFile } from "node:fs/promises";
import { replaceFile } from "../engine/file-replace.js";

/** The most browsers a daemon's home remembers; remembering one more forgets the one used longest ago. */
export const REMEMBERED_BROWSERS_MAX = 16;
/** How long a remembered browser may go unused before the daemon forgets it. */
export const REMEMBERED_BROWSER_IDLE_MS = 30 * 24 * 60 * 60_000;
/** How long a challenge can be signed and sent back. */
const CHALLENGE_TTL_MS = 60_000;
/** The most challenges waiting at once; issuing past it forgets the oldest. */
const MAX_CHALLENGES = 16;

/** A P-256 public key as a browser's WebCrypto exports it (JWK), only the fields that name it. */
interface BrowserPublicKey {
  kty: "EC";
  crv: "P-256";
  x: string;
  y: string;
}

/** One remembered browser: the public half of its key, the dashboard origin it was given on, and when. */
interface RememberedBrowser {
  id: string;
  origin: string;
  publicKey: BrowserPublicKey;
  addedAt: number;
  usedAt: number;
}

/** Why a resume was refused: the challenge was not one waiting, or the key, its origin or its signature was not. */
export type ResumeRefusal = "challenge-invalid" | "browser-key-refused";

/**
 * The browsers a person connected to this home's daemon, so a page in one gets each new start's capability without a
 * new link. A browser connects with a one-time code, and with it gives the public half of a key whose private half
 * its WebCrypto made unextractable; the daemon keeps that half, with the origin it was given on, in a 0600 file of
 * the home. After a restart the page signs a challenge the daemon issued, and gets the new capability only on that
 * same origin: a program holding the old port while the daemon listens on another holds that origin's pages, so it can
 * have a challenge signed, but this daemon is not on that origin and refuses it. A browser unused for
 * {@link REMEMBERED_BROWSER_IDLE_MS} is forgotten, and at most {@link REMEMBERED_BROWSERS_MAX} are kept.
 */
export class RememberedBrowsers {
  readonly #file: string;
  readonly #now: () => number;
  #browsers: RememberedBrowser[];
  /** Each waiting challenge and when it expires, oldest first. */
  readonly #challenges = new Map<string, number>();
  /** The last write of the file: writes go one after another, each the whole list at its time. */
  #writing: Promise<void> = Promise.resolve();

  private constructor(file: string, browsers: RememberedBrowser[], now: () => number) {
    this.#file = file;
    this.#browsers = browsers;
    this.#now = now;
  }

  /** The browsers `file` remembers; none when it is missing or unreadable, which the next write replaces. */
  static async load(file: string, now: () => number = Date.now): Promise<RememberedBrowsers> {
    let browsers: RememberedBrowser[] = [];
    try {
      const parsed: unknown = JSON.parse(await readFile(file, "utf8"));
      const listed = typeof parsed === "object" && parsed !== null && "browsers" in parsed && Array.isArray(parsed.browsers) ? parsed.browsers : [];
      browsers = listed.filter(isRememberedBrowser);
    } catch {}
    return new RememberedBrowsers(file, browsers, now);
  }

  /**
   * Remembers the browser whose key `publicKey` names, as given on `origin`, in place of the key `replaces` names (the
   * one that browser kept before), and answers the id it is known by; undefined when `publicKey` is not a P-256 public
   * key. The caller has checked the person connected this browser (a one-time code).
   */
  async remember(publicKey: unknown, origin: string, replaces?: unknown): Promise<string | undefined> {
    const key = browserPublicKey(publicKey);
    if (key === undefined) return undefined;
    const now = this.#now();
    const id = randomBytes(16).toString("base64url");
    const kept = this.#live(now)
      .filter(browser => browser.id !== replaces)
      .sort((a, b) => b.usedAt - a.usedAt)
      .slice(0, REMEMBERED_BROWSERS_MAX - 1);
    this.#browsers = [...kept, { id, origin, publicKey: key, addedAt: now, usedAt: now }];
    await this.#write();
    return id;
  }

  /** A fresh challenge for a remembered browser to sign, waiting {@link CHALLENGE_TTL_MS}. */
  challenge(): string {
    this.#forgetExpiredChallenges();
    const challenge = randomBytes(32).toString("base64url");
    this.#challenges.set(challenge, this.#now() + CHALLENGE_TTL_MS);
    if (this.#challenges.size > MAX_CHALLENGES) this.#challenges.delete(this.#challenges.keys().next().value!);
    return challenge;
  }

  /**
   * Whether `request` (`{ key, challenge, signature }`) is a remembered browser given on `origin` signing a challenge
   * this issued, which is used up either way; undefined when it is, else why not. An admitted browser is noted as used.
   */
  async resume(request: unknown, origin: string): Promise<ResumeRefusal | undefined> {
    this.#forgetExpiredChallenges();
    if (typeof request !== "object" || request === null) return "challenge-invalid";
    const { key, challenge, signature } = request as Record<string, unknown>;
    if (typeof challenge !== "string" || !this.#challenges.delete(challenge)) return "challenge-invalid";
    const now = this.#now();
    const browser = this.#live(now).find(remembered => remembered.id === key);
    if (browser === undefined || browser.origin !== origin || typeof signature !== "string") return "browser-key-refused";
    if (!signedBy(browser.publicKey, challenge, signature)) return "browser-key-refused";
    browser.usedAt = now;
    await this.#write();
    return undefined;
  }

  /** The browsers used within {@link REMEMBERED_BROWSER_IDLE_MS} of `now`; the others are forgotten. */
  #live(now: number): RememberedBrowser[] {
    this.#browsers = this.#browsers.filter(browser => now - browser.usedAt < REMEMBERED_BROWSER_IDLE_MS);
    return this.#browsers;
  }

  #forgetExpiredChallenges(): void {
    const now = this.#now();
    for (const [challenge, expires] of this.#challenges) if (expires <= now) this.#challenges.delete(challenge);
  }

  /** Writes the list as it is now, after any write before it; a write that fails is reported and changes nothing else. */
  async #write(): Promise<void> {
    const text = `${JSON.stringify({ browsers: this.#browsers }, null, 2)}\n`;
    this.#writing = this.#writing.then(() => replaceFile(this.#file, text, { mode: 0o600 })).catch((error: unknown) => {
      process.stderr.write(`rerail daemon: could not record the browsers it remembers in ${this.#file}: ${error instanceof Error ? error.message : String(error)}\n`);
    });
    await this.#writing;
  }
}

/** `value` as a P-256 public key's JWK, with only the fields that name it, when it is one; else undefined. */
function browserPublicKey(value: unknown): BrowserPublicKey | undefined {
  if (typeof value !== "object" || value === null) return undefined;
  const { kty, crv, x, y } = value as Record<string, unknown>;
  if (kty !== "EC" || crv !== "P-256" || typeof x !== "string" || typeof y !== "string") return undefined;
  const key: BrowserPublicKey = { kty, crv, x, y };
  try {
    createPublicKey({ key, format: "jwk" });
  } catch {
    return undefined;
  }
  return key;
}

function isRememberedBrowser(value: unknown): value is RememberedBrowser {
  if (typeof value !== "object" || value === null) return false;
  const { id, origin, publicKey, addedAt, usedAt } = value as Record<string, unknown>;
  return typeof id === "string" && typeof origin === "string" && browserPublicKey(publicKey) !== undefined
    && typeof addedAt === "number" && typeof usedAt === "number";
}

/** Whether `signature` (base64url, `r || s` as WebCrypto's ECDSA gives it) is `key`'s ECDSA P-256 SHA-256 signature of `challenge`. */
function signedBy(key: BrowserPublicKey, challenge: string, signature: string): boolean {
  try {
    const publicKey = createPublicKey({ key, format: "jwk" });
    return verify("sha256", Buffer.from(challenge, "utf8"), { key: publicKey, dsaEncoding: "ieee-p1363" }, Buffer.from(signature, "base64url"));
  } catch {
    return false;
  }
}
