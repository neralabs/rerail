const CLONE_KEY_PREFIX = "clone:";

/** Repository keys whose remote was adopted in this process: adoption runs once per repository. */
const adoptionChecked = new Set<string>();

export interface CheckoutContext {
  readonly repositoryKey: string;
  readonly checkoutPath: string;
  readonly remote: string | undefined;
}

export interface Registry {
  knownKey(remote: string): string | undefined;
  adoptRemote(repositoryKey: string, remoteKey: string, now: number): void;
  keyOf(checkoutPath: string): string | undefined;
}

export function adoptRemoteOnce(db: Registry, context: CheckoutContext, now: number, by: "person" | "automatic"): CheckoutContext {
  if (!context.repositoryKey.startsWith(CLONE_KEY_PREFIX) || adoptionChecked.has(context.repositoryKey)) return context;
  const remoteKey = context.remote;
  if (remoteKey === undefined) return context;
  const known = db.knownKey(remoteKey);
  if (by === "automatic") {
    if (known !== undefined && known !== context.repositoryKey) {
      process.stderr.write(`rerail: ${context.checkoutPath} stays in ${context.repositoryKey}: its remote names ${known}\n`);
    }
    return context;
  }
  adoptionChecked.add(context.repositoryKey);
  db.adoptRemote(context.repositoryKey, known ?? remoteKey, now);
  return { ...context, repositoryKey: db.keyOf(context.checkoutPath) ?? context.repositoryKey };
}
