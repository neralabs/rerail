import { resolve } from "node:path";

interface CheckoutOwner {
  checkoutRoot: string;
  path: string;
}

type GitAccess = object;

declare function nativeGitAccess(): GitAccess;

export class CheckoutRouter {
  readonly #gitIgnoreReported = new Set<string>();
  #gitIgnoreAccess: GitAccess | undefined;
  readonly #sessionRoot: string;

  constructor(sessionRoot: string) {
    this.#sessionRoot = resolve(sessionRoot);
  }

  #followGitOwner(): void {
    const access = nativeGitAccess();
    if (access === this.#gitIgnoreAccess) return;
    this.#gitIgnoreReported.clear();
    this.#gitIgnoreAccess = access;
  }

  gitIgnoreOpenFailed(owner: CheckoutOwner, error: unknown): null {
    this.#followGitOwner();
    this.#reportGitIgnoreError(owner, error, "refused");
    return null;
  }

  #reportGitIgnoreError(owner: CheckoutOwner, error: unknown, kind: "timed out" | "refused" | "question"): void {
    const key = `${owner.checkoutRoot}\0${kind}`;
    if (this.#gitIgnoreReported.has(key)) return;
    this.#gitIgnoreReported.add(key);
    process.stderr.write(`rerail: cannot read Git ignore rules for ${owner.path || "."}: ${error instanceof Error ? error.message : String(error)}\n`);
  }
}
