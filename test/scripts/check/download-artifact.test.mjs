// scripts/check/ci/download-artifact.mjs: bounded, retried artifact download, auth-safe redirects, staged `--only`
// extraction, `--require-kind` checks, and `--touch` mtime refresh.

import { existsSync, mkdirSync, mkdtempSync, readFileSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { downloadArtifact, parseArgs, verifyKind } from "../../../scripts/check/ci/download-artifact.mjs";
import { removeFolderSync } from "../../support/platform/remove-folder.ts";

const roots = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function tempDir() {
  const dir = mkdtempSync(join(tmpdir(), "rerail-download-artifact-test-"));
  roots.push(dir);
  return dir;
}

/** Fake extractor that writes `files` (relative path -> content) into `stagingDir`, with optional old mtime. */
function fakeExtract(files, mtime) {
  return (_zipPath, stagingDir) => {
    for (const [rel, content] of Object.entries(files)) {
      const full = join(stagingDir, rel);
      mkdirSync(dirname(full), { recursive: true });
      writeFileSync(full, content);
      if (mtime !== undefined) utimesSync(full, mtime, mtime);
    }
  };
}

function streamBody(text) {
  return new ReadableStream({
    start(controller) {
      controller.enqueue(new TextEncoder().encode(text));
      controller.close();
    },
  });
}

describe("parseArgs", () => {
  it("accepts --id or --run + --name and rejects missing identifiers", () => {
    expect(parseArgs(["--id", "42", "--dest", "native", "--require-kind", "addon"])).toMatchObject({
      id: "42",
      dest: "native",
      requireKind: "addon",
    });
    expect(parseArgs(["--run", "99", "--name", "built", "--only", "dist", "--dest", "dist", "--touch", ".", "--clean-dest"])).toMatchObject({
      run: "99",
      name: "built",
      only: "dist",
      dest: "dist",
      touch: ".",
      cleanDest: true,
    });
    expect(() => parseArgs(["--dest", "native"])).toThrow(/--id/);
    expect(() => parseArgs(["--id", "1", "--unknown"])).toThrow(/unknown argument/);
  });
});

describe("downloadArtifact", () => {
  it("resolves --run + --name, follows 302 without forwarding auth to storage, extracts only --only, and touches mtimes", async () => {
    const destRoot = tempDir();
    writeFileSync(join(destRoot, "tracked.txt"), "keep-me");
    const calls = [];
    const fetchImpl = async (url, init = {}) => {
      calls.push({ url, auth: init.headers?.Authorization ?? null });
      if (url.includes("/runs/77/artifacts?")) {
        return new Response(JSON.stringify({ artifacts: [{ id: 500, name: "pack-data", expired: false }] }), { status: 200 });
      }
      if (url.endsWith("/artifacts/500/zip")) {
        return new Response(null, { status: 302, headers: { location: "https://blob.example/archive.zip?sig=abc" } });
      }
      if (url === "https://blob.example/archive.zip?sig=abc") {
        return new Response(streamBody("zip-bytes"), { status: 200 });
      }
      throw new Error(`unexpected url: ${url}`);
    };

    const oldDate = new Date("2020-01-01T00:00:00Z");
    const dest = join(destRoot, ".rerail", "pack-data", "archives");
    const result = await downloadArtifact(
      parseArgs(["--run", "77", "--name", "pack-data", "--only", ".rerail/pack-data/archives", "--dest", dest, "--touch", "."]),
      {
        apiUrl: "https://api.github.com",
        repo: "neralabs/rerail",
        token: "secret-token",
        fetchImpl,
        extractImpl: fakeExtract({
          "tracked.txt": "malicious-overwrite",
          ".rerail/pack-data/archives/a.tar.zst": "archive-content",
        }, oldDate),
        retryDelayMs: 1,
      },
    );

    expect(result.id).toBe("500");
    expect(calls).toEqual([
      { url: "https://api.github.com/repos/neralabs/rerail/actions/runs/77/artifacts?per_page=100&name=pack-data", auth: "Bearer secret-token" },
      { url: "https://api.github.com/repos/neralabs/rerail/actions/artifacts/500/zip", auth: "Bearer secret-token" },
      { url: "https://blob.example/archive.zip?sig=abc", auth: null },
    ]);
    // Tracked file in root is untouched; only `--only` subpath was copied and its mtime refreshed.
    expect(readFileSync(join(destRoot, "tracked.txt"), "utf8")).toBe("keep-me");
    const copied = join(dest, "a.tar.zst");
    expect(readFileSync(copied, "utf8")).toBe("archive-content");
    expect(statSync(copied).mtimeMs).toBeGreaterThan(oldDate.getTime());
  });

  it("retries transient 502 responses within the retry budget", async () => {
    const dest = join(tempDir(), "native");
    let attempts = 0;
    const fetchImpl = async () => {
      attempts += 1;
      if (attempts < 3) return new Response("bad gateway", { status: 502 });
      return new Response(streamBody("zip-bytes"), { status: 200 });
    };

    const result = await downloadArtifact(parseArgs(["--id", "123", "--dest", dest, "--require-kind", "addon"]), {
      repo: "neralabs/rerail",
      token: "tok",
      fetchImpl,
      extractImpl: fakeExtract({
        "index.js": "// loader",
        "index.d.ts": "// types",
        "rerail_engine.win32-x64-msvc.node": "binary",
      }),
      retryDelayMs: 1,
    });

    expect(attempts).toBe(3);
    expect(result.id).toBe("123");
    expect(existsSync(join(dest, "rerail_engine.win32-x64-msvc.node"))).toBe(true);
  });

  it("rejects incomplete addon archives without touching dest", async () => {
    const dest = join(tempDir(), "native");
    await expect(
      downloadArtifact(parseArgs(["--id", "123", "--dest", dest, "--require-kind", "addon"]), {
        repo: "neralabs/rerail",
        token: "tok",
        fetchImpl: async () => new Response(streamBody("zip"), { status: 200 }),
        extractImpl: fakeExtract({ "index.js": "// only js" }),
        retryDelayMs: 1,
      }),
    ).rejects.toThrow(/addon archive lacks/);
    expect(existsSync(dest)).toBe(false);
  });

  it("verifyKind validates binary archives on Linux and Windows", () => {
    const dir = tempDir();
    expect(() => verifyKind(dir, "binary")).toThrow(/lacks rerail-engine/);
    writeFileSync(join(dir, "rerail-engine.exe"), "mz");
    expect(() => verifyKind(dir, "binary")).not.toThrow();
  });

  it("verifyKind validates debug-binary archives require a non-empty binary on Unix or Windows", () => {
    const unixDir = tempDir();
    expect(() => verifyKind(unixDir, "debug-binary")).toThrow(/debug-binary archive lacks non-empty rerail-engine/);
    writeFileSync(join(unixDir, "rerail-engine"), "");
    expect(() => verifyKind(unixDir, "debug-binary")).toThrow(/debug-binary archive lacks non-empty rerail-engine/);
    writeFileSync(join(unixDir, "rerail-engine"), "elf");
    expect(() => verifyKind(unixDir, "debug-binary")).not.toThrow();

    const winDir = tempDir();
    writeFileSync(join(winDir, "rerail-engine.exe"), "");
    expect(() => verifyKind(winDir, "debug-binary")).toThrow(/debug-binary archive lacks non-empty rerail-engine/);
    writeFileSync(join(winDir, "rerail-engine.exe"), "mz");
    expect(() => verifyKind(winDir, "debug-binary")).not.toThrow();
  });

  it("verifyKind validates tray archives require a non-empty rerail-tray.* file", () => {
    const dir = tempDir();
    expect(() => verifyKind(dir, "tray")).toThrow(/tray archive lacks non-empty rerail-tray\.\*/);
    writeFileSync(join(dir, "rerail-tray.darwin-arm64"), "");
    expect(() => verifyKind(dir, "tray")).toThrow(/tray archive lacks non-empty rerail-tray\.\*/);
    writeFileSync(join(dir, "rerail-tray.darwin-arm64"), "mach-o");
    expect(() => verifyKind(dir, "tray")).not.toThrow();

    const winDir = tempDir();
    writeFileSync(join(winDir, "rerail-tray.win32-x64-msvc.exe"), "mz");
    expect(() => verifyKind(winDir, "tray")).not.toThrow();
  });

  it("verifyKind validates kernels archives require valid package.json and non-empty gpu/", () => {
    const dir = tempDir();
    expect(() => verifyKind(dir, "kernels")).toThrow(/lacks package\.json/);

    writeFileSync(join(dir, "package.json"), "{bad json");
    expect(() => verifyKind(dir, "kernels")).toThrow(/invalid package\.json/);

    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "@neralabs/other", files: ["gpu"] }));
    expect(() => verifyKind(dir, "kernels")).toThrow(/unexpected name/);

    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "@neralabs/rerail-kernels-metal", files: ["lib"] }));
    expect(() => verifyKind(dir, "kernels")).toThrow(/lacks "gpu" in files/);

    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "@neralabs/rerail-kernels-metal", files: ["gpu"] }));
    expect(() => verifyKind(dir, "kernels")).toThrow(/lacks non-empty gpu\/ directory/);

    mkdirSync(join(dir, "gpu"), { recursive: true });
    expect(() => verifyKind(dir, "kernels")).toThrow(/lacks non-empty gpu\/ directory/);

    writeFileSync(join(dir, "gpu", "apple7.metallib"), "mtlb");
    expect(() => verifyKind(dir, "kernels")).not.toThrow();
  });
});
