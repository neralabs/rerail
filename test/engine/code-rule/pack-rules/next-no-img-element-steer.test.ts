/**
 * next-no-img-element's message must say what switching to `next/image` takes.
 *
 * Upstream's message (@next/eslint-plugin-next no-img-element) only says to consider `<Image />`. For a remote image,
 * such as a GitHub avatar, the switch also needs `width` and `height` (or `fill`) and a matching
 * `images.remotePatterns` entry; without them `next/image` throws. Agents given upstream's text often kept `<img>`
 * after the steer. The message now says what `<Image />` needs. What the rule reports is unchanged; this test also
 * checks that an `eslint-disable-next-line` with a reason, the way to keep `<img>` for images from arbitrary hosts,
 * suppresses it.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../support/engine/pack-rerail-rule.js";

/** The 1-based lines the rule reports in `source`, each with its message. */
async function findings(source: string): Promise<{ line: number; message: string }[]> {
  const reported = await packRuleFindings("next", "next-no-img-element", [{ path: "components/avatar.tsx", source }]);
  return reported.map(finding => ({ line: startOf(finding)[0], message: finding.message })).sort((a, b) => a.line - b.line);
}

const tsx = (...lines: string[]) => [...lines, ""].join("\n");

const AVATAR = tsx(
  "export function Avatar({ login }: { login: string }) {",
  "  return (",
  "    <div className=\"avatar\">",
  "      <img src={`https://github.com/${login}.png`} alt={login} />",
  "    </div>",
  "  );",
  "}",
);

describe("next-no-img-element", { timeout: PACK_RULE_TIMEOUT }, () => {
  it("still reports a remote <img>, as upstream does", async () => {
    expect((await findings(AVATAR)).map(finding => finding.line)).toEqual([4]);
  });

  it("says what next/image needs", async () => {
    const [finding] = await findings(AVATAR);
    expect(finding?.message).toBe(
      "Replace this img with Image from next/image, giving it width and height or fill unless src is a static import.",
    );
  });

  it.each([
    [
      "a JSX comment with a reason",
      tsx(
        "export function Avatar({ login }: { login: string }) {",
        "  return (",
        "    <div className=\"avatar\">",
        "      {/* eslint-disable-next-line @next/next/no-img-element -- user-supplied image URLs from any host */}",
        "      <img src={`https://github.com/${login}.png`} alt={login} />",
        "    </div>",
        "  );",
        "}",
      ),
    ],
    [
      "a line comment with a reason",
      tsx(
        "export function Avatar({ login }: { login: string }) {",
        "  // eslint-disable-next-line @next/next/no-img-element -- user-supplied image URLs from any host",
        "  return <img src={`https://github.com/${login}.png`} alt={login} />;",
        "}",
      ),
    ],
  ])("is suppressed by an eslint-disable-next-line comment: %s", async (_name, source) => {
    expect(await findings(source)).toEqual([]);
  });
});
