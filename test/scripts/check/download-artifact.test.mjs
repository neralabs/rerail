// scripts/check/ci/download-artifact.mjs: bounded, retried artifact download, auth-safe redirects, staged `--only`
// extraction, `--require-kind` checks, and `--touch` mtime refresh.

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { downloadArtifact, MANIFEST_FILE, parseArgs, verifyKind, verifyManifest, writeManifest } from "../../../scripts/check/ci/download-artifact.mjs";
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
    const digest = `sha256:${"a".repeat(64)}`;
    expect(parseArgs(["--id", "7", "--dest", "native", "--expected-digest", digest, "--require-manifest"])).toMatchObject({
      id: "7",
      dest: "native",
      expectedDigest: digest,
      requireManifest: true,
    });
    expect(parseArgs(["--write-manifest", "kernels-package", "kernels-package/package.json", "kernels-package/gpu"])).toMatchObject({
      writeManifest: "kernels-package",
      manifestFiles: ["kernels-package/package.json", "kernels-package/gpu"],
    });
    expect(() => parseArgs(["--id", "7", "--expected-digest", "sha256:bad"])).toThrow(/invalid --expected-digest/);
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

  it("drops a try whose archive stops arriving and downloads it again, within the deadline", async () => {
    // The stall's and the retry's timers run on a clock the case moves; the second try's never fire.
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const dest = join(tempDir(), "native");
      const written = [];
      let attempts = 0;
      const fetchImpl = async () => {
        attempts += 1;
        if (attempts > 1) return new Response(streamBody("zip-bytes"), { status: 200 });
        // Sends the first bytes, then nothing more, as a connection that hangs does.
        return new Response(new ReadableStream({ start: controller => controller.enqueue(new TextEncoder().encode("zip-")) }), { status: 200 });
      };

      const downloaded = downloadArtifact(parseArgs(["--id", "123", "--dest", dest]), {
        repo: "neralabs/rerail",
        token: "tok",
        fetchImpl,
        extractImpl: (zipPath, stagingDir) => {
          written.push(readFileSync(zipPath, "utf8"));
          fakeExtract({ "a.txt": "a" })(zipPath, stagingDir);
        },
        retryDelayMs: 1,
        stallMs: 10,
      });
      // A step of the stall at a time: the one the first try's last bytes timed ends it, and the retry's pause (1 ms)
      // starts the second within the same step, which ends before that try's stall (10 ms on) is due.
      while (attempts < 2) await vi.advanceTimersByTimeAsync(10);
      const result = await downloaded;

      expect(attempts).toBe(2);
      expect(written).toEqual(["zip-bytes"]);
      expect(result.id).toBe("123");
    } finally {
      vi.useRealTimers();
    }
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

  it("verifies zip --expected-digest before extraction and rejects mismatches without touching dest", async () => {
    const dest = join(tempDir(), "native");
    const zipBytes = "verified-zip-payload";
    const goodDigest = `sha256:${createHash("sha256").update(zipBytes).digest("hex")}`;
    const badDigest = `sha256:${"0".repeat(64)}`;
    let extracted = false;

    await expect(
      downloadArtifact(parseArgs(["--id", "10", "--dest", dest, "--expected-digest", badDigest]), {
        repo: "neralabs/rerail",
        token: "tok",
        fetchImpl: async () => new Response(streamBody(zipBytes), { status: 200 }),
        extractImpl: () => {
          extracted = true;
        },
        retryDelayMs: 1,
      }),
    ).rejects.toThrow(/zip digest mismatch/);
    expect(extracted).toBe(false);
    expect(existsSync(dest)).toBe(false);

    await downloadArtifact(parseArgs(["--id", "10", "--dest", dest, "--expected-digest", goodDigest, "--require-kind", "tray"]), {
      repo: "neralabs/rerail",
      token: "tok",
      fetchImpl: async () => new Response(streamBody(zipBytes), { status: 200 }),
      extractImpl: fakeExtract({ "rerail-tray.linux-x64-gnu": "elf", [MANIFEST_FILE]: "stale-manifest\n" }),
      retryDelayMs: 1,
    });
    expect(existsSync(join(dest, "rerail-tray.linux-x64-gnu"))).toBe(true);
    // SHA256SUMS is always stripped before copying to dest, even without --require-manifest.
    expect(existsSync(join(dest, MANIFEST_FILE))).toBe(false);
  });

  it("verifies per-file SHA256SUMS when --require-manifest is set and strips SHA256SUMS before copying to dest", async () => {
    const src = tempDir();
    mkdirSync(join(src, "gpu"), { recursive: true });
    writeFileSync(join(src, "package.json"), JSON.stringify({ name: "@neralabs/rerail-kernels-metal", files: ["gpu"] }));
    writeFileSync(join(src, "gpu", "apple7.metallib"), "mtlb-v1");
    writeManifest(src);
    const manifestText = readFileSync(join(src, MANIFEST_FILE), "utf8");

    const zipBytes = "kernels-zip";
    const goodDigest = `sha256:${createHash("sha256").update(zipBytes).digest("hex")}`;
    const dest = join(tempDir(), "kernels-package");

    await downloadArtifact(
      parseArgs(["--id", "22", "--dest", dest, "--require-kind", "kernels", "--expected-digest", goodDigest, "--require-manifest"]),
      {
        repo: "neralabs/rerail",
        token: "tok",
        fetchImpl: async () => new Response(streamBody(zipBytes), { status: 200 }),
        extractImpl: fakeExtract({
          "package.json": readFileSync(join(src, "package.json"), "utf8"),
          "gpu/apple7.metallib": "mtlb-v1",
          [MANIFEST_FILE]: manifestText,
        }),
        retryDelayMs: 1,
      },
    );
    expect(readFileSync(join(dest, "gpu", "apple7.metallib"), "utf8")).toBe("mtlb-v1");
    expect(existsSync(join(dest, MANIFEST_FILE))).toBe(false);

    // Tampered file content is rejected before dest is created.
    const badDest = join(tempDir(), "kernels-bad");
    await expect(
      downloadArtifact(
        parseArgs(["--id", "23", "--dest", badDest, "--require-kind", "kernels", "--require-manifest"]),
        {
          repo: "neralabs/rerail",
          token: "tok",
          fetchImpl: async () => new Response(streamBody(zipBytes), { status: 200 }),
          extractImpl: fakeExtract({
            "package.json": readFileSync(join(src, "package.json"), "utf8"),
            "gpu/apple7.metallib": "tampered",
            [MANIFEST_FILE]: manifestText,
          }),
          retryDelayMs: 1,
        },
      ),
    ).rejects.toThrow(/SHA-256 mismatch for gpu\/apple7\.metallib/);
    expect(existsSync(badDest)).toBe(false);
  });

  it("retries a slow trickle stream when --attempt-timeout expires before the overall --timeout", async () => {
    const dest = join(tempDir(), "out");
    let attempts = 0;
    const fetchImpl = async () => {
      attempts += 1;
      if (attempts === 1) {
        // Trickles one byte every 15 ms (never tripping stallMs = 100 ms) until attemptTimeoutMs aborts it.
        let timer;
        return new Response(
          new ReadableStream({
            start(controller) {
              timer = setInterval(() => controller.enqueue(new Uint8Array([97])), 15);
            },
            cancel() {
              clearInterval(timer);
            },
          }),
          { status: 200 },
        );
      }
      return new Response(streamBody("ok"), { status: 200 });
    };
    const result = await downloadArtifact(
      parseArgs(["--id", "77", "--dest", dest, "--timeout", "5", "--attempt-timeout", "1", "--retries", "2"]),
      {
        apiUrl: "https://api.github.com",
        repo: "neralabs/rerail",
        token: "tok",
        fetchImpl,
        extractImpl: fakeExtract({ "file.bin": "ok" }),
        retryDelayMs: 1,
        stallMs: 100,
        attemptTimeoutMs: 60,
      },
    );
    expect(result.id).toBe("77");
    expect(attempts).toBe(2);
    expect(readFileSync(join(dest, "file.bin"), "utf8")).toBe("ok");
  });

  it("downloads large redirected artifacts in parallel ranged chunks, retrying a failed chunk and refreshing expired storage URLs", async () => {
    const dest = join(tempDir(), "ranged");
    const payload = Buffer.from("0123456789abcdefghijABCDEFGHIJ0123456789");
    let sasVersion = 0;
    let failedSecondChunkOnce = false;
    let expiredThirdChunkOnce = false;
    const rangeCalls = [];

    const fetchImpl = async (url, init = {}) => {
      if (url.endsWith("/artifacts/88/zip")) {
        expect(init.headers?.Authorization).toBe("Bearer tok");
        sasVersion += 1;
        return new Response(null, { status: 302, headers: { location: `https://blob.example/archive.zip?sig=v${sasVersion}` } });
      }
      expect(init.headers?.Authorization).toBeUndefined();
      const rangeHeader = init.headers?.Range ?? "";
      rangeCalls.push({ url, range: rangeHeader });
      const match = /^bytes=(\d+)-(\d+)$/u.exec(rangeHeader);
      expect(match).not.toBeNull();
      const start = Number(match[1]);
      const end = Math.min(Number(match[2]), payload.length - 1);
      if (start === 10 && !failedSecondChunkOnce) {
        failedSecondChunkOnce = true;
        return new Response("transient", { status: 503 });
      }
      if (start === 20 && !expiredThirdChunkOnce) {
        expiredThirdChunkOnce = true;
        return new Response("expired sas", { status: 403 });
      }
      const slice = payload.subarray(start, end + 1);
      return new Response(
        new ReadableStream({
          start(controller) {
            controller.enqueue(slice);
            controller.close();
          },
        }),
        {
          status: 206,
          headers: { "content-range": `bytes ${start}-${end}/${payload.length}` },
        },
      );
    };

    const written = [];
    const result = await downloadArtifact(
      parseArgs(["--id", "88", "--dest", dest, "--timeout", "10", "--attempt-timeout", "5", "--retries", "3", "--parallel", "3"]),
      {
        apiUrl: "https://api.github.com",
        repo: "neralabs/rerail",
        token: "tok",
        fetchImpl,
        extractImpl: (zipPath, stagingDir) => {
          written.push(readFileSync(zipPath, "utf8"));
          fakeExtract({ "ok.txt": "yes" })(zipPath, stagingDir);
        },
        retryDelayMs: 1,
        chunkBytes: 10,
      },
    );

    expect(result.id).toBe("88");
    expect(sasVersion).toBe(2);
    expect(written).toEqual([payload.toString("utf8")]);
    // Chunk 0 was fetched once (never re-downloaded when later chunks retried).
    expect(rangeCalls.filter((c) => c.range === "bytes=0-9")).toHaveLength(1);
    expect(readFileSync(join(dest, "ok.txt"), "utf8")).toBe("yes");
  });

  it("falls back to streaming when --parallel > 1 but storage returns 200 instead of 206", async () => {
    const dest = join(tempDir(), "fallback");
    const fetchImpl = async (url) => {
      if (url.endsWith("/artifacts/89/zip")) {
        return new Response(null, { status: 302, headers: { location: "https://blob.example/no-range.zip" } });
      }
      return new Response(streamBody("whole-archive"), { status: 200 });
    };
    const written = [];
    await downloadArtifact(parseArgs(["--id", "89", "--dest", dest, "--parallel", "4"]), {
      repo: "neralabs/rerail",
      token: "tok",
      fetchImpl,
      extractImpl: (zipPath, stagingDir) => {
        written.push(readFileSync(zipPath, "utf8"));
        fakeExtract({ "f.txt": "ok" })(zipPath, stagingDir);
      },
      retryDelayMs: 1,
      chunkBytes: 4,
    });
    expect(written).toEqual(["whole-archive"]);
  });
});

