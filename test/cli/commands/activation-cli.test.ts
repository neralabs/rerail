/** `rerail activate` and `rerail activation request` (internal testing), run in process against an in-memory device keystore. */
import { existsSync, mkdtempSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from "vitest";
import { runActivateCommand, runActivationRequestCommand } from "../../../src/cli/activation-cli.js";
import { customerProfile, profileFixture, signProfile, type ProfileFixture } from "../../support/activation/customer-profiles.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

let root: string;
let setup: ProfileFixture;
let trustRootFile: string;
let output: MockInstance<typeof process.stdout.write>;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "rerail-activation-cli-"));
  setup = profileFixture(join(root, "home"));
  trustRootFile = join(root, "roots.json");
  writeFileSync(trustRootFile, JSON.stringify(setup.trustRoots));
  output = vi.spyOn(process.stdout, "write").mockReturnValue(true);
  vi.stubEnv("RERAIL_ACTIVATION_URL", undefined);
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  removeFolderSync(root);
});

const written = (): string => output.mock.calls.map(([text]) => String(text)).join("");

/** `args` with each file name moved into the test's temporary folder, so a command that wrongly writes one lands there. */
const inRoot = (args: readonly string[]): string[] => args.map(arg => /\.(?:json|jws)$/u.test(arg) ? join(root, arg) : arg);

/** A profile signed for `profileName`'s device, written where `--file` can read it. */
async function signedProfileFile(profileName: string): Promise<string> {
  const identity = await setup.activation.deviceIdentity(profileName);
  const file = join(root, `${profileName}.jws`);
  writeFileSync(file, JSON.stringify(signProfile(customerProfile(identity.thumbprint, 1, new Date()), setup.signingKey)));
  return file;
}

describe("rerail activate", () => {
  it("activates the profile in --file, names what it activated and selects it", async () => {
    const file = await signedProfileFile("acme");

    expect(await runActivateCommand(["--trust-root", trustRootFile, "--file", file], setup.activation, "0.1.0", "acme")).toBe(0);

    expect(written()).toBe([
      "Activated profile acme",
      "Customer: acme",
      "Deployment: acme-us-prod",
      "Control plane: https://acme.rerail.test",
      "",
    ].join("\n"));
    expect(await setup.profileStore.selectedProfileName()).toBe("acme");
  });

  it("activates into the profile named default when no --profile is given", async () => {
    const file = await signedProfileFile("default");

    expect(await runActivateCommand(["--file", file, "--trust-root", trustRootFile], setup.activation, "0.1.0")).toBe(0);

    expect(written()).toMatch(/^Activated profile default\n/u);
    expect(await setup.profileStore.selectedProfileName()).toBe("default");
  });

  it("refuses without --trust-root, before reading anything else", async () => {
    await expect(runActivateCommand(["--file", join(root, "missing.jws")], setup.activation, "0.1.0")).rejects
      .toThrow("--trust-root is required");
  });

  it("refuses a trust root that is not JSON", async () => {
    writeFileSync(trustRootFile, "not json");
    await expect(runActivateCommand(["--trust-root", trustRootFile, "--file", join(root, "x.jws")], setup.activation, "0.1.0")).rejects
      .toThrow(`Invalid JSON file: ${trustRootFile}`);
  });

  it.each([
    [["--file", "a.jws", "--code", "c"], "Specify exactly one of --file or --code"],
    [[], "Specify exactly one of --file or --code"],
    [["--file", "a.jws", "extra"], "Unknown activation argument: extra"],
    [["--code", "c"], "--activation-url or RERAIL_ACTIVATION_URL is required for code activation"],
  ])("refuses %j", async (args, message) => {
    await expect(runActivateCommand(["--trust-root", trustRootFile, ...inRoot(args)], setup.activation, "0.1.0")).rejects.toThrow(message);
    expect(await setup.profileStore.selectedProfileName()).toBeUndefined();
  });
});

describe("rerail activation request", () => {
  it("writes a request signed by the profile's device key, readable only by its owner", async () => {
    const file = join(root, "request.json");

    expect(await runActivationRequestCommand(
      ["request", "--deployment", "acme-us-prod", "--output", file], setup.activation, "0.1.0", "acme",
    )).toBe(0);

    expect(written()).toBe(`Wrote activation request to ${file}\n`);
    const { request, signature } = JSON.parse(readFileSync(file, "utf8")) as {
      request: Record<string, unknown>; signature: unknown;
    };
    const identity = await setup.activation.deviceIdentity("acme");
    expect(request).toMatchObject({
      profileName: "acme",
      deploymentId: "acme-us-prod",
      rerailVersion: "0.1.0",
      deviceKeyThumbprint: identity.thumbprint,
    });
    expect(typeof signature).toBe("string");
    if (process.platform !== "win32") expect(statSync(file).mode & 0o777).toBe(0o600);
  });

  it("requests for the profile named default when no --profile is given", async () => {
    const file = join(root, "request.json");
    await runActivationRequestCommand(["request", "--output", file, "--deployment", "d"], setup.activation, "0.1.0");
    expect((JSON.parse(readFileSync(file, "utf8")) as { request: { profileName: string } }).request.profileName).toBe("default");
  });

  it.each([
    [[], "Unknown activation action: missing"],
    [["nope"], "Unknown activation action: nope"],
    [["request", "--output", "out.json"], "--deployment is required"],
    [["request", "--deployment", "d"], "--output is required"],
    [["request", "--deployment", "d", "--output", "out.json", "extra"], "Unknown activation request argument: extra"],
    [["request", "--deployment", "--output", "out.json"], "--deployment requires a value"],
  ])("refuses %j", async (args, message) => {
    await expect(runActivationRequestCommand(inRoot(args), setup.activation, "0.1.0")).rejects.toThrow(message);
    expect(written()).toBe("");
    expect(existsSync(join(root, "out.json"))).toBe(false);
  });
});
