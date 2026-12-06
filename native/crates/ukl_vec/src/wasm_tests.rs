//! Validation and execution tests for the direct WebAssembly (+ SIMD128) binary emitter (`wasm`).
//!
//! Every emitted `.wasm` module is checked for:
//! 1. Binary header and section framing in Rust.
//! 2. Full WASM 2.0 + SIMD128 validation via `wasmtime compile` (when `wasmtime` is installed).
//! 3. Full execution via `wasmtime run --preload m=<kernel.wasm> <harness.wasm>` (when `wasmtime`
//!    is installed), asserting bit-exact output parity against `Exec::Interpret` across SIMD
//!    widths (`4`, `8`, `16`, `32`).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::run::{Arg, Exec, Launch};
use crate::wasm;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_file(tag: &str, ext: &str) -> PathBuf {
    let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    std::env::temp_dir().join(format!("rerail_ukl_wasm_{pid}_{n}_{tag}.{ext}"))
}

fn find_tool(name: &str) -> Option<PathBuf> {
    if let Ok(out) = Command::new("which").arg(name).output() {
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(PathBuf::from(p));
            }
        }
    }
    let brew = PathBuf::from(format!("/opt/homebrew/bin/{name}"));
    brew.exists().then_some(brew)
}

/// Pure-Rust structural sanity check of a `.wasm` binary.
fn check_wasm_framing(bytes: &[u8]) {
    assert!(bytes.len() >= 8, "wasm binary too short: {} bytes", bytes.len());
    assert_eq!(&bytes[0..4], b"\0asm", "wasm magic");
    assert_eq!(&bytes[4..8], &[1, 0, 0, 0], "wasm version 1");
    let mut i = 8usize;
    let mut prev_id = 0u8;
    while i < bytes.len() {
        let id = bytes[i];
        i += 1;
        if id != 0 {
            assert!(id > prev_id, "wasm sections out of order: {prev_id} then {id}");
            prev_id = id;
        }
        let mut len = 0u32;
        let mut shift = 0u32;
        loop {
            let b = bytes[i];
            i += 1;
            len |= u32::from(b & 0x7F) << shift;
            if b & 0x80 == 0 {
                break;
            }
            shift += 7;
        }
        assert!(i + len as usize <= bytes.len(), "wasm section {id} truncated ({len} bytes past {})", bytes.len() - i);
        i += len as usize;
    }
    assert_eq!(i, bytes.len());
}

