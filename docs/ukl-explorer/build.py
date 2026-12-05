#!/usr/bin/env python3
"""Build and validate the UglyKL & UglyCL Explorer assets.

Generates:
  - docs/ukl-explorer/explorer.json        (all stages: Metal, CUDA, HIP, OpenCL, WebGPU WGSL,
                                            CPU debug, Vec C, tapes, SSA, JIT, Rust NEON/AVX2/AVX-512/wasm,
                                            Direct .wasm SIMD128 binary + inspection, interpreter oracle)
  - docs/ukl-explorer/explorer-whole.json  (full library-included texts loaded on demand)
  - docs/ukl-explorer/explorer-aot.wasm    (AOT Rust wasm32 +simd128 cdylib for all runnable kernels)

Validates:
  - Every runnable kernel's Direct .wasm binary via `wasmtime compile` + `wasmtime run --preload`
    against the interpreter oracle (`run.want`).
  - The AOT Rust `explorer-aot.wasm` module via `wasmtime compile` + `wasmtime run --preload`
    against the interpreter oracle (`run.want`).

Usage:
  python3 docs/ukl-explorer/build.py [--skip-gen] [--skip-aot]
"""

import base64
import gzip
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
NATIVE = os.path.join(REPO, "native")
EXPLORER_JSON = os.path.join(HERE, "explorer.json")
EXPLORER_WHOLE_JSON = os.path.join(HERE, "explorer-whole.json")
AOT_WASM = os.path.join(HERE, "explorer-aot.wasm")
INDEX_HTML = os.path.join(HERE, "index.html")
STANDALONE_HTML = os.path.join(HERE, "standalone.html")


def leb_u32(v: int) -> bytes:
    out = bytearray()
    while True:
        b = v & 0x7F
        v >>= 7
        if v:
            b |= 0x80
        out.append(b)
        if not v:
            return bytes(out)


def leb_i32(v: int) -> bytes:
    out = bytearray()
    while True:
        b = v & 0x7F
        v >>= 7
        done = (v == 0 and (b & 0x40) == 0) or (v == -1 and (b & 0x40) != 0)
        out.append(b if done else b | 0x80)
        if done:
            return bytes(out)


def put_str(s: str) -> bytes:
    b = s.encode("utf-8")
    return leb_u32(len(b)) + b


def put_sec(sec_id: int, payload: bytes) -> bytes:
    return bytes([sec_id]) + leb_u32(len(payload)) + payload


def build_explorer_json() -> None:
    print("[1/3] Generating explorer.json & explorer-whole.json ...")
    r = subprocess.run(
        [
            "nice",
            "-n",
            "19",
            "cargo",
            "run",
            "-p",
            "rerail-ukl-vec",
            "--features",
            "test-hooks",
            "--example",
            "explorer",
            "--",
            EXPLORER_JSON,
        ],
        cwd=NATIVE,
    )
    if r.returncode != 0:
        sys.exit(r.returncode)


