import { createHmac, createPublicKey, randomBytes, timingSafeEqual, verify } from "node:crypto";
import { readFile } from "node:fs/promises";
import { replaceFile } from "../engine/file-replace.js";

/** The most browsers a daemon's home remembers; remembering one more forgets the one used longest ago. */
export const REMEMBERED_BROWSERS_MAX = 16;
/** How long a remembered browser may go unused before the daemon forgets it. */
export const REMEMBERED_BROWSER_IDLE_MS = 30 * 24 * 60 * 60_000;
/** How long a challenge can be signed and sent back. */
const CHALLENGE_TTL_MS = 60_000;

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

/** Why a resume was refused: the challenge was not one this issued and unspent, or the key, its origin or its signature was not. */
export type ResumeRefusal = "challenge-invalid" | "browser-key-refused";

/**
 * The browsers a person connected to this home's daemon, so a page in one gets each new start's capability without a
 * new link. A browser the daemon's own opener connected (a code issued to remember it, `DashboardAccessCodes`) gives
 * the public half of a key whose private half its WebCrypto made unextractable; the daemon keeps that half, with the
 * origin it was given on, in a 0600 file of the home. After a restart the page signs a challenge the daemon issued, and
 * gets the new capability only on that same origin: a program holding the old port while the daemon listens on
 * another holds that origin's pages, so it can have a challenge signed, but this daemon is not on that origin and
 * refuses it. A browser unused for {@link REMEMBERED_BROWSER_IDLE_MS} is forgotten, and at most
 * {@link REMEMBERED_BROWSERS_MAX} are kept.
 *
 * The file is the list: each use reads it anew, so deleting it, or a browser's entry, forgets those browsers at once,
 * and no write puts one back. Uses run one after another. Challenges are kept nowhere: each carries its expiry and this
 * start's MAC of it, so no number of requests pushes out the one a page is signing; one that admitted a browser is
 * spent until it expires.
 */
export class RememberedBrowsers {
  readonly #file: string;
  readonly #now: () => number;
  /** This start's key for its challenges' MACs: a challenge from another start, or made up, is refused. */
  readonly #challengeKey = randomBytes(32);
  /** Each challenge that admitted a browser, until it expires. */
  readonly #spent = new Map<string, number>();
  /** The last use of the file: uses go one after another, so none reads a list another is about to replace. */
  #using: Promise<unknown> = Promise.resolve();

  constructor(file: string, { now = Date.now }: { now?: () => number } = {}) {
    this.#file = file;
    this.#now = now;
  }

  /**
   * Remembers the browser whose key `publicKey` names, as given on `origin`, in place of the key `replaces` names (the
   * one that browser kept before), and answers the id it is known by; undefined when `publicKey` is not a P-256 public
   * key. The caller has checked that the daemon's own opener connected this browser.
   */
  async remember(publicKey: unknown, origin: string, replaces?: unknown): Promise<string | undefined> {
    const key = browserPublicKey(publicKey);
    if (key === undefined) return undefined;
    return await this.#use(async () => {
      const now = this.#now();
      const id = randomBytes(16).toString("base64url");
      const kept = (await this.#live(now))
        .filter(browser => browser.id !== replaces)
        .sort((a, b) => b.usedAt - a.usedAt)
        .slice(0, REMEMBERED_BROWSERS_MAX - 1);
      await this.#write([...kept, { id, origin, publicKey: key, addedAt: now, usedAt: now }]);
      return id;
    });
  }

  /** A fresh challenge for a remembered browser to sign, good for {@link CHALLENGE_TTL_MS}. */
  challenge(): string {
    const signed = `${this.#now() + CHALLENGE_TTL_MS}.${randomBytes(24).toString("base64url")}`;
    return `${signed}.${this.#mac(signed)}`;
  }

  /**
   * Whether `request` (`{ key, challenge, signature }`) is a browser the file remembers, given on `origin`, signing an
   * unspent challenge this issued; undefined when it is, else why not. An admitted browser is noted as used, and its
   * challenge spent.
   */
  async resume(request: unknown, origin: string): Promise<ResumeRefusal | undefined> {
    if (typeof request !== "object" || request === null) return "challenge-invalid";
    const { key, challenge, signature } = request as Record<string, unknown>;
    if (typeof challenge !== "string" || !this.#issued(challenge)) return "challenge-invalid";
    return await this.#use(async () => {
      const now = this.#now();
      if (this.#spent.has(challenge)) return "challenge-invalid";
      const browsers = await this.#live(now);
      const browser = browsers.find(remembered => remembered.id === key);
      if (browser === undefined || browser.origin !== origin || typeof signature !== "string") return "browser-key-refused";
      if (!signedBy(browser.publicKey, challenge, signature)) return "browser-key-refused";
      this.#spent.set(challenge, Number(challenge.split(".", 1)[0]));
      browser.usedAt = now;
      await this.#write(browsers);
      return undefined;
    });
  }

  /** Whether `challenge` is one this start issued that has not expired; spent ones past their expiry are let go. */
  #issued(challenge: string): boolean {
    const now = this.#now();
    for (const [spent, expires] of this.#spent) if (expires <= now) this.#spent.delete(spent);
    const cut = challenge.lastIndexOf(".");
    if (cut === -1) return false;
    const signed = challenge.slice(0, cut);
    const mac = Buffer.from(challenge.slice(cut + 1), "base64url");
    const expected = Buffer.from(this.#mac(signed), "base64url");
    if (mac.length !== expected.length || !timingSafeEqual(mac, expected)) return false;
    return Number(signed.split(".", 1)[0]) > now;
  }

  #mac(text: string): string {
    return createHmac("sha256", this.#challengeKey).update(text).digest("base64url");
  }

  /** Runs `act` after every use before it. */
  async #use<T>(act: () => Promise<T>): Promise<T> {
    const result = this.#using.then(act);
    this.#using = result.catch(() => undefined);
    return await result;
  }

  /** The browsers the file lists now that were used within {@link REMEMBERED_BROWSER_IDLE_MS} of `now`. */
  async #live(now: number): Promise<RememberedBrowser[]> {
    return (await this.#read()).filter(browser => now - browser.usedAt < REMEMBERED_BROWSER_IDLE_MS);
  }

  /** The browsers the file lists: none when it is missing; none, said in the log, when it cannot be read or parsed. */
  async #read(): Promise<RememberedBrowser[]> {
    let text: string;
    try {
      text = await readFile(this.#file, "utf8");
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") this.#report("could not read", error);
      return [];
    }
    try {
      const parsed: unknown = JSON.parse(text);
      const listed = typeof parsed === "object" && parsed !== null && "browsers" in parsed && Array.isArray(parsed.browsers) ? parsed.browsers : [];
      return listed.filter(isRememberedBrowser);
    } catch (error) {
      this.#report("could not parse", error);
      return [];
    }
  }

  /** Makes `browsers` the file's list; a write that fails is reported and changes nothing else. */
  async #write(browsers: readonly RememberedBrowser[]): Promise<void> {
    try {
      await replaceFile(this.#file, `${JSON.stringify({ browsers }, null, 2)}\n`, { mode: 0o600 });
    } catch (error) {
      this.#report("could not record", error);
    }
  }

  #report(what: string, error: unknown): void {
    process.stderr.write(`rerail daemon: ${what} the browsers it remembers in ${this.#file}: ${error instanceof Error ? error.message : String(error)}\n`);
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
