/**
 * Decouples checkout pruning (`repository-registry.ts`) from the worktree rule-pack cache (`worktree-pack.ts`) so
 * callers that only read checkout start state do not pull rule-catalog, Zod, or semver into their bundles.
 */
const listeners: ((checkoutRoot: string) => void)[] = [];

/** Registers a callback to drop cached catalog state whenever a removed checkout is pruned. */
export function onForgetCheckoutCatalog(listener: (checkoutRoot: string) => void): void {
  listeners.push(listener);
}

/** Notifies any loaded catalog caches that `checkoutRoot` was forgotten by checkout pruning. */
export function notifyCheckoutForgotten(checkoutRoot: string): void {
  for (const listener of listeners) listener(checkoutRoot);
}
