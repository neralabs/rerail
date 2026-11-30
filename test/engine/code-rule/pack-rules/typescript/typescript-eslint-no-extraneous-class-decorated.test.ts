/**
 * typescript-eslint-no-extraneous-class with `allowWithDecorator: true` must not steer a class that carries a decorator
 * (#247).
 *
 * typescript-eslint 8.70.1 reports a decorated class like any other unless `allowWithDecorator` is set, and its default
 * is `false`; the port with the option unset reports the same.
 *
 * The decorators of an exported class stand before `export` (`@NgModule({}) export class AppModule {}`). In ESTree they
 * belong to the class; in tree-sitter they are children of the `export_statement`, so the port looks there too, as
 * upstream does with `allowWithDecorator: true`.
 *
 * Every expected position below is what typescript-eslint 8.70.1 reports on this source with the same option value.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, reportedPositions } from "../../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "typescript-eslint-no-extraneous-class";

/** The sorted 1-based line:column positions the rule reports in `source` with `config` as its options' values, as ESLint prints them. */
async function reported(config: Record<string, unknown>, source: string): Promise<string[]> {
  return reportedPositions(await packRuleFindings("typescript", RULE_ID, [{ path: "src/app/app.component.ts", source }], config));
}

const lines = (...source: string[]) => [...source, ""].join("\n");

const REPRO = lines(
  "@Component({ standalone: true, template: `<span>…</span>`, changeDetection: ChangeDetectionStrategy.OnPush })",
  "class Test {}",
);

/** Decorated classes: empty, constructor-only and static-only; exported, default-exported, abstract, an expression. */
const DECORATED = lines(
  "@Component({ standalone: true })",
  "class Test {}",
  "@NgModule({ imports: [] })",
  "export class AppModule {}",
  "@Injectable()",
  "export class Loader {",
  "  constructor(http: HttpClient) {",
  "    http.get('/');",
  "  }",
  "}",
  "@Injectable() export default class Store {}",
  "@Entity() abstract class Base {}",
  "@Pipe({ name: 'p' }) class Tokens { static readonly key = 'k'; }",
  "export @Directive() class AfterExport {}",
  "const Expr = @Injectable() class {};",
);
/** Where upstream reports DECORATED at its default (`allowWithDecorator: false`). */
const DECORATED_AT_UPSTREAM_DEFAULT = ["2:7", "4:14", "6:14", "11:36", "12:26", "13:28", "14:27", "15:14"];

/** Classes upstream reports whatever `allowWithDecorator` is: no decorator on the class itself. */
const UNDECORATED = lines(
  "class Empty {}",
  "export class Ctor {",
  "  constructor() {}",
  "}",
  "export class Statics {",
  "  @Memo() static total() { return 0; }",
  "}",
);
const UNDECORATED_REPORTED = ["1:7", "2:14", "5:14"];

/** Classes no option value makes upstream report: subclasses, and a decorated class with an instance member. */
const NEVER = lines(
  "@Component({}) class Child extends Parent {}",
  "@Injectable() export class Service { load() { return 1; } }",
  "class Plain extends Base {}",
);

const EVERY_CONFIG = [{}, { allowWithDecorator: true }, { allowWithDecorator: false }];

describe(RULE_ID, { timeout: PACK_RULE_TIMEOUT }, () => {
  it("does not report an empty class carrying a framework decorator with allowWithDecorator true (issue repro)", async () => {
    expect(await reported({ allowWithDecorator: true }, REPRO)).toEqual([]);
  });

  it("does not report decorated classes with allowWithDecorator true, a decorator before export included", async () => {
    expect(await reported({ allowWithDecorator: true }, DECORATED)).toEqual([]);
  });

  it("reports decorated classes as upstream's default does, at its default and with allowWithDecorator false", async () => {
    for (const config of [{}, { allowWithDecorator: false }]) {
      expect(await reported(config, REPRO)).toEqual(["2:7"]);
      expect(await reported(config, DECORATED)).toEqual(DECORATED_AT_UPSTREAM_DEFAULT);
    }
  });

  it("still reports undecorated empty, constructor-only and static-only classes, a decorated member not counting", async () => {
    for (const config of EVERY_CONFIG) expect(await reported(config, UNDECORATED)).toEqual(UNDECORATED_REPORTED);
  });

  it("still leaves subclasses and a class with an instance member alone", async () => {
    for (const config of EVERY_CONFIG) expect(await reported(config, NEVER)).toEqual([]);
  });
});
