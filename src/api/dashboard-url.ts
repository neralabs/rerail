/** Which repository (and checkout) the dashboard opens on. */
export interface RulesDashboardScope {
  repositoryKey: string;
  checkoutPath: string | null;
}

/** `<origin>/?repository=<key>&checkout=<path>#rules`: the rules view of the dashboard, scoped when a scope is known. */
export function rulesDashboardUrl(origin: URL | string, scope?: RulesDashboardScope | null): string {
  const url = new URL(origin);
  url.search = "";
  if (scope !== undefined && scope !== null) {
    url.searchParams.set("repository", scope.repositoryKey);
    if (scope.checkoutPath !== null) url.searchParams.set("checkout", scope.checkoutPath);
  }
  url.hash = "rules";
  return url.href;
}
