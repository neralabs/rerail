// Break fixture extraction and live checkout rule verification, matching load/break-fixtures.mjs and load/checkout-rules.mjs.

import { readFileSync } from "node:fs";
import { extname, isAbsolute, join, relative, resolve, sep } from "node:path";

const selections = {
  ".py": ["python", "bandit-b101-assert-used", "asserts_are_reported", "app/views.py"],
  ".ts": ["typescript", "typescript-eslint-no-unused-expressions", "a_dotted_type_is_judged_as_its_wrapper", "loud.ts"],
};
export const fixtureRuleIds = new Set(Object.values(selections).map(([, id]) => id));
const caches = new WeakMap();

export function breakRuleId(file, root) {
  const ext = extname(file);
  if (ext === ".py" && /(?:^|\/)tests\/|(?:^|\/)(?:test_[^/]*|[^/]*_test|conftest)\.py$/u.test(relative(root, file).split(sep).join("/"))) {
    return undefined;
  }
  return selections[ext]?.[1];
}

function testBlock(lines, test) {
  const start = lines.findIndex(line => line.trim().split(/\s+/u).slice(0, 2).join(" ") === `.test ${test}`);
  const end = lines.findIndex((line, i) => i > start && line.trim() === ".end");
  return start < 0 || end < 0 ? [] : lines.slice(start + 1, end);
}

function fixtureBody(block, file) {
  const start = block.findIndex(line => line.trim() === `.fixture "${file}" \`\`\``);
  const end = block.findIndex((line, i) => i > start && line.trim() === "```");
  if (start < 0 || end < 0) return [];
  const margin = block[end].match(/^\s*/u)[0];
  const body = block.slice(start + 1, end);
  return body.every(line => line === "" || line.startsWith(margin)) ? body.map(line => line.slice(margin.length)) : [];
}

const rulePath = ([pack, rule]) => `packs/${pack}/rules/${rule}.rerail`;
const policyOf = text => /^\.policy "([^"]+)" revision (\d+)[ \t]*\r?$/mu.exec(text);