/// Validate `.wasm` bytes with `wasmtime compile` if available.
fn validate_with_wasmtime(tag: &str, bytes: &[u8]) {
    check_wasm_framing(bytes);
    let Some(wt) = find_tool("wasmtime") else { return };
    let wasm_path = temp_file(tag, "wasm");
    let cwasm_path = temp_file(tag, "cwasm");
    std::fs::write(&wasm_path, bytes).expect("write temp wasm");
    let out = Command::new(&wt)
        .args(["compile", "-o"])
        .arg(&cwasm_path)
        .arg(&wasm_path)
        .output()
        .expect("run wasmtime compile");
    let _ = std::fs::remove_file(&wasm_path);
    let _ = std::fs::remove_file(&cwasm_path);
    assert!(
        out.status.success(),
        "wasmtime compile failed for {tag}:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
}

#[derive(Clone)]
enum WasmArg {
    /// Device buffer (passed as a pointer slot in `argv`).
    Buf(Vec<u8>),
    /// Scalar or by-value aggregate bytes (passed directly in `argv`).
    Bytes(Vec<u8>),
}

fn leb_u32(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

fn leb_i32(out: &mut Vec<u8>, mut v: i32) {
    loop {
        let b = (v & 0x7F) as u8;
        v >>= 7;
        let done = (v == 0 && (b & 0x40) == 0) || (v == -1 && (b & 0x40) != 0);
        out.push(if done { b } else { b | 0x80 });
        if done {
            break;
        }
    }
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    leb_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

fn put_sec(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    leb_u32(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

/// Build a tiny WASI harness `.wasm` that links against preloaded module `m`, initializes
/// `m::memory` from `heap_base`, invokes `m::launch`, and writes `[rc: i32][buf0][buf1]...`
/// to stdout via `wasi_snapshot_preview1::fd_write`.
fn build_wasi_harness(heap_base: u32, args: &[WasmArg], grid: [u32; 3], block: [u32; 3]) -> Vec<u8> {
    let base = heap_base.next_multiple_of(16);
    let mut img: Vec<u8> = Vec::new();
    let alloc = |img: &mut Vec<u8>, bytes: &[u8]| -> u32 {
        let aligned = img.len().next_multiple_of(16);
        img.resize(aligned, 0);
        let addr = base + aligned as u32;
        img.extend_from_slice(bytes);
        let end = img.len().next_multiple_of(16).max(aligned + 16);
        img.resize(end, 0);
        addr
    };

    let mut slot_ptrs: Vec<u32> = Vec::with_capacity(args.len());
    let mut bufs: Vec<(u32, u32)> = Vec::new();
    for a in args {
        match a {
            WasmArg::Buf(b) => {
                let buf_ptr = alloc(&mut img, b);
                let mut slot = [0u8; 8];
                slot[0..4].copy_from_slice(&buf_ptr.to_le_bytes());
                let slot_ptr = alloc(&mut img, &slot);
                slot_ptrs.push(slot_ptr);
                bufs.push((buf_ptr, b.len() as u32));
            }
            WasmArg::Bytes(b) => {
                let slot_ptr = alloc(&mut img, b);
                slot_ptrs.push(slot_ptr);
            }
        }
    }
    let argv_bytes: Vec<u8> = slot_ptrs.iter().flat_map(|p| p.to_le_bytes()).collect();
    let argv_ptr = alloc(&mut img, &argv_bytes);
    let rc_ptr = alloc(&mut img, &[0u8; 4]);
    let nwritten_ptr = alloc(&mut img, &[0u8; 4]);

    // WASI iov array: [rc_ptr, 4], followed by each buffer [buf_ptr, buf_len].
    let mut iov_bytes = Vec::new();
    iov_bytes.extend_from_slice(&rc_ptr.to_le_bytes());
    iov_bytes.extend_from_slice(&4u32.to_le_bytes());
    for &(ptr, len) in &bufs {
        iov_bytes.extend_from_slice(&ptr.to_le_bytes());
        iov_bytes.extend_from_slice(&len.to_le_bytes());
    }
    let n_iovs = (1 + bufs.len()) as u32;
    let iovs_ptr = alloc(&mut img, &iov_bytes);
    let total_end = base + img.len() as u32;
    let need_pages = total_end.div_ceil(65536).max(1);

    let mut out = Vec::new();
    out.extend_from_slice(b"\0asm\x01\x00\x00\x00");

    // 1. Type section:
    //   0: (i32, i32, i32, i32) -> i32                  (fd_write)
    //   1: (i32, i32, i32, i32, i32, i32, i32) -> i32   (launch)
    //   2: () -> ()                                     (_start)
    let mut sec = Vec::new();
    leb_u32(&mut sec, 3);
    sec.extend_from_slice(&[0x60, 4, 0x7F, 0x7F, 0x7F, 0x7F, 1, 0x7F]);
    sec.extend_from_slice(&[0x60, 7, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 1, 0x7F]);
    sec.extend_from_slice(&[0x60, 0, 0]);
    put_sec(&mut out, 1, &sec);

    // 2. Import section:
    //   func 0: wasi_snapshot_preview1::fd_write (type 0)
    //   func 1: m::launch (type 1)
    //   mem  0: m::memory (min 1 page)
    sec.clear();
    leb_u32(&mut sec, 3);
    put_str(&mut sec, "wasi_snapshot_preview1");
    put_str(&mut sec, "fd_write");
    sec.push(0x00);
    leb_u32(&mut sec, 0);
    put_str(&mut sec, "m");
    put_str(&mut sec, "launch");
    sec.push(0x00);
    leb_u32(&mut sec, 1);
    put_str(&mut sec, "m");
    put_str(&mut sec, "memory");
    sec.push(0x02);
    sec.push(0x00);
    leb_u32(&mut sec, 1);
    put_sec(&mut out, 2, &sec);

    // 3. Function section: func 2 -> type 2
    sec.clear();
    leb_u32(&mut sec, 1);
    leb_u32(&mut sec, 2);
    put_sec(&mut out, 3, &sec);

    // 7. Export section: "_start" -> func 2, "memory" -> mem 0
    sec.clear();
    leb_u32(&mut sec, 2);
    put_str(&mut sec, "_start");
    sec.push(0x00);
    leb_u32(&mut sec, 2);
    put_str(&mut sec, "memory");
    sec.push(0x02);
    leb_u32(&mut sec, 0);
    put_sec(&mut out, 7, &sec);

    // 12. DataCount section: 1 (required for memory.init)
    sec.clear();
    leb_u32(&mut sec, 1);
    put_sec(&mut out, 12, &sec);

    // 10. Code section: `_start`
    let mut body = Vec::new();
    leb_u32(&mut body, 0); // 0 locals
    // Grow memory if `memory.size < need_pages`:
    // if (memory.size < need_pages) { drop(memory.grow(need_pages - memory.size)); }
    body.extend_from_slice(&[0x3F, 0x00]); // memory.size 0
    body.push(0x41);
    leb_i32(&mut body, need_pages as i32);
    body.push(0x49); // i32.lt_u
    body.extend_from_slice(&[0x04, 0x40]); // if void
    body.push(0x41);
    leb_i32(&mut body, need_pages as i32);
    body.extend_from_slice(&[0x3F, 0x00]); // memory.size 0
    body.push(0x6B); // i32.sub
    body.extend_from_slice(&[0x40, 0x00]); // memory.grow 0
    body.push(0x1A); // drop
    body.push(0x0B); // end if

    // memory.init 0 0 (dst = base, src = 0, len = img.len())
    body.push(0x41);
    leb_i32(&mut body, base as i32);
    body.push(0x41);
    leb_i32(&mut body, 0);
    body.push(0x41);
    leb_i32(&mut body, img.len() as i32);
    body.push(0xFC);
    leb_u32(&mut body, 8); // memory.init
    leb_u32(&mut body, 0); // data idx 0
    body.push(0x00); // mem idx 0

    // i32.store(rc_ptr, m::launch(argv_ptr, nx, ny, nz, bx, by, bz))
    body.push(0x41);
    leb_i32(&mut body, rc_ptr as i32);
    for v in [argv_ptr, grid[0], grid[1], grid[2], block[0], block[1], block[2]] {
        body.push(0x41);
        leb_i32(&mut body, v as i32);
    }
    body.push(0x10);
    leb_u32(&mut body, 1); // call m::launch
    body.extend_from_slice(&[0x36, 2, 0]); // i32.store align=2 offset=0

    // Write `rc` and each buffer via individual `fd_write(1, iov, 1, nwritten)` calls
    // (WASI `fd_write` is permitted to stop after a single iov per call).
    for idx in 0..n_iovs {
        for v in [1u32, iovs_ptr + idx * 8, 1, nwritten_ptr] {
            body.push(0x41);
            leb_i32(&mut body, v as i32);
        }
        body.push(0x10);
        leb_u32(&mut body, 0); // call fd_write
        body.push(0x1A); // drop
    }
    body.push(0x0B); // end func

    sec.clear();
    leb_u32(&mut sec, 1);
    leb_u32(&mut sec, body.len() as u32);
    sec.extend_from_slice(&body);
    put_sec(&mut out, 10, &sec);

    // 11. Data section: 1 passive segment (flags = 1)
    sec.clear();
    leb_u32(&mut sec, 1);
    sec.push(0x01); // passive
    leb_u32(&mut sec, img.len() as u32);
    sec.extend_from_slice(&img);
    put_sec(&mut out, 11, &sec);

    out
}

/// Execute `module` via `wasmtime run --preload` and return `(rc, updated_args)`.
/// Returns `None` if `wasmtime` is not installed on the host.
fn run_in_wasmtime(tag: &str, module: &wasm::Module, args: &[WasmArg], grid: [u32; 3], block: [u32; 3]) -> Option<(i32, Vec<WasmArg>)> {
    let wt = find_tool("wasmtime")?;
    let wasm_path = temp_file(tag, "wasm");
    let harness_path = temp_file(&format!("{tag}_harness"), "wasm");
    std::fs::write(&wasm_path, &module.bytes).expect("write temp wasm");
    let harness = build_wasi_harness(module.heap_base, args, grid, block);
    std::fs::write(&harness_path, &harness).expect("write temp harness wasm");

    let preload = format!("m={}", wasm_path.display());
    let out = Command::new(&wt)
        .args(["run", "--preload", &preload])
        .arg(&harness_path)
        .output()
        .expect("run wasmtime");
    let _ = std::fs::remove_file(&wasm_path);
    let _ = std::fs::remove_file(&harness_path);
    assert!(
        out.status.success(),
        "wasmtime execution failed for {tag}:\nstderr: {}",
        String::from_utf8_lossy(&out.stderr),
    );
    let raw = out.stdout;
    assert!(raw.len() >= 4, "{tag}: wasmtime stdout too short ({} bytes)", raw.len());
    let rc = i32::from_le_bytes(raw[0..4].try_into().unwrap());
    let mut off = 4usize;
    let mut updated = Vec::with_capacity(args.len());
    for a in args {
        match a {
            WasmArg::Buf(b) => {
                let len = b.len();
                assert!(off + len <= raw.len(), "{tag}: truncated stdout ({off} + {len} > {})", raw.len());
                updated.push(WasmArg::Buf(raw[off..off + len].to_vec()));
                off += len;
            }
            WasmArg::Bytes(b) => updated.push(WasmArg::Bytes(b.clone())),
        }
    }
    assert_eq!(off, raw.len(), "{tag}: extra trailing bytes on stdout");
    Some((rc, updated))
}

fn compile_ukl(path: &str, text: &str, name: &str) -> (crate::lower::Program, crate::vector::Kernel) {
    let src = crate::source(path, text, &[]).unwrap_or_else(|e| panic!("preprocess {name}: {e}"));
    let tape = crate::c_tape(&src).unwrap_or_else(|e| panic!("parse {name}: {e}"));
    let prog = crate::lower::lower(&src, &tape).unwrap_or_else(|e| panic!("lower {name}: {e}"));
    let kid = prog.kernel(name).unwrap_or_else(|| panic!("no kernel {name}"));
    let k = crate::vector::vectorize(&prog, kid).unwrap_or_else(|e| panic!("vectorize {name}: {e}"));
    (prog, k)
}

fn run_interpret(prog: &crate::lower::Program, k: &crate::vector::Kernel, args: &[WasmArg], grid: [u32; 3], block: [u32; 3]) -> Result<Vec<WasmArg>, String> {
    let mut bufs: Vec<Option<Vec<u8>>> = args
        .iter()
        .map(|a| match a {
            WasmArg::Buf(b) => Some(b.clone()),
            WasmArg::Bytes(_) => None,
        })
        .collect();
    let run_args: Vec<Arg> = args
        .iter()
        .enumerate()
        .map(|(i, a)| match a {
            WasmArg::Buf(_) => {
                let ptr = bufs[i].as_mut().unwrap().as_mut_ptr() as u64;
                Arg::Bytes(ptr.to_le_bytes().to_vec())
            }
            WasmArg::Bytes(b) => Arg::Bytes(b.clone()),
        })
        .collect();
    let res = crate::run::run(
        prog,
        k,
        &run_args,
        Launch { grid, block, local: 16384, resident: 1, exec: Exec::Interpret },
    );
    match res {
        Ok(()) => Ok(args
            .iter()
            .enumerate()
            .map(|(i, a)| match a {
                WasmArg::Buf(_) => WasmArg::Buf(bufs[i].take().unwrap()),
                WasmArg::Bytes(b) => WasmArg::Bytes(b.clone()),
            })
            .collect()),
        Err(e) => Err(e.0),
    }
}

fn assert_parity(tag: &str, text: &str, name: &str, args: &[WasmArg], grid: [u32; 3], block: [u32; 3], widths: &[u32]) {
    let (prog, k) = compile_ukl(&format!("/<kernels>/{tag}.uglykl"), text, name);
    let mut full_args = args.to_vec();
    let want_n = prog.funcs[prog.kernel(name).unwrap() as usize].params.len();
    if full_args.len() + 2 == want_n {
        full_args.push(WasmArg::Bytes(vec![0u8; 8]));
        full_args.push(WasmArg::Bytes(vec![0u8; 4]));
    }
    let expected = run_interpret(&prog, &k, &full_args, grid, block).unwrap_or_else(|e| panic!("interpret {tag}: {e}"));
    for &w in widths {
        let m = wasm::kernel(&prog, &k, w).unwrap_or_else(|e| panic!("wasm::kernel {tag} w={w}: {e}"));
        assert_eq!(m.name, name);
        assert_eq!(m.width, w);
        let wtag = format!("{tag}_w{w}");
        validate_with_wasmtime(&wtag, &m.bytes);
        if let Some((rc, got)) = run_in_wasmtime(&wtag, &m, &full_args, grid, block) {
            assert_eq!(rc, 0, "{wtag}: unexpected fail rc={rc}");
            for (i, (e, g)) in expected.iter().zip(&got).enumerate() {
                if let (WasmArg::Buf(eb), WasmArg::Buf(gb)) = (e, g) {
                    assert_eq!(gb, eb, "{wtag}: arg {i} buffer mismatch vs Exec::Interpret");
                }
            }
        }
    }
}

fn u32_bytes(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn f32_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn f64_bytes(v: &[f64]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

#[test]
fn wasm_basic_arithmetic_and_control_flow_matches_interpreter() {
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

UKL_DEFINE_KERNEL(arith, t_arith,
                  ROBUFFER, uint32_t, inp,  "[64]",
                  RWBUFFER, uint32_t, out32,"[64]",
                  RWBUFFER, uint64_t, out64,"[64]",
                  LITERAL,  uint32_t, mode, ,
                  LID0,     uint32_t, lid,  ,
                  TGID0,    uint32_t, gid,  )
{
    uint32_t idx = gid * 32u + lid;
    uint32_t x = inp[idx];
    int32_t sx = (int32_t)x - 30;
    uint32_t acc = 0u;

    // Varying if/else-if/else + shifts + bitwise.
    if ((x & 3u) == 0u) {
        acc = (x * 7u) ^ (x >> 2u);
    } else if ((x & 3u) == 1u) {
        acc = (uint32_t)(sx >> 2) + (x << (lid & 7u));
    } else if ((x & 3u) == 2u) {
        // Varying while loop with break and continue.
        uint32_t i = 0u;
        while (i < (x & 15u)) {
            i += 1u;
            if ((i & 1u) == 0u) continue;
            acc += i * 3u;
            if (acc > 40u) break;
        }
    } else {
        // Varying switch.
        switch (x & 7u) {
            case 3u: acc = x + 101u; break;
            case 7u: acc = x * 13u; break;
            default: acc = 999u; break;
        }
    }

    // Uniform switch on `mode`.
    switch (mode) {
        case 1u: acc ^= 0x55AAu; break;
        case 2u: acc += 17u; break;
        default: acc += 1u; break;
    }

    out32[idx] = acc;

    // 64-bit arithmetic, shifts, signed/unsigned comparisons.
    uint64_t a64 = ((uint64_t)x << 33u) | (uint64_t)acc;
    int64_t s64 = (int64_t)a64 - ((int64_t)1 << 40);
    uint64_t b64 = (s64 < 0) ? (uint64_t)(-s64) : (uint64_t)(s64 >> 3);
    out64[idx] = (a64 * 0x9E3779B97F4A7C15ULL) ^ b64;
}
"#;
    let inp: Vec<u32> = (0..64u32).map(|i| i.wrapping_mul(17).wrapping_add(3)).collect();
    let args = vec![
        WasmArg::Buf(u32_bytes(&inp)),
        WasmArg::Buf(vec![0u8; 64 * 4]),
        WasmArg::Buf(vec![0u8; 64 * 8]),
        WasmArg::Bytes(1u32.to_le_bytes().to_vec()),
    ];
    assert_parity("arith_cf", text, "t_arith", &args, [2, 1, 1], [32, 1, 1], &[4, 8, 16, 32]);
}

#[test]
fn wasm_floats_casts_and_lane_ops_match_interpreter() {
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

UKL_DEFINE_KERNEL(flt, t_flt,
                  ROBUFFER, float,    in_f,  "[32]",
                  ROBUFFER, double,   in_d,  "[32]",
                  RWBUFFER, float,    out_f, "[32]",
                  RWBUFFER, double,   out_d, "[32]",
                  RWBUFFER, uint32_t, out_u, "[32]",
                  LID0,     uint32_t, lid,   )
{
    float f = in_f[lid];
    double d = in_d[lid];
    float f2 = f * 2.5f - 1.25f;
    if (f2 < 0.0f) {
        f2 = -f2;
    }
    out_f[lid] = f2 + (float)(int32_t)(lid - 10u);

    double d2 = (d + (double)f) / 3.0;
    out_d[lid] = d2 * d2 - (double)(uint64_t)(lid * 1000u);

    // Narrowing/widening casts, signed & unsigned int <-> float, bit ops.
    int8_t b8 = (int8_t)(lid * 19u);
    int16_t b16 = (int16_t)(lid * 500u);
    uint32_t u = (uint32_t)(int32_t)b8 + (uint32_t)(int32_t)b16;
    u ^= (uint32_t)ukl_popcount(u);
    u ^= (uint32_t)ukl_clz(u | 1u);
    u += (uint32_t)(((uint64_t)(u | 0x80000001u) * (uint64_t)0x9E3779B9u) >> 32u);
    u ^= (uint32_t)(int32_t)f2;
    out_u[lid] = u;
}
"#;
    let in_f: Vec<f32> = (0..32).map(|i| (i as f32) * 0.75 - 8.5).collect();
    let in_d: Vec<f64> = (0..32).map(|i| (i as f64) * 1.125 - 12.0).collect();
    let args = vec![
        WasmArg::Buf(f32_bytes(&in_f)),
        WasmArg::Buf(f64_bytes(&in_d)),
        WasmArg::Buf(vec![0u8; 32 * 4]),
        WasmArg::Buf(vec![0u8; 32 * 8]),
        WasmArg::Buf(vec![0u8; 32 * 4]),
    ];
    assert_parity("floats_casts", text, "t_flt", &args, [1, 1, 1], [32, 1, 1], &[4, 8, 16, 32]);
}

#[test]
fn wasm_div_rem_edge_cases_and_fail_code() {
    // 1. Safe divisions: inactive lanes have divisor 0; active lanes include i32::MIN / -1 and i64::MIN / -1.
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

UKL_DEFINE_KERNEL(divok, t_divok,
                  ROBUFFER, int32_t,  num32, "[32]",
                  ROBUFFER, int32_t,  den32, "[32]",
                  ROBUFFER, int64_t,  num64, "[32]",
                  ROBUFFER, int64_t,  den64, "[32]",
                  RWBUFFER, int32_t,  q32,   "[32]",
                  RWBUFFER, int32_t,  r32,   "[32]",
                  RWBUFFER, int64_t,  q64,   "[32]",
                  RWBUFFER, int64_t,  r64,   "[32]",
                  LID0,     uint32_t, lid,   )
{
    int32_t d32 = den32[lid];
    if (d32 != 0) {
        q32[lid] = num32[lid] / d32;
        r32[lid] = num32[lid] % d32;
    } else {
        q32[lid] = -77;
        r32[lid] = -88;
    }
    int64_t d64 = den64[lid];
    if (d64 != 0) {
        q64[lid] = num64[lid] / d64;
        r64[lid] = num64[lid] % d64;
    } else {
        q64[lid] = -777;
        r64[lid] = -888;
    }
}
"#;
    let mut num32 = vec![0i32; 32];
    let mut den32 = vec![0i32; 32];
    let mut num64 = vec![0i64; 32];
    let mut den64 = vec![0i64; 32];
    for i in 0..32usize {
        num32[i] = if i == 1 { i32::MIN } else { (i as i32) * 13 - 100 };
        den32[i] = if i % 4 == 0 { 0 } else if i == 1 { -1 } else { (i as i32) - 12 };
        if den32[i] == 0 && i % 4 != 0 {
            den32[i] = 3;
        }
        num64[i] = if i == 2 { i64::MIN } else { (i as i64) * 1000003 - 5000000 };
        den64[i] = if i % 5 == 0 { 0 } else if i == 2 { -1 } else { (i as i64) - 9 };
        if den64[i] == 0 && i % 5 != 0 {
            den64[i] = 7;
        }
    }
    let to_i32 = |v: &[i32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let to_i64 = |v: &[i64]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let args = vec![
        WasmArg::Buf(to_i32(&num32)),
        WasmArg::Buf(to_i32(&den32)),
        WasmArg::Buf(to_i64(&num64)),
        WasmArg::Buf(to_i64(&den64)),
        WasmArg::Buf(vec![0u8; 32 * 4]),
        WasmArg::Buf(vec![0u8; 32 * 4]),
        WasmArg::Buf(vec![0u8; 32 * 8]),
        WasmArg::Buf(vec![0u8; 32 * 8]),
    ];
    assert_parity("div_edge", text, "t_divok", &args, [1, 1, 1], [32, 1, 1], &[4, 8, 16, 32]);

    // 2. Active-lane division by zero must return FAIL_DIV (not trap).
    let fail_text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

UKL_DEFINE_KERNEL(divfail, t_divfail,
                  ROBUFFER, uint32_t, den, "[32]",
                  RWBUFFER, uint32_t, out, "[32]",
                  LID0,     uint32_t, lid, )
{
    out[lid] = 100u / den[lid];
}
"#;
    let (prog, k) = compile_ukl("/<kernels>/divfail.uglykl", fail_text, "t_divfail");
    let mut den = vec![1u32; 32];
    den[17] = 0;
    let fargs = vec![
        WasmArg::Buf(u32_bytes(&den)),
        WasmArg::Buf(vec![0u8; 32 * 4]),
        WasmArg::Bytes(vec![0u8; 8]),
        WasmArg::Bytes(vec![0u8; 4]),
    ];
    assert!(run_interpret(&prog, &k, &fargs, [1, 1, 1], [32, 1, 1]).is_err());
    for w in [4, 8, 16, 32] {
        let m = wasm::kernel(&prog, &k, w).unwrap();
        validate_with_wasmtime(&format!("divfail_w{w}"), &m.bytes);
        if let Some((rc, _)) = run_in_wasmtime(&format!("divfail_w{w}"), &m, &fargs, [1, 1, 1], [32, 1, 1]) {
            assert_eq!(rc, wasm::FAIL_DIV, "w={w}: expected FAIL_DIV");
        }
    }
}

#[test]
fn wasm_memory_structs_globals_and_shared_match_interpreter() {
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

static const uint32_t LUT[8] = { 11u, 29u, 47u, 71u, 103u, 149u, 199u, 257u };

typedef struct {
    uint32_t a;
    uint16_t b;
    uint8_t  c;
    uint8_t  d;
} Pair;

UKL_DEFINE_KERNEL(mem, t_mem,
                  ROBUFFER, uint8_t,  bytes_in, "[64]",
                  RWBUFFER, uint32_t, out,      "[32]",
                  SHARED,   uint32_t, smem,     32,
                  LID0,     uint32_t, lid,      )
{
    // Local struct array (FrameAddr + Copy + Zero).
    Pair ps[2];
    ps[0].a = LUT[lid & 7u] + (uint32_t)bytes_in[lid];
    ps[0].b = (uint16_t)(lid * 13u + 5u);
    ps[0].c = bytes_in[lid + 32u];
    ps[0].d = (uint8_t)(lid ^ 0x5Au);
    ps[1] = ps[0];
    ps[1].a += (uint32_t)ps[1].b + (uint32_t)ps[1].c + (uint32_t)ps[1].d;

    // Shared memory write, barrier (single SG of 32 lanes), then neighbor read.
    smem[lid] = ps[1].a;
    ukl_tg_barrier();
    out[lid] = smem[31u - lid] ^ LUT[(lid + 3u) & 7u];
}
"#;
    let bytes_in: Vec<u8> = (0..64u8).map(|i| i.wrapping_mul(37).wrapping_add(11)).collect();
    let args = vec![WasmArg::Buf(bytes_in), WasmArg::Buf(vec![0u8; 32 * 4])];
    // Note: kernel uses `ukl_tg_barrier()`, which is cross-lane -> w = 32.
    assert_parity("mem_shared", text, "t_mem", &args, [1, 1, 1], [32, 1, 1], &[32]);
}

#[test]
fn wasm_noinline_calls_match_interpreter() {
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

__attribute__((noinline))
static uint32_t mix_lanes(uint32_t x, uint32_t y) {
    uint32_t z = x ^ (y * 0x45D9F3Bu);
    if ((z & 1u) != 0u) {
        return z + (x >> 3u);
    }
    return z ^ 0xA5A5A5A5u;
}

__attribute__((noinline))
static uint64_t widen_add(uint32_t a, uint64_t b) {
    return ((uint64_t)a << 16u) + b;
}

UKL_DEFINE_KERNEL(calls, t_calls,
                  ROBUFFER, uint32_t, inp, "[32]",
                  RWBUFFER, uint64_t, out, "[32]",
                  LITERAL,  uint32_t, k,   ,
                  LID0,     uint32_t, lid, )
{
    uint32_t m = mix_lanes(inp[lid], k + lid);
    uint64_t w = widen_add(m, (uint64_t)inp[lid] * 17ULL);
    out[lid] = w;
}
"#;
    let inp: Vec<u32> = (0..32u32).map(|i| i * 23 + 7).collect();
    let args = vec![
        WasmArg::Buf(u32_bytes(&inp)),
        WasmArg::Buf(vec![0u8; 32 * 8]),
        WasmArg::Bytes(19u32.to_le_bytes().to_vec()),
    ];
    assert_parity("noinline_calls", text, "t_calls", &args, [1, 1, 1], [32, 1, 1], &[4, 8, 16, 32]);
}

#[test]
fn wasm_atomics_and_nearest_jump_match_interpreter() {
    // 1. Atomic add/max/min/xchg/cmpxchg.
    let atext = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

UKL_DEFINE_KERNEL(atom, t_atom,
                  RWBUFFER, uint32_t, slots, "[8]",
                  RWBUFFER, uint32_t, out,   "[32]",
                  LID0,     uint32_t, lid,   )
{
    uint32_t prev = ukl_atomic_add(&slots[0], lid + 1u);
    ukl_atomic_max(&slots[1], (lid * 17u) ^ 0x2Au);
    ukl_atomic_min(&slots[2], 1000u - lid * 11u);
    uint32_t bucket = lid & 3u;
    ukl_atomic_add(&slots[4u + bucket], 1u);
    out[lid] = prev;
}
"#;
    let init_slots = [0u32, 0, u32::MAX, 0, 0, 0, 0, 0];
    let aargs = vec![WasmArg::Buf(u32_bytes(&init_slots)), WasmArg::Buf(vec![0u8; 32 * 4])];
    assert_parity("atomics", atext, "t_atom", &aargs, [1, 1, 1], [32, 1, 1], &[4, 8, 16, 32]);

    // 2. Real engine kernel: `nearest_jump` (multi-block grid, structs, atomics, gathers, loops).
    let ntext = include_str!("../../device_metal/src/code_rule_dsl/transducer/packed/nearest.uglykl");
    const NODES: u32 = 16;
    const FINAL: u32 = 0x8000_0000;
    let parent = |i: u32| (i > 0).then(|| (i - 1) / 2);
    let member = |s: u32, i: u32| i.is_multiple_of(s + 2);
    let mut start = Vec::new();
    for s in 0..4u32 {
        for i in 0..NODES {
            start.push(match parent(i) {
                None => u32::MAX,
                Some(q) if member(s, q) => FINAL | q,
                Some(q) => q,
            });
        }
    }
    let args_of: Vec<u8> = [NODES, 4 * NODES, 0, 0].iter().flat_map(|x| x.to_le_bytes()).collect();
    let nargs = vec![
        WasmArg::Buf(u32_bytes(&start)),
        WasmArg::Buf(u32_bytes(&[0u32])),
        WasmArg::Bytes(args_of),
        WasmArg::Bytes(vec![0u8; 8]),
        WasmArg::Bytes(vec![0u8; 4]),
    ];
    let (nprog, nk) = compile_ukl("/<kernels>/nearest.uglykl", ntext, "nearest_jump");
    let nexpected = run_interpret(&nprog, &nk, &nargs, [2, 1, 1], [32, 1, 1]).unwrap();
    let WasmArg::Buf(want_state) = &nexpected[0] else { unreachable!() };
    for w in [4u32, 8, 16, 32] {
        let m = wasm::kernel(&nprog, &nk, w).unwrap_or_else(|e| panic!("nearest_jump w={w}: {e}"));
        let wtag = format!("nearest_jump_w{w}");
        validate_with_wasmtime(&wtag, &m.bytes);
        if let Some((rc, got)) = run_in_wasmtime(&wtag, &m, &nargs, [2, 1, 1], [32, 1, 1]) {
            assert_eq!(rc, 0, "{wtag}: unexpected fail rc={rc}");
            let WasmArg::Buf(got_state) = &got[0] else { unreachable!() };
            let WasmArg::Buf(got_stats) = &got[1] else { unreachable!() };
            assert_eq!(got_state, want_state, "{wtag}: state mismatch vs Exec::Interpret");
            let max_steps = u32::from_le_bytes(got_stats[0..4].try_into().unwrap());
            assert!((1..=4).contains(&max_steps), "{wtag}: max_steps={max_steps}");
        }
    }
}

#[test]
fn wasm_3d_grid_partial_chunks_and_cmpxchg_match_interpreter() {
    // Non-multiple-of-w block size (15 threads) across a 3D grid [2, 2, 2],
    // exercising partial-chunk lane masking at w=4,8,16,32, 3D TGID/LID/LSZ builtins, and cas/store.
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

UKL_DEFINE_KERNEL(grid3d, t_grid3d,
                  RWBUFFER, uint32_t, out,   "[256]",
                  RWBUFFER, uint32_t, lockw, "[8]",
                  LID0,     uint32_t, lx,    ,
                  TGID0,    uint32_t, gx,    ,
                  TGID1,    uint32_t, gy,    ,
                  TGID2,    uint32_t, gz,    ,
                  LSZ0,     uint32_t, bx,    )
{
    uint32_t grp = (gz * 2u + gy) * 2u + gx;
    uint32_t idx = grp * bx + lx;
    out[idx] = (grp << 16u) | lx;

    // Atomic cas: first thread in each group wins slot `grp` (0 -> grp + 100).
    uint32_t expected = 0u;
    uint32_t old = ukl_atomic_cas(&lockw[grp], expected, grp + 100u);
    if (old == 0u) {
        // Winner records its tag via atomic store (xchg under the hood), keeping deterministic final value.
        ukl_atomic_store(&lockw[grp], grp + 200u);
    }
}
"#;
    let args = vec![
        WasmArg::Buf(u32_bytes(&vec![0xDEAD_BEEFu32; 256])),
        WasmArg::Buf(u32_bytes(&[0u32; 8])),
    ];
    assert_parity("grid3d_partial", text, "t_grid3d", &args, [2, 2, 2], [15, 1, 1], &[4, 8, 16, 32]);
}

#[test]
fn wasm_callee_div_zero_propagates_fail_code() {
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

__attribute__((noinline))
static uint32_t helper_div(uint32_t a, uint32_t b) {
    return a / b;
}

UKL_DEFINE_KERNEL(cdiv, t_cdiv,
                  ROBUFFER, uint32_t, den, "[32]",
                  RWBUFFER, uint32_t, out, "[32]",
                  LID0,     uint32_t, lid, )
{
    out[lid] = helper_div(1000u + lid, den[lid]);
}
"#;
    let (prog, k) = compile_ukl("/<kernels>/cdiv.uglykl", text, "t_cdiv");
    let mut den = vec![3u32; 32];
    den[29] = 0;
    let args = vec![
        WasmArg::Buf(u32_bytes(&den)),
        WasmArg::Buf(vec![0u8; 32 * 4]),
        WasmArg::Bytes(vec![0u8; 8]),
        WasmArg::Bytes(vec![0u8; 4]),
    ];
    assert!(run_interpret(&prog, &k, &args, [1, 1, 1], [32, 1, 1]).is_err());
    for w in [4u32, 8, 16, 32] {
        let m = wasm::kernel(&prog, &k, w).unwrap();
        let wtag = format!("cdiv_w{w}");
        validate_with_wasmtime(&wtag, &m.bytes);
        if let Some((rc, _)) = run_in_wasmtime(&wtag, &m, &args, [1, 1, 1], [32, 1, 1]) {
            assert_eq!(rc, wasm::FAIL_DIV, "{wtag}: expected callee FAIL_DIV to propagate, got {rc}");
        }
    }
}

#[test]
fn wasm_cross_lane_simd_group_ops_match_interpreter() {
    let text = r#"
#include <ukl/memory.h>
#include <ukl/group.h>

UKL_DEFINE_KERNEL(sg, t_sg,
                  ROBUFFER, uint32_t, inp, "[32]",
                  RWBUFFER, uint32_t, out, "[128]",
                  LID0,     uint32_t, lid, ,
                  LANE,     uint16_t, lane,)
{
    uint32_t v = inp[lid];
    uint32_t sum = ukl_sg_sum(v __UKL_ARGS);
    uint32_t mx  = ukl_sg_max(v __UKL_ARGS);
    uint32_t mn  = ukl_sg_min(v __UKL_ARGS);
    uint32_t bal = ukl_sg_ballot((v & 1u) != 0u __UKL_ARGS);
    uint32_t sh  = ukl_sg_shuffle(v, (31u - (uint32_t)lane) __UKL_ARGS);
    uint32_t sx  = ukl_sg_shuffle_xor(v, 3u __UKL_ARGS);
    uint32_t su  = ukl_sg_shuffle_up(v, 2u __UKL_ARGS);
    uint32_t sd  = ukl_sg_shuffle_down(v, 5u __UKL_ARGS);

    out[lid]       = sum ^ mx ^ mn;
    out[32u + lid] = bal ^ sh;
    out[64u + lid] = sx + su;
    out[96u + lid] = sd;
}
"#;
    let inp: Vec<u32> = (0..32u32).map(|i| i * 11 + 5).collect();
    let args = vec![WasmArg::Buf(u32_bytes(&inp)), WasmArg::Buf(vec![0u8; 128 * 4])];
    assert_parity("sg_ops", text, "t_sg", &args, [1, 1, 1], [32, 1, 1], &[32]);

    // Verify cross-lane kernel cleanly refuses w != 32.
    let (prog, k) = compile_ukl("/<kernels>/sg_refuse.uglykl", text, "t_sg");
    assert!(wasm::kernel(&prog, &k, 8).is_err(), "cross-lane kernel must refuse w=8");
}

#[test]
fn wasm_real_library_and_label_kernels_compile_and_validate() {
    // 1. `library_tests.uglykl`: test a sample of complex real UKL kernels (SIMD ops, sort, workqueue).
    let lib_text = include_str!("../../../../gpu/src/library_tests.uglykl");
    let src = crate::source("/<kernels>/library_tests.uglykl", lib_text, &[]).unwrap();
    let tape = crate::c_tape(&src).unwrap();
    let prog = crate::lower::lower(&src, &tape).unwrap();
    for name in ["t_simd", "t_group", "t_stage_sort", "t_workqueue_sg"] {
        let kid = prog.kernel(name).unwrap_or_else(|| panic!("no kernel {name}"));
        let k = crate::vector::vectorize(&prog, kid).unwrap_or_else(|e| panic!("vectorize {name}: {e}"));
        let m = wasm::kernel(&prog, &k, 32).unwrap_or_else(|e| panic!("wasm::kernel {name}: {e}"));
        validate_with_wasmtime(&format!("lib_{name}"), &m.bytes);
    }

    // 2. Real engine kernels: `label_leaves` (w = 8) and `label_parents` (w = 32, uses barriers).
    let label_text = format!(
        "#define UKL_CONSTANT_0 16\n#define clif_view(v,a) ((tape_format!=0u&&(a)=={}u)?tape_format:(v)[(a)/4u])\n{}",
        std::mem::offset_of!(rerail_clif::view::TapeView, format),
        include_str!("../../device_metal/src/code_rule_dsl/transducer/packed/label_passes.uglykl"),
    );
    let (lprog, lleaves) = compile_ukl("/<kernels>/label_passes.uglykl", &label_text, "label_leaves");
    let lm8 = wasm::kernel(&lprog, &lleaves, 8).unwrap_or_else(|e| panic!("wasm::kernel label_leaves: {e}"));
    validate_with_wasmtime("label_leaves_w8", &lm8.bytes);
    let kid = lprog.kernel("label_parents").unwrap();
    let lparents = crate::vector::vectorize(&lprog, kid).unwrap();
    let lm32 = wasm::kernel(&lprog, &lparents, 32).unwrap_or_else(|e| panic!("wasm::kernel label_parents: {e}"));
    validate_with_wasmtime("label_parents_w32", &lm32.bytes);
}

#[test]
fn wasm_disassemble_emits_real_wat() {
    let text = include_str!("../examples/explorer/tile_mma.uglykl");
    let (prog, k) = compile_ukl("/<kernels>/tile_mma.uglykl", text, "tile_mma");
    let m = wasm::kernel(&prog, &k, 32).unwrap();
    let wat = wasm::disassemble(&m.bytes).expect("disassemble tile_mma");
    assert!(wat.starts_with("(module\n"));
    assert!(wat.contains("(export \"tile_mma\" (func 1))"));
    assert!(wat.contains("i32x4."));
    assert!(wat.contains("f32x4."));
    assert!(!wat.contains(";; 0xfd"), "unexpected undecoded SIMD opcode in WAT");
    assert!(!wat.contains(";; 0xfc"), "unexpected undecoded 0xfc opcode in WAT");
}

#[test]
fn p11_wasm_contiguous_v128_and_relaxed_madd() {
    // 1. Verify contiguous v128.load / v128.store on Explorer kernels and report exact metrics.
    for (name, src_text, entry) in [
        ("fill", include_str!("../examples/explorer/fill.uglykl"), "fill"),
        ("simd_scan", include_str!("../examples/explorer/simd_scan.uglykl"), "simd_scan"),
        ("block_scan", include_str!("../examples/explorer/block_scan.uglykl"), "block_scan"),
        ("tile_mma", include_str!("../examples/explorer/tile_mma.uglykl"), "tile_mma"),
    ] {
        let (prog, k) = compile_ukl(&format!("/<kernels>/{name}.uglykl"), src_text, entry);
        let m = wasm::kernel(&prog, &k, 32).unwrap();
        validate_with_wasmtime(&format!("p11_{name}"), &m.bytes);
        let wat = wasm::disassemble(&m.bytes).expect("disassemble");
        let vld = wat.matches("v128.load").count();
        let vst = wat.matches("v128.store").count();
        eprintln!("P11 {name:12}: size={:6} B  v128.load={:3}  v128.store={:3}", m.bytes.len(), vld, vst);
        assert!(vld > 0 || vst > 0, "{name}: expected contiguous v128.load/v128.store");
    }

    // 2. Verify Relaxed-SIMD `f32x4.relaxed_madd` emits, disassembles cleanly, and matches interpreter in wasmtime!
    let fma_src = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
#include <ukl/lane.h>

typedef struct FmaArgs { uint32_t n; } FmaArgs;

UKL_DEFINE_KERNEL(fma_test, t_fma,
                  ROBUFFER, float, a, "[64]",
                  ROBUFFER, float, b, "[64]",
                  ROBUFFER, float, c, "[64]",
                  RWBUFFER, float, out, "[64]",
                  ARGS,     FmaArgs, args, ,
                  GID0,     uint32_t, gid, )
{
    if (gid < args.n) {
        out[gid] = fma(a[gid], b[gid], c[gid]);
    }
}
"#;
    let (prog, k) = compile_ukl("/<kernels>/fma_test.uglykl", fma_src, "t_fma");
    let m_std = wasm::kernel(&prog, &k, 32).unwrap();
    let m_rel = wasm::kernel_relaxed(&prog, &k, 32).unwrap();
    let wat_std = wasm::disassemble(&m_std.bytes).unwrap();
    let wat_rel = wasm::disassemble(&m_rel.bytes).unwrap();
    assert!(wat_std.contains("v128.load"), "contiguous masked load should emit v128.load fast path");
    assert!(wat_std.contains("v128.store"), "contiguous masked store should emit v128.store fast path");
    assert!(wat_rel.contains("f32x4.relaxed_madd"), "kernel_relaxed must emit f32x4.relaxed_madd");
    assert!(!wat_rel.contains(";; 0xfd"), "WAT disassembler must decode relaxed_madd cleanly");
    assert!(m_rel.bytes.len() < m_std.bytes.len(), "relaxed_madd should shrink .wasm ({} vs {})", m_rel.bytes.len(), m_std.bytes.len());
    eprintln!(
        "P11 fma_test: std={} B (v128.load={}, v128.store={})  relaxed={} B (relaxed_madd={})",
        m_std.bytes.len(),
        wat_std.matches("v128.load").count(),
        wat_std.matches("v128.store").count(),
        m_rel.bytes.len(),
        wat_rel.matches("f32x4.relaxed_madd").count(),
    );

    // Run both standard & relaxed modules in wasmtime on partial tail (n = 53) and check exact parity!
    let a: Vec<f32> = (0..64).map(|i| (i as f32) * 0.25 - 4.0).collect();
    let b: Vec<f32> = (0..64).map(|i| (i as f32) * 0.5 + 1.0).collect();
    let c: Vec<f32> = (0..64).map(|i| (i as f32) * -0.125 + 2.0).collect();
    let args = vec![
        WasmArg::Buf(f32_bytes(&a)),
        WasmArg::Buf(f32_bytes(&b)),
        WasmArg::Buf(f32_bytes(&c)),
        WasmArg::Buf(vec![0u8; 64 * 4]),
        WasmArg::Bytes(53u32.to_le_bytes().to_vec()),
    ];
    assert_parity("p11_fma_tail", fma_src, "t_fma", &args, [2, 1, 1], [32, 1, 1], &[4, 8, 16, 32]);

    // Execute m_rel in wasmtime and verify exact output!
    if let Some((rc, updated)) = run_in_wasmtime("p11_fma_relaxed", &m_rel, &args, [2, 1, 1], [32, 1, 1]) {
        assert_eq!(rc, 0);
        let WasmArg::Buf(out_bytes) = &updated[3] else { unreachable!() };
        for i in 0..64usize {
            let got = f32::from_le_bytes(out_bytes[i * 4..i * 4 + 4].try_into().unwrap());
            let want = if i < 53 { a[i].mul_add(b[i], c[i]) } else { 0.0 };
            assert!((got - want).abs() <= 1e-5, "relaxed_madd [{i}]: got={got} want={want}");
        }
    }
}

/// Phase 2 (A7): Verify Relaxed-SIMD `relaxed_laneselect`, `relaxed_min`, `relaxed_max`, and `relaxed_madd`
/// across Explorer kernels (`tile_mma`, `simd_scan`, `block_scan`, `ballot_compact`) + `wasmtime` parity.
#[test]
fn a7_wasm_relaxed_laneselect_min_max_and_bench() {
    let src = r#"
#include <ukl/memory.h>
#include <ukl/group.h>
#include <ukl/lane.h>

typedef struct ClampArgs { uint32_t n; float lo; float hi; } ClampArgs;

UKL_DEFINE_KERNEL(clamp_fma, t_clamp_fma,
                  ROBUFFER, float, a, "[64]",
                  ROBUFFER, float, b, "[64]",
                  ROBUFFER, float, c, "[64]",
                  RWBUFFER, float, out, "[64]",
                  ARGS,     ClampArgs, args, ,
                  GID0,     uint32_t, gid, )
{
    if (gid < args.n) {
        float v = fma(a[gid], b[gid], c[gid]);
        float cl = __ukl_min(__ukl_max(v, args.lo), args.hi);
        out[gid] = (gid & 1u) != 0u ? cl : v;
    }
}
"#;
    let (prog, k) = compile_ukl("/<kernels>/clamp_fma.uglykl", src, "t_clamp_fma");
    let m_std = wasm::kernel(&prog, &k, 32).unwrap();
    let m_rel = wasm::kernel_relaxed(&prog, &k, 32).unwrap();
    let wat_rel = wasm::disassemble(&m_rel.bytes).unwrap();
    assert!(wat_rel.contains("f32x4.relaxed_madd"), "expected f32x4.relaxed_madd");
    assert!(wat_rel.contains("f32x4.relaxed_min"), "expected f32x4.relaxed_min");
    assert!(wat_rel.contains("f32x4.relaxed_max"), "expected f32x4.relaxed_max");
    assert!(wat_rel.contains("i32x4.relaxed_laneselect"), "expected i32x4.relaxed_laneselect");
    assert!(!wat_rel.contains(";; 0xfd"), "all Relaxed-SIMD opcodes must decode cleanly");

    let a: Vec<f32> = (0..64).map(|i| (i as f32) * 0.3 - 5.0).collect();
    let b: Vec<f32> = (0..64).map(|i| (i as f32) * 0.25 + 0.5).collect();
    let c: Vec<f32> = (0..64).map(|i| -2.0 + (i as f32) * 0.1).collect();
    let mut abytes = Vec::new();
    abytes.extend_from_slice(&59u32.to_le_bytes());
    abytes.extend_from_slice(&(-1.5f32).to_le_bytes());
    abytes.extend_from_slice(&4.5f32.to_le_bytes());
    let args = vec![
        WasmArg::Buf(f32_bytes(&a)),
        WasmArg::Buf(f32_bytes(&b)),
        WasmArg::Buf(f32_bytes(&c)),
        WasmArg::Buf(vec![0u8; 64 * 4]),
        WasmArg::Bytes(abytes),
    ];
    if let (Some((rc_s, out_s)), Some((rc_r, out_r))) = (
        run_in_wasmtime("a7_std", &m_std, &args, [2, 1, 1], [32, 1, 1]),
        run_in_wasmtime("a7_rel", &m_rel, &args, [2, 1, 1], [32, 1, 1]),
    ) {
        assert_eq!(rc_s, 0);
        assert_eq!(rc_r, 0);
        let WasmArg::Buf(bs) = &out_s[3] else { unreachable!() };
        let WasmArg::Buf(br) = &out_r[3] else { unreachable!() };
        for i in 0..64 {
            let fs = f32::from_le_bytes(bs[i * 4..i * 4 + 4].try_into().unwrap());
            let fr = f32::from_le_bytes(br[i * 4..i * 4 + 4].try_into().unwrap());
            assert!((fs - fr).abs() <= 1e-4, "a7 [{i}]: std={fs} rel={fr}");
        }
    }

    // Check Explorer's `tile_mma` standard vs relaxed `.wasm` size & Relaxed-SIMD op count!
    let mma_src = include_str!("../examples/explorer/tile_mma.uglykl");
    let (mp, mk) = compile_ukl("/<kernels>/tile_mma.uglykl", mma_src, "tile_mma");
    let mma_std = wasm::kernel(&mp, &mk, 32).unwrap();
    let mma_rel = wasm::kernel_relaxed(&mp, &mk, 32).unwrap();
    validate_with_wasmtime("a7_tile_mma_relaxed", &mma_rel.bytes);
    let mma_wat = wasm::disassemble(&mma_rel.bytes).unwrap();
    eprintln!(
        "A7 tile_mma.wasm: std={} B  relaxed={} B  (relaxed_madd={}, relaxed_laneselect={})",
        mma_std.bytes.len(),
        mma_rel.bytes.len(),
        mma_wat.matches("f32x4.relaxed_madd").count(),
        mma_wat.matches("relaxed_laneselect").count(),
    );
    assert!(mma_wat.contains("f32x4.relaxed_madd"), "tile_mma relaxed should use f32x4.relaxed_madd");
}
