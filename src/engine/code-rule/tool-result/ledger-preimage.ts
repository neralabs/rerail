import { createRequire } from "node:module";
import { containsSecret, scrubSecrets } from "../../secret-scrub.js";

const preimageCryptoRequire = createRequire(import.meta.url);
let preimageCryptoModule: typeof import("node:crypto") | undefined;
function preimageCrypto(): typeof import("node:crypto") {
  return (preimageCryptoModule ??= preimageCryptoRequire("node:crypto") as typeof import("node:crypto"));
}

/**
 * A source as a tool call found it: its text, why it could not be read, or neither when it did not exist. A file named
 * like one holding secrets (`sensitiveByName`) keeps only its SHA-256 and size (`withheld`): preimages go into the
 * session ledger in the checkout, so its text is never captured, and `rewind` refuses to put it back. A preimage whose
 * text holds a secret is written to the ledger the same way ({@link ledgerPreimage}), though the session keeps its text,
 * and so is one of a file named so only where it really is (`secretTarget`).
 */
export interface Preimage {
  readonly text?: string;
  readonly readError?: string;
  readonly withheld?: { readonly sha256: string; readonly bytes: number };
  /**
   * The text is of a file named like one holding secrets where it really is (`Source.secretTarget`), not as the call
   * spells it: the session keeps it, so `rewind` can put the file back, and the ledger keeps only its digest and size.
   */
  readonly secretTarget?: true;
}

/**
 * `preimage` as the session ledger records it: text holding a secret (`containsSecret`), or of a file named like one
 * holding secrets where it really is (`secretTarget`), is withheld, its SHA-256 and size kept, so a session resumed from
 * the ledger still finds the file unchanged by its digest but cannot put it back; a read error is scrubbed. The live
 * session keeps the text it captured.
 */
export function ledgerPreimage(preimage: Preimage): Preimage {
  if (preimage.text !== undefined && (preimage.secretTarget === true || containsSecret(preimage.text))) {
    return { withheld: { sha256: preimageCrypto().createHash("sha256").update(preimage.text).digest("hex"), bytes: Buffer.byteLength(preimage.text) } };
  }
  return preimage.readError === undefined ? preimage : { ...preimage, readError: scrubSecrets(preimage.readError) };
}