function readFixture(text, selection, origin) {
  const [, rule, test, file] = selection;
  const policy = policyOf(text);
  const block = testBlock(text.split(/\r?\n/u), test);
  const body = fixtureBody(block, file);
  const expected = block
    .map(line => /^\s*\.expect\s+(?:"[^"]+"|\S+)\s+at\s+"([^"]+)":(\d+)(?::\d+)?\s*$/u.exec(line))
    .filter(match => match?.[1] === file)
    .map(match => Number(match[2]));
  if (policy?.[1] !== rule || !expected.length || new Set(expected).size !== expected.length || expected.some(line => line < 1 || line > body.length)) {
    return undefined;
  }
  return {
    addition: `\n${body.join("\n")}`,
    expected,
    rule,
    fixture: { source: rulePath(selection), test, file, revision: Number(policy[2]), origin },
  };
}

function buildFixture(options, selection) {
  const cache = caches.get(options) ?? new Map();
  caches.set(options, cache);
  if (!cache.has(selection)) {
    let text = "";
    try {
      text = readFileSync(join(options.repoRoot, rulePath(selection)), "utf8");
    } catch {
      // No readable fixture in repoRoot.
    }
    cache.set(selection, readFixture(text, selection, "repo fixture, same revision"));
  }
  return cache.get(selection);
}

export async function eligibleFixture({ options, ruleFor }, root, file) {
  const id = breakRuleId(file, root);
  if (!id) return { reason: "no supported rule for this file" };
  const { document, ...ruleState } = (await ruleFor?.(root, file, id)) ?? { id, status: "unknown" };
  if (ruleState.status !== "on") return { ruleState };
  const selection = selections[extname(file)];
  if (ruleState.pack !== selection[0]) return { ruleState, reason: "rule not from the selected pack" };
  if (typeof document === "string") {
    const policy = policyOf(document);
    if (policy?.[1] !== id) return { ruleState, reason: "installed rule document unavailable" };
    if (Number(policy[2]) !== ruleState.revision) return { ruleState, reason: "revision differs" };
    const source = readFixture(document, selection, "installed pack");
    if (source) return { ruleState, source };
  }
  const source = buildFixture(options, selection);
  if (!source) return { ruleState, reason: "fixture unavailable in this build" };
  if (ruleState.revision !== source.fixture.revision) return { ruleState, reason: "revision differs" };
  return { ruleState, source };
}

const fold = path => (process.platform === "win32" ? path.toLowerCase() : path);
const sameRoot = (actual, root) => typeof actual === "string" && isAbsolute(actual) && fold(resolve(actual)) === fold(resolve(root));

async function checkoutJson(daemon, path, root, timeoutMs) {
  const url = new URL(path, daemon.url);
  url.searchParams.set("checkout", root);
  const response = await fetch(url, {
    headers: daemon.accessToken === undefined ? {} : { "x-rerail-access": daemon.accessToken },
    redirect: "error",
    signal: AbortSignal.timeout(timeoutMs),
  });
  if (!response.ok) {
    await response.body?.cancel();
    throw new Error(`checkout API returned HTTP ${response.status}`);
  }
  return response.json();
}

async function readCheckout(daemon, root, timeoutMs) {
  if (!daemon || timeoutMs <= 0) return null;
  try {
    const [view, context] = await Promise.all([
      checkoutJson(daemon, "/api/repository/rules", root, timeoutMs),
      checkoutJson(daemon, "/api/repository", root, timeoutMs),
    ]);
    const checkout = context?.checkout;
    if (!sameRoot(view?.checkoutPath, root) || !sameRoot(checkout?.checkoutPath, root) || !Array.isArray(view.rules)) return null;
    if (checkout.idRefused || checkout.state === "stopped" || checkout.state === "not-set-up") {
      return { state: checkout.state, rules: [], refused: !!checkout.idRefused };
    }
    if (checkout.state !== "started") return null;
    const rules = view.rules
      .filter(row => row?.kind === "code" || row?.kind === "rerail")
      .map(row => {
        const id = row.rule?.id;
        const pack = row.source?.kind === "pack" ? row.source.packId : undefined;
        return {
          id,
          pack,
          revision: row.revision ?? row.rule?.revision,
          folder: row.folder,
          on: row.on,
          mode: row.mode,
          invalidConfig: row.configError != null,
          inactive: row.inactive != null,
          document: pack && row.on && fixtureRuleIds.has(id) && row.kind === "rerail" ? row.rule.source : undefined,
        };
      });
    return { state: checkout.state, rules };
  } catch {
    return null;
  }
}

function statusFor(view, root, file, id, includeDocument) {
  const result = (status, rows = []) => ({
    id,
    status,
    scopes: rows.map(({ document, ...scope }) => scope),
    ...(rows.length ? { pack: rows[0].pack, revision: rows[0].revision } : {}),
    ...(includeDocument && status === "on" ? { document: rows[0].document } : {}),
  });
  const leaf = fold(relative(root, file).split(sep).join("/"));
  if (!view || !leaf || leaf === ".." || leaf.startsWith("../") || isAbsolute(leaf)) return result("unknown");
  if (view.refused) return result("checkout-refused");
  if (view.state !== "started") return result(view.state);
  const scopes = view.rules
    .filter(row => row.id === id && typeof row.folder === "string" && (row.folder === "" || leaf.startsWith(`${fold(row.folder)}/`)))
    .sort((a, b) => b.folder.length - a.folder.length);
  if (!scopes.length) return result("absent");
  const [scope] = scopes;
  if (scope.on === false) return result("off", scopes);
  if (scope.on !== true) return result("unknown", scopes);
  if (scope.invalidConfig || scope.inactive) return result("inactive", scopes);
  if (scope.mode === "log") return result("log-only", scopes);
  return result("on", scopes);
}

export function checkoutRuleReader(currentDaemon, timeoutMs = 10_000) {
  const checkouts = new Map();
  let daemon;
  async function read(root, file, id, includeDocument) {
    const current = currentDaemon();
    if (current !== daemon) {
      checkouts.clear();
      daemon = current;
    }
    let reading = checkouts.get(root);
    if (!reading) {
      reading = readCheckout(daemon, root, timeoutMs);
      checkouts.set(root, reading);
    }
    const view = await reading;
    if (checkouts.get(root) !== reading || currentDaemon() !== current) return { id, status: "unknown", scopes: [] };
    if (!view || view.rules.length === 0) checkouts.delete(root);
    return statusFor(view, root, file, id, includeDocument);
  }
  return {
    forFile: (root, file, id) => read(root, file, id, false),
    forFixture: (root, file, id) => read(root, file, id, true),
  };
}
