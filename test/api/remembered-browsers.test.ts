import { mkdtemp, readFile, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { REMEMBERED_BROWSER_IDLE_MS, REMEMBERED_BROWSERS_MAX, RememberedBrowsers } from "../../src/api/remembered-browsers.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const ORIGIN = "http://127.0.0.1:4737";

/** A browser's key as the dashboard page makes it with WebCrypto: the public half as JWK, and what signs a challenge. */
interface BrowserKey {
  publicKey: JsonWebKey;
  sign: (challenge: string) => Promise<string>;
}

async function browserKey(): Promise<BrowserKey> {
  const pair = await crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, false, ["sign", "verify"]);
  return {
    publicKey: await crypto.subtle.exportKey("jwk", pair.publicKey),
    sign: async challenge => Buffer.from(await crypto.subtle.sign({ name: "ECDSA", hash: "SHA-256" }, pair.privateKey, new TextEncoder().encode(challenge))).toString("base64url"),
  };
}

describe("the browsers a daemon remembers", () => {
  let root: string | undefined;
  afterEach(async () => {
    if (root !== undefined) await removeFolder(root);
    root = undefined;
  });

  async function file(): Promise<string> {
    root = await mkdtemp(join(tmpdir(), "rerail-browsers-"));
    return join(root, "browser-keys.json");
  }

  it("let a browser in after a restart by signing a challenge, only on the origin it was given on, once per challenge", async () => {
    const path = await file();
    const key = await browserKey();
    const id = await (await RememberedBrowsers.load(path)).remember(key.publicKey, ORIGIN);
    expect(id).toMatch(/^[\w-]{22}$/u);
    // Only the public half is kept, private to the person.
    expect(JSON.stringify(JSON.parse(await readFile(path, "utf8")))).not.toContain('"d"');
    if (process.platform !== "win32") expect((await stat(path)).mode & 0o777).toBe(0o600);

    // The next start reads them back.
    const restarted = await RememberedBrowsers.load(path);
    const challenge = restarted.challenge();
    const signed = { key: id, challenge, signature: await key.sign(challenge) };
    // A program holding the old port while the daemon listens on another can have the page sign, and is refused.
    expect(await restarted.resume(signed, "http://127.0.0.1:4738")).toBe("browser-key-refused");
    // That used the challenge up.
    expect(await restarted.resume(signed, ORIGIN)).toBe("challenge-invalid");

    const fresh = restarted.challenge();
    expect(await restarted.resume({ key: id, challenge: fresh, signature: await key.sign(fresh) }, ORIGIN)).toBeUndefined();
    expect(await restarted.resume({ key: id, challenge: fresh, signature: await key.sign(fresh) }, ORIGIN)).toBe("challenge-invalid");
  });

  it("refuse a key that signed something else, another browser's key, an unknown key and a challenge never issued", async () => {
    const browsers = await RememberedBrowsers.load(await file());
    const key = await browserKey();
    const other = await browserKey();
    const id = await browsers.remember(key.publicKey, ORIGIN);
    const resumeWith = async (sign: (challenge: string) => Promise<string>, keyId: unknown = id, signedText?: string) => {
      const challenge = browsers.challenge();
      return await browsers.resume({ key: keyId, challenge, signature: await sign(signedText ?? challenge) }, ORIGIN);
    };
    expect(await resumeWith(key.sign, id, "another challenge")).toBe("browser-key-refused");
    expect(await resumeWith(other.sign)).toBe("browser-key-refused");
    expect(await resumeWith(key.sign, "never-remembered")).toBe("browser-key-refused");
    expect(await browsers.resume({ key: id, challenge: "never-issued", signature: await key.sign("never-issued") }, ORIGIN)).toBe("challenge-invalid");
    expect(await browsers.resume(undefined, ORIGIN)).toBe("challenge-invalid");
    expect(await resumeWith(key.sign)).toBeUndefined();
  });

  it("remember only P-256 public keys", async () => {
    const browsers = await RememberedBrowsers.load(await file());
    const { publicKey } = await browserKey();
    expect(await browsers.remember(undefined, ORIGIN)).toBeUndefined();
    expect(await browsers.remember({ ...publicKey, crv: "P-384" }, ORIGIN)).toBeUndefined();
    expect(await browsers.remember({ ...publicKey, x: publicKey.y, y: publicKey.x }, ORIGIN)).toBeUndefined();
  });

  it("forget a browser unused for 30 days, the one used longest ago past the most kept, and the key a browser replaces", async () => {
    let now = 1_000_000;
    const path = await file();
    const browsers = await RememberedBrowsers.load(path, () => now);
    const resumes = async (key: BrowserKey, id: string | undefined) => {
      const challenge = browsers.challenge();
      return await browsers.resume({ key: id, challenge, signature: await key.sign(challenge) }, ORIGIN) === undefined;
    };

    const idle = await browserKey();
    const idleId = await browsers.remember(idle.publicKey, ORIGIN);
    now += REMEMBERED_BROWSER_IDLE_MS;
    expect(await resumes(idle, idleId)).toBe(false);

    const keys = await Promise.all(Array.from({ length: REMEMBERED_BROWSERS_MAX + 1 }, browserKey));
    const ids: Array<string | undefined> = [];
    for (const key of keys) {
      now += 1;
      ids.push(await browsers.remember(key.publicKey, ORIGIN));
    }
    expect(await resumes(keys[0]!, ids[0])).toBe(false);
    expect(await resumes(keys[1]!, ids[1])).toBe(true);

    // A browser connected again with a new key: its old one is forgotten.
    const renewed = await browserKey();
    const renewedId = await browsers.remember(renewed.publicKey, ORIGIN, ids[1]);
    expect(await resumes(keys[1]!, ids[1])).toBe(false);
    expect(await resumes(renewed, renewedId)).toBe(true);
    expect(JSON.parse(await readFile(path, "utf8")).browsers).toHaveLength(REMEMBERED_BROWSERS_MAX);
  });
});