describe("writeManifest and verifyManifest", () => {
  it("hashes only requested files/dirs and rejects missing, extra, malformed, duplicate, or escaping paths", () => {
    const dir = tempDir();
    writeFileSync(join(dir, "index.js"), "// js");
    writeFileSync(join(dir, "index.d.ts"), "// dts");
    writeFileSync(join(dir, "unlisted.txt"), "ignore-me");
    const { count } = writeManifest(dir, [join(dir, "index.js"), join(dir, "index.d.ts")]);
    expect(count).toBe(2);
    // Unlisted file present in dir fails exact set equality in verifyManifest.
    expect(() => verifyManifest(dir)).toThrow(/unexpected file not listed in SHA256SUMS: unlisted\.txt/);

    const clean = tempDir();
    writeFileSync(join(clean, "a.bin"), "alpha");
    writeManifest(clean);
    expect(() => verifyManifest(clean)).not.toThrow();

    const noManifest = tempDir();
    writeFileSync(join(noManifest, "a.bin"), "alpha");
    expect(() => verifyManifest(noManifest)).toThrow(/lacks SHA256SUMS/);

    const badHash = "a".repeat(64);
    for (const [label, content, pattern] of [
      ["malformed line", "not-a-valid-line\n", /malformed SHA256SUMS line/],
      ["parent traversal", `${badHash}  ../escape\n`, /invalid path/],
      ["absolute path", `${badHash}  /etc/passwd\n`, /invalid path/],
      ["duplicate path", `${badHash}  a.bin\n${badHash}  a.bin\n`, /duplicate path/],
      ["missing listed file", `${badHash}  a.bin\n${badHash}  missing.bin\n`, /lists missing file missing\.bin/],
    ]) {
      const checkDir = tempDir();
      writeFileSync(join(checkDir, "a.bin"), "alpha");
      writeFileSync(join(checkDir, MANIFEST_FILE), content);
      expect(() => verifyManifest(checkDir), label).toThrow(pattern);
    }
  });
});