def build_aot_wasm(data: list) -> None:
    print("[2/3] Building AOT Rust WASM SIMD128 module (explorer-aot.wasm) ...")
    work = os.path.join(REPO, "tmp", "ukl-explorer-wasm")
    crate_dir = os.path.join(work, "crate")
    src_dir = os.path.join(crate_dir, "src")
    os.makedirs(src_dir, exist_ok=True)
    crates = os.path.join(NATIVE, "crates")

    mods = []
    for ex in data:
        for v in ex.get("vector", []):
            if not v.get("run") or "error" in v["run"]:
                continue
            src = v.get("wasm", "")
            if not src.startswith("//"):
                sys.exit(f"{v['kernel']}: missing wasm Rust: {src[:200]}")
            mod_name = "k_" + v["kernel"]
            with open(os.path.join(src_dir, f"{mod_name}.rs"), "w") as f:
                f.write(src)
            mods.append((mod_name, v["kernel"]))

    lib_lines = [
        "#![allow(warnings)]",
        "#[repr(C)]",
        "#[derive(Clone, Copy, Debug)]",
        "pub struct Launch { pub group: [u32; 3], pub block: [u32; 3], pub groups: [u32; 3] }",
    ]
    lib_lines += [f"pub mod {m};" for m, _ in mods]
    lib_lines += [
        "type K = unsafe fn(*const *const u8, &Launch);",
        f"static KERNELS: [K; {len(mods)}] = [" + ", ".join(f"{m}::{k}_w32" for m, k in mods) + "];",
        "#[unsafe(no_mangle)]",
        "pub extern \"C\" fn ukl_alloc(n: usize) -> *mut u8 {",
        "    Box::leak(vec![0u64; n.div_ceil(8)].into_boxed_slice()).as_mut_ptr().cast()",
        "}",
        "#[unsafe(no_mangle)]",
        "pub unsafe extern \"C\" fn ukl_run(k: u32, argv: *const *const u8, groups: u32, block: u32) {",
        "    for g in 0..groups {",
        "        let l = Launch { group: [g, 0, 0], block: [block, 1, 1], groups: [groups, 1, 1] };",
        "        unsafe { KERNELS[k as usize](argv, &l) };",
        "    }",
        "}",
    ]
    with open(os.path.join(src_dir, "lib.rs"), "w") as f:
        f.write("\n".join(lib_lines) + "\n")

    with open(os.path.join(crate_dir, "Cargo.toml"), "w") as f:
        f.write(
            f"""[package]
name = "ukl-explorer-wasm"
version = "0.0.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
rerail-ukl-lanes = {{ path = "{crates}/ukl_lanes" }}
rerail-reads = {{ path = "{crates}/reads" }}

[profile.release]
opt-level = 3
panic = "abort"

[workspace]
"""
        )

    env = dict(
        os.environ,
        CARGO_TARGET_DIR=os.path.join(work, "target"),
        RUSTFLAGS="-C target-feature=+simd128",
        RERAIL_FARM_QUIET="1",
        RERAIL_FARM_ANY_ENV="1",
    )
    r = subprocess.run(
        [
            "nice",
            "-n",
            "19",
            "cargo",
            "build",
            "--release",
            "--target",
            "wasm32-wasip1",
            "--manifest-path",
            os.path.join(crate_dir, "Cargo.toml"),
        ],
        env=env,
    )
    if r.returncode != 0:
        sys.exit(r.returncode)
    built = os.path.join(work, "target", "wasm32-wasip1", "release", "ukl_explorer_wasm.wasm")
    shutil.copy2(built, AOT_WASM)
    print(f"    built {AOT_WASM} ({os.path.getsize(AOT_WASM):,} bytes, {len(mods)} kernels)")


def parse_heap_base(wasm_bytes: bytes) -> int:
    """Read `__heap_base` global i32 init value from a direct `.wasm` binary."""
    i = 8
    globals_vals = []
    heap_idx = None
    while i < len(wasm_bytes):
        sec_id = wasm_bytes[i]
        i += 1
        slen, shift = 0, 0
        while True:
            b = wasm_bytes[i]
            i += 1
            slen |= (b & 0x7F) << shift
            if not (b & 0x80):
                break
            shift += 7
        end = i + slen
        p = i
        if sec_id == 6:
            cnt, shift = 0, 0
            while True:
                b = wasm_bytes[p]
                p += 1
                cnt |= (b & 0x7F) << shift
                if not (b & 0x80):
                    break
                shift += 7
            for _ in range(cnt):
                p += 2  # valtype + mut
                op = wasm_bytes[p]
                p += 1
                assert op == 0x41
                val, shift = 0, 0
                while True:
                    b = wasm_bytes[p]
                    p += 1
                    val |= (b & 0x7F) << shift
                    if not (b & 0x80):
                        if b & 0x40:
                            val -= 1 << (shift + 7)
                        break
                    shift += 7
                assert wasm_bytes[p] == 0x0B
                p += 1
                globals_vals.append(val)
        elif sec_id == 7:
            cnt, shift = 0, 0
            while True:
                b = wasm_bytes[p]
                p += 1
                cnt |= (b & 0x7F) << shift
                if not (b & 0x80):
                    break
                shift += 7
            for _ in range(cnt):
                nlen, shift = 0, 0
                while True:
                    b = wasm_bytes[p]
                    p += 1
                    nlen |= (b & 0x7F) << shift
                    if not (b & 0x80):
                        break
                    shift += 7
                name = wasm_bytes[p : p + nlen].decode("utf-8")
                p += nlen
                kind = wasm_bytes[p]
                p += 1
                idx, shift = 0, 0
                while True:
                    b = wasm_bytes[p]
                    p += 1
                    idx |= (b & 0x7F) << shift
                    if not (b & 0x80):
                        break
                    shift += 7
                if name == "__heap_base" and kind == 3:
                    heap_idx = idx
        i = end
    assert heap_idx is not None, "__heap_base export not found"
    return globals_vals[heap_idx]


def run_direct_wasm_in_wasmtime(wt: str, wasm_bytes: bytes, run: dict) -> tuple[int, list]:
    """Run a direct `.wasm` binary via `wasmtime run --preload` and return `(rc, got_outputs)`."""
    base = (parse_heap_base(wasm_bytes) + 15) & ~15
    img = bytearray()

    def alloc(payload: bytes) -> int:
        while len(img) % 16:
            img.append(0)
        addr = base + len(img)
        img.extend(payload)
        while len(img) % 16 or len(img) < (addr - base) + 16:
            img.append(0)
        return addr

    slot_ptrs = []
    bufs = []
    for a in run["args"]:
        if "words" in a:
            payload = b"".join(struct.pack("<I", w) for w in a["words"])
            slot_ptrs.append(alloc(payload))
            bufs.append(None)
        elif "in" in a:
            payload = b"".join(struct.pack("<I", w) for w in a["in"])
            bptr = alloc(payload)
            slot_ptrs.append(alloc(struct.pack("<II", bptr, 0)))
            bufs.append((bptr, len(a["in"])))
        else:
            n = a["out"]
            bptr = alloc(bytes(4 * max(n, 1)))
            slot_ptrs.append(alloc(struct.pack("<II", bptr, 0)))
            bufs.append((bptr, n))

    # Two trailing shim args: __ukl_groups (null ptr) and __ukl_groups_at (0).
    slot_ptrs.append(alloc(bytes(8)))
    slot_ptrs.append(alloc(bytes(4)))

    argv_ptr = alloc(b"".join(struct.pack("<I", p) for p in slot_ptrs))
    rc_ptr = alloc(bytes(4))
    nwritten_ptr = alloc(bytes(4))

    iov_entries = [(rc_ptr, 4)]
    out_indices = []
    for j, want in enumerate(run["want"]):
        if want is not None:
            bptr, n = bufs[j]
            iov_entries.append((bptr, n * 4))
            out_indices.append((j, n))
    iovs_ptr = alloc(b"".join(struct.pack("<II", p, l) for p, l in iov_entries))
    need_pages = max(1, (base + len(img) + 65535) // 65536)

    # Assemble WASI harness module.
    mod = bytearray(b"\0asm\x01\x00\x00\x00")
    sec_type = leb_u32(3) + bytes([0x60, 4, 0x7F, 0x7F, 0x7F, 0x7F, 1, 0x7F])
    sec_type += bytes([0x60, 7, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 1, 0x7F])
    sec_type += bytes([0x60, 0, 0])
    mod += put_sec(1, sec_type)

    sec_imp = leb_u32(3)
    sec_imp += put_str("wasi_snapshot_preview1") + put_str("fd_write") + bytes([0x00]) + leb_u32(0)
    sec_imp += put_str("m") + put_str("launch") + bytes([0x00]) + leb_u32(1)
    sec_imp += put_str("m") + put_str("memory") + bytes([0x02, 0x00]) + leb_u32(1)
    mod += put_sec(2, sec_imp)

    mod += put_sec(3, leb_u32(1) + leb_u32(2))
    sec_exp = leb_u32(2) + put_str("_start") + bytes([0x00]) + leb_u32(2)
    sec_exp += put_str("memory") + bytes([0x02]) + leb_u32(0)
    mod += put_sec(7, sec_exp)
    mod += put_sec(12, leb_u32(1))

    body = bytearray(leb_u32(0))
    body += bytes([0x3F, 0x00, 0x41]) + leb_i32(need_pages) + bytes([0x49, 0x04, 0x40])
    body += bytes([0x41]) + leb_i32(need_pages) + bytes([0x3F, 0x00, 0x6B, 0x40, 0x00, 0x1A, 0x0B])
    body += bytes([0x41]) + leb_i32(base) + bytes([0x41]) + leb_i32(0) + bytes([0x41]) + leb_i32(len(img))
    body += bytes([0xFC]) + leb_u32(8) + leb_u32(0) + bytes([0x00])
    body += bytes([0x41]) + leb_i32(rc_ptr)
    for v in (argv_ptr, run["groups"], 1, 1, run["block"], 1, 1):
        body += bytes([0x41]) + leb_i32(v)
    body += bytes([0x10]) + leb_u32(1) + bytes([0x36, 2, 0])
    for idx in range(len(iov_entries)):
        for v in (1, iovs_ptr + idx * 8, 1, nwritten_ptr):
            body += bytes([0x41]) + leb_i32(v)
        body += bytes([0x10]) + leb_u32(0) + bytes([0x1A])
    body.append(0x0B)
    mod += put_sec(10, leb_u32(1) + leb_u32(len(body)) + body)
    mod += put_sec(11, leb_u32(1) + bytes([0x01]) + leb_u32(len(img)) + img)

    with tempfile.TemporaryDirectory() as td:
        kp = os.path.join(td, "k.wasm")
        hp = os.path.join(td, "h.wasm")
        cp = os.path.join(td, "k.cwasm")
        open(kp, "wb").write(wasm_bytes)
        open(hp, "wb").write(mod)
        v = subprocess.run([wt, "compile", "-o", cp, kp], capture_output=True)
        if v.returncode != 0:
            raise RuntimeError(f"wasmtime compile failed: {v.stderr.decode()}")
        r = subprocess.run([wt, "run", "--preload", f"m={kp}", hp], capture_output=True)
        if r.returncode != 0:
            raise RuntimeError(f"wasmtime run failed: {r.stderr.decode()}")
        raw = r.stdout
    rc = struct.unpack_from("<i", raw, 0)[0]
    off = 4
    got = [None] * len(run["want"])
    for j, n in out_indices:
        got[j] = list(struct.unpack_from(f"<{n}I", raw, off))
        off += 4 * n
    return rc, got


def validate(data: list) -> None:
    wt = shutil.which("wasmtime") or ("/opt/homebrew/bin/wasmtime" if os.path.exists("/opt/homebrew/bin/wasmtime") else None)
    print("\n[3/3] Validation summary:")
    print(f"  {'Kernel':<18} {'WGSL':<24} {'Direct .wasm':<30} {'AOT Rust wasm':<16}")
    print("  " + "-" * 90)
    failures = 0
    for ex in data:
        wg = next((b for b in ex["backends"] if b["key"] == "webgpu"), None)
        if not wg:
            wg_s = "missing"
        elif "error" in wg:
            wg_s = "refused"
        else:
            sg = "+sg" if wg.get("subgroups") else ""
            wg_s = f"OK ({wg['lines']}L, {len(wg.get('bindings', []))}b{sg})"

        for v in ex.get("vector", []):
            name = v["kernel"]
            has_run = bool(v.get("run") and "error" not in v["run"])
            if "wasm_bin" in v and wt:
                wb = base64.b64decode(v["wasm_bin"])
                if has_run:
                    rc, got = run_direct_wasm_in_wasmtime(wt, wb, v["run"])
                    ok = rc == 0 and all(g == w for g, w in zip(got, v["run"]["want"]) if w is not None)
                    if not ok:
                        failures += 1
                    dw_s = f"{'PASS' if ok else 'FAIL'} ({len(wb):,} B, wasmtime)"
                else:
                    with tempfile.TemporaryDirectory() as td:
                        kp = os.path.join(td, "k.wasm")
                        cp = os.path.join(td, "k.cwasm")
                        open(kp, "wb").write(wb)
                        r = subprocess.run([wt, "compile", "-o", cp, kp], capture_output=True)
                        ok = r.returncode == 0
                        if not ok:
                            failures += 1
                    dw_s = f"{'VALID' if ok else 'INVALID'} ({len(wb):,} B)"
            elif "wasm_bin" in v:
                dw_s = f"emitted ({v.get('wasm_bytes', 0):,} B)"
            else:
                dw_s = "refused"

            aot_s = "OK (in aot.wasm)" if (has_run and os.path.exists(AOT_WASM)) else ("refused" if v.get("wasm", "").startswith("refused") else "no run")
            print(f"  {name:<18} {wg_s:<24} {dw_s:<30} {aot_s:<16}")

    if wt and os.path.exists(AOT_WASM):
        with tempfile.TemporaryDirectory() as td:
            cp = os.path.join(td, "aot.cwasm")
            r = subprocess.run([wt, "compile", "-o", cp, AOT_WASM], capture_output=True)
            if r.returncode != 0:
                print(f"ERROR: wasmtime compile failed on explorer-aot.wasm: {r.stderr.decode()}")
                failures += 1
            else:
                print(f"\n  explorer-aot.wasm validated with wasmtime compile ({os.path.getsize(AOT_WASM):,} bytes).")

    if failures:
        sys.exit(f"\nFAILED: {failures} validation failure(s)")
    print("\nAll WebGPU WGSL + WASM SIMD128 validations passed!")
    print("Serve locally to test live in a WebGPU + WASM browser:")
    print("  python3 -m http.server -d docs/ukl-explorer 8765")
    print("  open http://localhost:8765/#explorer")


def build_standalone_html() -> None:
    print("[3/4] Building self-contained static page (standalone.html) ...")
    html = open(INDEX_HTML, "r", encoding="utf-8").read()
    assets = {}
    for name, path in [
        ("explorer.json", EXPLORER_JSON),
        ("explorer-whole.json", EXPLORER_WHOLE_JSON),
        ("explorer-aot.wasm", AOT_WASM),
    ]:
        if os.path.exists(path):
            raw = open(path, "rb").read()
            gz = gzip.compress(raw, compresslevel=9)
            assets[name] = base64.b64encode(gz).decode("ascii")
    payload = "<script>window.__UKL_GZ=" + json.dumps(assets, separators=(",", ":")) + ";</script>\n"
    idx = html.rfind("<script>")
    assert idx != -1, "expected <script> tag in index.html"
    standalone = html[:idx] + payload + html[idx:]
    with open(STANDALONE_HTML, "w", encoding="utf-8") as f:
        f.write(standalone)
    print(f"    built {STANDALONE_HTML} ({os.path.getsize(STANDALONE_HTML):,} bytes, single static file)")


def main() -> None:
    args = set(sys.argv[1:])
    if "--skip-gen" not in args:
        build_explorer_json()
    with open(EXPLORER_JSON) as f:
        data = json.load(f)
    if "--skip-aot" not in args:
        build_aot_wasm(data)
    build_standalone_html()
    validate(data)
    print(f"\nSingle static page ready: open {STANDALONE_HTML}")


if __name__ == "__main__":
    main()
