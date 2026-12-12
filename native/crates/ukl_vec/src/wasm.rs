//! Direct WebAssembly (+ SIMD128) binary emitter from `ukl_vec`'s SSA (`ssa::Ssa`).
//!
//! Emits a standalone, zero-import WebAssembly 2.0 + SIMD128 binary module (`.wasm`) directly from
//! `ssa::Ssa` without going through `rustc` or `clang`. Every 32-bit lane vector uses `p = w / 4`
//! `v128` (`i32x4` / `f32x4`) registers, every 64-bit lane vector uses `2 * p = w / 2` `v128`
//! (`i64x2` / `f64x2`) registers, and masks use `p` `v128` (`i32x4`, `-1` / `0`) registers.
//!
//! Control flow is lowered from `ssa::Func`'s reducible CFG into structured WebAssembly `block`,
//! `loop`, `if`/`else`, `br`, and `return` instructions using Ramsey's dominator-tree structurer
//! (the same graph structure `rsa.rs` uses).
//!
//! # Module ABI
//!
//! The emitted module exports:
//! - `memory`: linear memory containing:
//!   - `[0..64)`: null guard & zero scratch (`NO_LANE` safe reads)
//!   - `[DATA_BASE .. DATA_BASE + data.len())`: constant memory (`O::Global`), populated by an active data segment
//!   - internal frame scratch (`O::FrameAddr`), threadgroup scratch (`O::Shared`), and 256-byte lane-exchange scratch
//!   - `[heap_base ..)`: caller-owned linear memory for kernel buffers and `argv`
//! - `__heap_base` (`global i32`): first 16-byte-aligned byte offset available to the caller
//! - `__width` (`global i32`): SIMD lanes per chunk (`4`, `8`, `16`, or `32`)
//! - `__data_base` (`global i32`): constant data base (`DATA_BASE = 64`)
//! - `<kernel_name>(argv, gx, gy, gz, bx, by, bz, nx, ny, nz) -> i32`: runs one workgroup `(gx, gy, gz)`
//!   of size `(bx, by, bz)` in grid `(nx, ny, nz)`, returning `0` on success or a fail code (`1` div-by-zero,
//!   `2` rem-by-zero, `4` multi-SG barrier)
//! - `launch(argv, nx, ny, nz, bx, by, bz) -> i32`: runs the full 3D grid `(nx, ny, nz)` of groups `(bx, by, bz)`
//!
//! `argv` is a pointer in linear memory to an array of `u32` pointers; `argv[j]` points to argument `j`'s
//! bytes (buffer arguments hold a 32-bit or little-endian 64-bit linear-memory address, read as `u32`
//! zero-extended to `u64`).

use std::collections::{HashMap, HashSet};

use crate::Error;
use crate::k::{Builtin, M, Op};
pub use crate::wasm_wat::disassemble;
use crate::ssa::{Func, Inst, NONE, O, Shape, Ssa, V};

const SG: u32 = crate::run::W as u32;

type R<T> = Result<T, Error>;

fn err<T>(s: impl Into<String>) -> R<T> {
    Err(Error(s.into()))
}

/// Fail codes returned by `<kernel_name>` and `launch` (0 = ok).
pub const FAIL_DIV: i32 = 1;
pub const FAIL_REM: i32 = 2;
pub const FAIL_BAR: i32 = 4;

/// Fixed linear-memory offset where constant `DATA` begins (below it is a 64-byte zero guard).
pub const DATA_BASE: u32 = 64;

/// A compiled WebAssembly (+ SIMD128) module of a UKL kernel (`compile`).
#[derive(Clone, Debug)]
pub struct Module {
    /// Complete WebAssembly binary (`\0asm\x01\x00\x00\x00...`), ready for `WebAssembly.instantiate` or `wasmtime`.
    pub bytes: Vec<u8>,
    /// Exported kernel function name.
    pub name: String,
    /// SIMD lanes per chunk (`4`, `8`, `16`, or `32`).
    pub width: u32,
    /// First 16-byte-aligned linear-memory offset available for caller buffers and `argv`.
    pub heap_base: u32,
    /// Constant data base offset in linear memory.
    pub data_base: u32,
    /// Constant data byte length.
    pub data_len: u32,
}

/// Convenience: build SSA and emit a standalone WebAssembly (+ SIMD128) binary for kernel `k` of `prog` at `w` lanes.
pub fn kernel(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32) -> R<Module> {
    let names = |id: u32| if id == u32::MAX { k.name.clone() } else { prog.funcs[id as usize].name.clone() };
    let ssa = crate::ssa::build(&k.tape, prog.data(), &names, &|id| prog.funcs[id as usize].called)?;
    compile(&ssa, prog.data(), w)
}

/// Convenience: emit a WebAssembly (+ SIMD128 + Relaxed-SIMD) binary using hardware `relaxed_madd` (P11).
pub fn kernel_relaxed(prog: &crate::lower::Program, k: &crate::vector::Kernel, w: u32) -> R<Module> {
    let names = |id: u32| if id == u32::MAX { k.name.clone() } else { prog.funcs[id as usize].name.clone() };
    let ssa = crate::ssa::build(&k.tape, prog.data(), &names, &|id| prog.funcs[id as usize].called)?;
    compile_with_options(&ssa, prog.data(), w, true)
}

/// Compile SSA `ssa` (with constant memory `data`) directly into a WebAssembly (+ SIMD128) binary at `w` lanes
/// (`4`, `8`, `16`, or `32`). Cross-lane kernels (`ssa.funcs[0].cross`) require `w == 32` so the entire SIMD
/// group executes in lockstep in one chunk.
pub fn compile(ssa: &Ssa, data: &[u8], w: u32) -> R<Module> {
    compile_with_options(ssa, data, w, false)
}

/// Compile SSA `ssa` into a WebAssembly (+ SIMD128) binary, optionally emitting Relaxed-SIMD instructions
/// (`f32x4.relaxed_madd` / `f64x2.relaxed_madd`) when `relaxed` is true.
pub fn compile_with_options(ssa: &Ssa, data: &[u8], w: u32, relaxed: bool) -> R<Module> {
    if !matches!(w, 4 | 8 | 16 | 32) {
        return err(format!("wasm: unsupported SIMD width {w} (expected 4, 8, 16 or 32)"));
    }
    if ssa.funcs[0].cross && w != SG {
        return err(format!("wasm: {}: cross-lane kernel requires width {SG}, got {w}", ssa.funcs[0].name));
    }
    let p = w / 4;
    let data_base = DATA_BASE;
    let data_len = data.len() as u32;
    let mut off = (data_base + data_len).next_multiple_of(16);

    // Frame size: sum of the kernel's region and every reachable callee chain's frame advance (conservative bound).
    let frame_bytes = frame_size(ssa, w).next_multiple_of(16).max(16);
    let frame_base = off;
    off += frame_bytes;

    // Threadgroup shared memory (`O::Shared`): max offset + 64 bytes padding (or 4 KiB minimum if used).
    let tg_bytes = shared_size(ssa).next_multiple_of(16);
    let tg_base = off;
    off += tg_bytes;

    // Scratch area for cross-lane shuffles (32 lanes * 8 bytes = 256 bytes, aligned to 16).
    let xchg_base = off;
    off += 256;

    // Fail-code word (4 bytes) so helpers/callees can propagate division/remainder failures cleanly.
    let fail_addr = off;
    off += 16;

    let heap_base = off.next_multiple_of(16);
    let init_pages = heap_base.div_ceil(65536).max(1);

    let layout = Layout { w, p, data_base, frame_base, tg_base, xchg_base, fail_addr, relaxed };

    let mut m = WasmMod::default();

    // Context parameter list shared by every emitted function (kernel & callees):
    // 0: argv, 1: gx, 2: gy, 3: gz, 4: bx, 5: by, 6: bz, 7: nx, 8: ny, 9: nz, 10: lid0, 11: fp, 12: tg
    const CTX_PARAMS: usize = 13;

    // Reserve function indices:
    //   0 .. ssa.funcs.len() - 1 : callees (`ssa.funcs[1..]`, index `fi - 1`)
    //   ssa.funcs.len() - 1      : kernel body (`ssa.funcs[0]`)
    //   ssa.funcs.len()          : exported `<name>` wrapper (loops chunks across `bx * by * bz`)
    //   ssa.funcs.len() + 1      : exported `launch` wrapper (loops 3D grid)
    let n_callees = ssa.funcs.len() - 1;
    let callee_fn_idx = |ssa_idx: usize| -> u32 { (ssa_idx - 1) as u32 };
    let kernel_body_idx = n_callees as u32;
    let kernel_entry_idx = (n_callees + 1) as u32;
    let launch_idx = (n_callees + 2) as u32;

    // Precompute function signatures for callees + kernel body.
    let mut fn_sigs: Vec<(Vec<ValType>, Vec<ValType>)> = Vec::with_capacity(ssa.funcs.len());
    for (fi, f) in ssa.funcs.iter().enumerate() {
        let mut params = vec![ValType::I32; CTX_PARAMS];
        // Mask `k`: `p` v128s.
        params.extend(std::iter::repeat_n(ValType::V128, p as usize));
        if fi != 0 {
            for &(am, shape) in &f.args {
                params.extend(val_types(am, shape, p));
            }
        }
        let results = if fi == 0 || f.ret.1 == Shape::None || f.ret.0 == M::VOID {
            Vec::new()
        } else {
            val_types(f.ret.0, f.ret.1, p)
        };
        fn_sigs.push((params, results));
    }

    // Emit callees (`ssa.funcs[1..]`).
    let mut bodies: Vec<(u32, Vec<u8>)> = Vec::new();
    for (fi, (params, results)) in fn_sigs.iter().enumerate().take(ssa.funcs.len()).skip(1) {
        let ty_idx = m.intern_type(params, results);
        let code = emit_func(ssa, fi, &layout, &callee_fn_idx)?;
        bodies.push((ty_idx, code));
    }

    // Emit kernel body (`ssa.funcs[0]`).
    {
        let (params, results) = &fn_sigs[0];
        let ty_idx = m.intern_type(params, results);
        let code = emit_func(ssa, 0, &layout, &callee_fn_idx)?;
        bodies.push((ty_idx, code));
    }

    // Emit exported `<name>(argv, gx, gy, gz, bx, by, bz, nx, ny, nz) -> i32`.
    let has_bar = ssa.funcs.iter().any(|f| f.insts.iter().any(|i| i.op == O::Bar));
    {
        let entry_params = vec![ValType::I32; 10];
        let entry_results = vec![ValType::I32];
        let ty_idx = m.intern_type(&entry_params, &entry_results);
        let code = emit_kernel_entry(ssa, &layout, kernel_body_idx, has_bar);
        bodies.push((ty_idx, code));
    }

    // Emit exported `launch(argv, nx, ny, nz, bx, by, bz) -> i32`.
    {
        let launch_params = vec![ValType::I32; 7];
        let launch_results = vec![ValType::I32];
        let ty_idx = m.intern_type(&launch_params, &launch_results);
        let code = emit_launch(kernel_entry_idx);
        bodies.push((ty_idx, code));
    }

    let name = ssa.funcs[0].name.clone();
    let bytes = m.finish(
        &bodies,
        init_pages,
        &[(data_base, data)],
        &[
            ("__heap_base", heap_base as i32),
            ("__width", w as i32),
            ("__data_base", data_base as i32),
        ],
        &[(name.as_str(), kernel_entry_idx), ("launch", launch_idx)],
    );

    Ok(Module { bytes, name, width: w, heap_base, data_base, data_len })
}

// ---- Memory sizing ---------------------------------------------------------------------------------------

fn frame_size(ssa: &Ssa, w: u32) -> u32 {
    // Each frame variable in SSA is laid out at `off * SG + lane * stride` (or `off * w`? Note `ssa.rs` uses
    // `off * SG` for kernel frame offsets; we allocate using `SG` stride so every `FrameAddr` offset `i.a`
    // matches `ssa.rs` and `rsa.rs` directly).
    fn max_frame(ssa: &Ssa, fi: usize, seen: &mut HashSet<usize>) -> u32 {
        if !seen.insert(fi) {
            return 0;
        }
        let f = &ssa.funcs[fi];
        let mut need = f.region * SG;
        for i in &f.insts {
            if i.op == O::FrameAddr {
                let end = i.a + SG * i.b;
                need = need.max(end);
            } else if i.op == O::Call {
                let advance = f.extra[(i.b + i.c) as usize];
                let sub = max_frame(ssa, i.a as usize, seen);
                need = need.max(advance * SG + sub);
            }
        }
        seen.remove(&fi);
        need
    }
    let mut need = max_frame(ssa, 0, &mut HashSet::new());
    for &(off, m) in &ssa.params {
        need = need.max(off * SG + SG * m.bytes());
    }
    let _ = w;
    need.max(64)
}

fn shared_size(ssa: &Ssa) -> u32 {
    let mut max_off = 0u32;
    let mut any = false;
    for f in &ssa.funcs {
        for i in &f.insts {
            if i.op == O::Shared {
                any = true;
                max_off = max_off.max(i.a);
            }
        }
    }
    if any { (max_off + 16384).next_multiple_of(16) } else { 16 }
}

// ---- Low-level WebAssembly binary encoder ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
enum ValType {
    I32 = 0x7F,
    I64 = 0x7E,
    F32 = 0x7D,
    F64 = 0x7C,
    V128 = 0x7B,
}

fn wide(m: M) -> bool {
    m.bytes() == 8 || m == M::PTR
}

fn uniform_val_type(m: M) -> ValType {
    match m {
        M::F32 => ValType::F32,
        M::F64 => ValType::F64,
        _ if wide(m) => ValType::I64,
        _ => ValType::I32,
    }
}

fn lane_regs(m: M, p: u32) -> usize {
    if wide(m) { (2 * p) as usize } else { p as usize }
}

fn val_types(m: M, shape: Shape, p: u32) -> Vec<ValType> {
    match shape {
        Shape::None => Vec::new(),
        Shape::Uniform => vec![uniform_val_type(m)],
        Shape::Mask => vec![ValType::V128; p as usize],
        Shape::Lanes => vec![ValType::V128; lane_regs(m, p)],
    }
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

fn leb_i64(out: &mut Vec<u8>, mut v: i64) {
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

fn section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    leb_u32(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

#[derive(Default)]
struct WasmMod {
    types: Vec<(Vec<ValType>, Vec<ValType>)>,
    type_map: HashMap<(Vec<ValType>, Vec<ValType>), u32>,
}

impl WasmMod {
    fn intern_type(&mut self, params: &[ValType], results: &[ValType]) -> u32 {
        let key = (params.to_vec(), results.to_vec());
        if let Some(&idx) = self.type_map.get(&key) {
            return idx;
        }
        let idx = self.types.len() as u32;
        self.types.push(key.clone());
        self.type_map.insert(key, idx);
        idx
    }

    fn finish(
        &self,
        funcs: &[(u32, Vec<u8>)],
        init_pages: u32,
        data_segs: &[(u32, &[u8])],
        globals: &[(&str, i32)],
        exports: &[(&str, u32)],
    ) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"\0asm\x01\x00\x00\x00");

        // 1. Type section
        let mut s = Vec::new();
        leb_u32(&mut s, self.types.len() as u32);
        for (ps, rs) in &self.types {
            s.push(0x60);
            leb_u32(&mut s, ps.len() as u32);
            for &t in ps {
                s.push(t as u8);
            }
            leb_u32(&mut s, rs.len() as u32);
            for &t in rs {
                s.push(t as u8);
            }
        }
        section(&mut out, 1, &s);

        // 3. Function section
        let mut s = Vec::new();
        leb_u32(&mut s, funcs.len() as u32);
        for &(ty, _) in funcs {
            leb_u32(&mut s, ty);
        }
        section(&mut out, 3, &s);

        // 5. Memory section (1 exported memory with min pages = init_pages)
        let mut s = Vec::new();
        leb_u32(&mut s, 1);
        s.push(0x00); // min only
        leb_u32(&mut s, init_pages);
        section(&mut out, 5, &s);

        // 6. Global section (immutable i32 constants)
        if !globals.is_empty() {
            let mut s = Vec::new();
            leb_u32(&mut s, globals.len() as u32);
            for &(_, val) in globals {
                s.push(ValType::I32 as u8);
                s.push(0x00); // immutable
                s.push(0x41); // i32.const
                leb_i32(&mut s, val);
                s.push(0x0B); // end
            }
            section(&mut out, 6, &s);
        }

        // 7. Export section (memory + globals + functions)
        let mut s = Vec::new();
        let n_exp = 1 + globals.len() + exports.len();
        leb_u32(&mut s, n_exp as u32);
        put_str(&mut s, "memory");
        s.push(0x02); // memory
        leb_u32(&mut s, 0);
        for (gi, &(name, _)) in globals.iter().enumerate() {
            put_str(&mut s, name);
            s.push(0x03); // global
            leb_u32(&mut s, gi as u32);
        }
        for &(name, fn_idx) in exports {
            put_str(&mut s, name);
            s.push(0x00); // func
            leb_u32(&mut s, fn_idx);
        }
        section(&mut out, 7, &s);

        // 10. Code section
        let mut s = Vec::new();
        leb_u32(&mut s, funcs.len() as u32);
        for (_, body) in funcs {
            leb_u32(&mut s, body.len() as u32);
            s.extend_from_slice(body);
        }
        section(&mut out, 10, &s);

        // 11. Data section (active segments for non-empty DATA)
        let non_empty: Vec<_> = data_segs.iter().copied().filter(|(_, d)| !d.is_empty()).collect();
        if !non_empty.is_empty() {
            let mut s = Vec::new();
            leb_u32(&mut s, non_empty.len() as u32);
            for (addr, bytes) in non_empty {
                leb_u32(&mut s, 0); // active segment in memory 0
                s.push(0x41); // i32.const
                leb_i32(&mut s, addr as i32);
                s.push(0x0B); // end
                leb_u32(&mut s, bytes.len() as u32);
                s.extend_from_slice(bytes);
            }
            section(&mut out, 11, &s);
        }

        out
    }
}

// ---- Instruction builder --------------------------------------------------------------------------------

#[derive(Default)]
struct W {
    n_params: u32,
    locals: Vec<ValType>,
    code: Vec<u8>,
}

impl W {
    fn new(n_params: u32) -> Self {
        Self { n_params, locals: Vec::new(), code: Vec::new() }
    }

    fn local(&mut self, t: ValType) -> u32 {
        let idx = self.n_params + self.locals.len() as u32;
        self.locals.push(t);
        idx
    }

    fn finish(mut self) -> Vec<u8> {
        self.op(0x0B); // function end
        let mut out = Vec::new();
        // Run-length encode local declarations.
        let mut runs: Vec<(u32, ValType)> = Vec::new();
        for &t in &self.locals {
            if let Some(last) = runs.last_mut().filter(|(_, lt)| *lt == t) {
                last.0 += 1;
            } else {
                runs.push((1, t));
            }
        }
        leb_u32(&mut out, runs.len() as u32);
        for (n, t) in runs {
            leb_u32(&mut out, n);
            out.push(t as u8);
        }
        out.extend_from_slice(&self.code);
        out
    }

    fn op(&mut self, b: u8) {
        self.code.push(b);
    }

    fn simd(&mut self, sub: u32) {
        self.code.push(0xFD);
        leb_u32(&mut self.code, sub);
    }

    fn simd_lane(&mut self, sub: u32, lane: u8) {
        self.simd(sub);
        self.code.push(lane);
    }

    fn simd_mem(&mut self, sub: u32, align: u32, off: u32) {
        self.simd(sub);
        leb_u32(&mut self.code, align);
        leb_u32(&mut self.code, off);
    }

    fn mem(&mut self, op: u8, align: u32, off: u32) {
        self.code.push(op);
        leb_u32(&mut self.code, align);
        leb_u32(&mut self.code, off);
    }

    fn fc(&mut self, sub: u32) {
        self.code.push(0xFC);
        leb_u32(&mut self.code, sub);
    }

    fn get(&mut self, l: u32) {
        self.code.push(0x20);
        leb_u32(&mut self.code, l);
    }

    fn set(&mut self, l: u32) {
        self.code.push(0x21);
        leb_u32(&mut self.code, l);
    }

    fn tee(&mut self, l: u32) {
        self.code.push(0x22);
        leb_u32(&mut self.code, l);
    }

    fn i32c(&mut self, v: i32) {
        self.code.push(0x41);
        leb_i32(&mut self.code, v);
    }

    fn i64c(&mut self, v: i64) {
        self.code.push(0x42);
        leb_i64(&mut self.code, v);
    }

    fn f32c(&mut self, v: f32) {
        self.code.push(0x43);
        self.code.extend_from_slice(&v.to_le_bytes());
    }

    fn f64c(&mut self, v: f64) {
        self.code.push(0x44);
        self.code.extend_from_slice(&v.to_le_bytes());
    }

    fn v128c(&mut self, bytes: [u8; 16]) {
        self.simd(12);
        self.code.extend_from_slice(&bytes);
    }

    fn v128_i32x4(&mut self, a: [i32; 4]) {
        let mut b = [0u8; 16];
        for i in 0..4 {
            b[4 * i..4 * i + 4].copy_from_slice(&a[i].to_le_bytes());
        }
        self.v128c(b);
    }

    fn v128_i64x2(&mut self, a: [i64; 2]) {
        let mut b = [0u8; 16];
        b[0..8].copy_from_slice(&a[0].to_le_bytes());
        b[8..16].copy_from_slice(&a[1].to_le_bytes());
        self.v128c(b);
    }

    fn shuffle(&mut self, lanes: [u8; 16]) {
        self.simd(13);
        self.code.extend_from_slice(&lanes);
    }

    fn block(&mut self) {
        self.code.push(0x02);
        self.code.push(0x40);
    }

    fn loop_(&mut self) {
        self.code.push(0x03);
        self.code.push(0x40);
    }

    fn if_(&mut self) {
        self.code.push(0x04);
        self.code.push(0x40);
    }

    fn if_t(&mut self, t: ValType) {
        self.code.push(0x04);
        self.code.push(t as u8);
    }

    fn else_(&mut self) {
        self.code.push(0x05);
    }

    fn end(&mut self) {
        self.code.push(0x0B);
    }

    fn br(&mut self, depth: u32) {
        self.code.push(0x0C);
        leb_u32(&mut self.code, depth);
    }

    fn br_if(&mut self, depth: u32) {
        self.code.push(0x0D);
        leb_u32(&mut self.code, depth);
    }

    fn call(&mut self, fn_idx: u32) {
        self.code.push(0x10);
        leb_u32(&mut self.code, fn_idx);
    }

    fn ret(&mut self) {
        self.code.push(0x0F);
    }

    fn memory_copy(&mut self) {
        self.fc(10);
        self.code.push(0);
        self.code.push(0);
    }

    fn memory_fill(&mut self) {
        self.fc(11);
        self.code.push(0);
    }
}

// ---- Layout & Wrappers ----------------------------------------------------------------------------------

struct Layout {
    w: u32,
    p: u32,
    data_base: u32,
    frame_base: u32,
    tg_base: u32,
    xchg_base: u32,
    fail_addr: u32,
    relaxed: bool,
}

// Fixed context parameter indices in every internal function.
const P_ARGV: u32 = 0;
const P_GX: u32 = 1;
const P_GY: u32 = 2;
const P_GZ: u32 = 3;
const P_BX: u32 = 4;
const P_BY: u32 = 5;
const P_BZ: u32 = 6;
const P_NX: u32 = 7;
const P_NY: u32 = 8;
const P_NZ: u32 = 9;
const P_LID0: u32 = 10;
const P_FP: u32 = 11;
const P_TG: u32 = 12;
const P_MASK0: u32 = 13;

/// Emit `<kernel_name>(argv, gx, gy, gz, bx, by, bz, nx, ny, nz) -> i32`.
fn emit_kernel_entry(ssa: &Ssa, lay: &Layout, kernel_body_idx: u32, has_bar: bool) -> Vec<u8> {
    let mut w = W::new(10);
    let n = w.local(ValType::I32);
    let lid0 = w.local(ValType::I32);
    let tmp = w.local(ValType::I32);
    let vtmp = w.local(ValType::V128);

    // Clear fail word.
    w.i32c(lay.fail_addr as i32);
    w.i32c(0);
    w.mem(0x36, 2, 0);

    // n = bx * by * bz
    w.get(P_BX);
    w.get(P_BY);
    w.op(0x6C); // i32.mul
    w.get(P_BZ);
    w.op(0x6C);
    w.tee(n);
    w.op(0x45); // i32.eqz
    w.if_();
    w.i32c(0);
    w.ret();
    w.end();

    if has_bar {
        // Multi-SG threadgroup barrier is refused when block > 32 threads.
        w.get(n);
        w.i32c(SG as i32);
        w.op(0x4B); // i32.gt_u
        w.if_();
        w.i32c(FAIL_BAR);
        w.ret();
        w.end();
    }

    // Copy any frame-addressed kernel parameters into the group's frame (`ssa.params`).
    let addressed: Vec<(u32, bool)> = ssa.funcs.iter().flat_map(|f| f.insts.iter().filter(|i| i.op == O::FrameAddr).map(|i| (i.a, i.c != 0))).collect();
    for (j, &(off, m)) in ssa.params.iter().enumerate() {
        let bytes = m.bytes();
        let at: Vec<(u32, bool)> = addressed.iter().copied().filter(|&(a, _)| a >= off * SG && a < off * SG + SG * bytes).collect();
        if at.is_empty() {
            continue;
        }
        let one = at.iter().all(|&(a, uni)| uni && a < off * SG + bytes);
        let lanes = if one { 1 } else { lay.w };
        // Load pointer `argv[j]`.
        w.get(P_ARGV);
        w.i32c((j * 4) as i32);
        w.op(0x6A);
        w.mem(0x28, 2, 0);
        w.set(tmp);
        if m == M::PTR {
            // Read 32-bit pointer from `*argv[j]` and zero-extend to u64 in the frame.
            for lane in 0..lanes {
                w.i32c((lay.frame_base + off * SG + lane * bytes) as i32);
                w.get(tmp);
                w.mem(0x28, 0, 0);
                w.op(0xAD); // i64.extend_i32_u
                w.mem(0x37, 0, 0);
            }
        } else {
            for lane in 0..lanes {
                w.i32c((lay.frame_base + off * SG + lane * bytes) as i32);
                w.get(tmp);
                w.i32c(bytes as i32);
                w.memory_copy();
            }
        }
    }

    // Loop `lid0 = 0; lid0 < n; lid0 += w`:
    w.i32c(0);
    w.set(lid0);
    w.block();
    w.loop_();
    w.get(lid0);
    w.get(n);
    w.op(0x4F); // i32.ge_u
    w.br_if(1);

    // Push context args: argv, gx, gy, gz, bx, by, bz, nx, ny, nz, lid0, fp, tg.
    for idx in 0..10 {
        w.get(idx);
    }
    w.get(lid0);
    w.i32c(lay.frame_base as i32);
    w.i32c(lay.tg_base as i32);

    // Push entry mask `k` (`p` v128s): `(lid0 + lane) < n`.
    w.get(n);
    w.simd(17); // i32x4.splat
    w.set(vtmp);
    for r in 0..lay.p {
        let base = (r * 4) as i32;
        w.get(lid0);
        w.simd(17); // i32x4.splat
        w.v128_i32x4([base, base + 1, base + 2, base + 3]);
        w.simd(174); // i32x4.add
        w.get(vtmp);
        w.simd(58); // i32x4.lt_u
    }

    w.call(kernel_body_idx);

    // Early exit on failure.
    w.i32c(lay.fail_addr as i32);
    w.mem(0x28, 2, 0);
    w.tee(tmp);
    w.if_();
    w.get(tmp);
    w.ret();
    w.end();

    w.get(lid0);
    w.i32c(lay.w as i32);
    w.op(0x6A);
    w.set(lid0);
    w.br(0);
    w.end(); // loop
    w.end(); // block

    w.i32c(0);
    w.finish()
}

/// Emit `launch(argv, nx, ny, nz, bx, by, bz) -> i32`.
fn emit_launch(kernel_entry_idx: u32) -> Vec<u8> {
    // params: 0=argv, 1=nx, 2=ny, 3=nz, 4=bx, 5=by, 6=bz
    let mut w = W::new(7);
    let gx = w.local(ValType::I32);
    let gy = w.local(ValType::I32);
    let gz = w.local(ValType::I32);
    let rc = w.local(ValType::I32);

    w.i32c(0);
    w.set(gz);
    w.block();
    w.loop_();
    w.get(gz);
    w.get(3);
    w.op(0x4F);
    w.br_if(1);

    w.i32c(0);
    w.set(gy);
    w.block();
    w.loop_();
    w.get(gy);
    w.get(2);
    w.op(0x4F);
    w.br_if(1);

    w.i32c(0);
    w.set(gx);
    w.block();
    w.loop_();
    w.get(gx);
    w.get(1);
    w.op(0x4F);
    w.br_if(1);

    w.get(0); // argv
    w.get(gx);
    w.get(gy);
    w.get(gz);
    w.get(4); // bx
    w.get(5); // by
    w.get(6); // bz
    w.get(1); // nx
    w.get(2); // ny
    w.get(3); // nz
    w.call(kernel_entry_idx);
    w.tee(rc);
    w.if_();
    w.get(rc);
    w.ret();
    w.end();

    w.get(gx);
    w.i32c(1);
    w.op(0x6A);
    w.set(gx);
    w.br(0);
    w.end();
    w.end();

    w.get(gy);
    w.i32c(1);
    w.op(0x6A);
    w.set(gy);
    w.br(0);
    w.end();
    w.end();

    w.get(gz);
    w.i32c(1);
    w.op(0x6A);
    w.set(gz);
    w.br(0);
    w.end();
    w.end();

    w.i32c(0);
    w.finish()
}

// ---- SSA Function -> WebAssembly + SIMD128 compiler -----------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Label {
    Block(usize),
    Loop(usize),
    Other,
}

struct FnCg<'a> {
    ssa: &'a Ssa,
    f: &'a Func,
    fi: usize,
    lay: &'a Layout,
    callee_idx: &'a dyn Fn(usize) -> u32,
    w: W,
    /// Locals assigned to each SSA value `v`: empty for `Shape::None`, 1 local for `Uniform`,
    /// `p` `v128` locals for `Mask` / 32-bit `Lanes`, `2 * p` `v128` locals for 64-bit `Lanes`.
    vals: Vec<Vec<u32>>,
    /// Scratch locals reused across instructions.
    s_i32: [u32; 4],
    s_i64: [u32; 4],
    s_f32: [u32; 2],
    s_f64: [u32; 2],
    s_v128: [u32; 4],
    /// Structured CFG data (Cooper-Harvey-Kennedy dominator tree, Ramsey structurer).
    rank: Vec<usize>,
    idom: Vec<usize>,
    header: Vec<bool>,
    merge: Vec<bool>,
    /// Active WebAssembly control-block stack (top = depth 0).
    labels: Vec<Label>,
}

fn emit_func(ssa: &Ssa, fi: usize, lay: &Layout, callee_idx: &dyn Fn(usize) -> u32) -> R<Vec<u8>> {
    let f = &ssa.funcs[fi];
    let p = lay.p;

    // Count parameters: 13 context i32s + p mask v128s + callee args.
    let mut n_params = P_MASK0 + p;
    let mut arg_locals: Vec<Vec<u32>> = Vec::new();
    if fi != 0 {
        for &(am, shape) in &f.args {
            let ts = val_types(am, shape, p);
            let ls: Vec<u32> = (n_params..n_params + ts.len() as u32).collect();
            n_params += ts.len() as u32;
            arg_locals.push(ls);
        }
    }

    let mut w = W::new(n_params);
    let s_i32 = [w.local(ValType::I32), w.local(ValType::I32), w.local(ValType::I32), w.local(ValType::I32)];
    let s_i64 = [w.local(ValType::I64), w.local(ValType::I64), w.local(ValType::I64), w.local(ValType::I64)];
    let s_f32 = [w.local(ValType::F32), w.local(ValType::F32)];
    let s_f64 = [w.local(ValType::F64), w.local(ValType::F64)];
    let s_v128 = [w.local(ValType::V128), w.local(ValType::V128), w.local(ValType::V128), w.local(ValType::V128)];

    // Allocate locals for every SSA value in `f`.
    let mut vals: Vec<Vec<u32>> = vec![Vec::new(); f.insts.len()];
    for (v, i) in f.insts.iter().enumerate() {
        if i.op == O::Entry {
            vals[v] = (P_MASK0..P_MASK0 + p).collect();
            continue;
        }
        if fi != 0 && i.op == O::Arg {
            vals[v] = arg_locals[i.a as usize].clone();
            continue;
        }
        let ts = val_types(i.m, i.shape, p);
        vals[v] = ts.into_iter().map(|t| w.local(t)).collect();
    }

    // Build structured CFG over `f.blocks`.
    let nb = f.blocks.len();
    let succs: Vec<Vec<usize>> = (0..nb).map(|b| f.succs(b).into_iter().map(|s| s as usize).collect()).collect();
    let mut seen = vec![false; nb];
    let mut post = Vec::new();
    let mut stack = vec![(0usize, 0usize)];
    seen[0] = true;
    while let Some(&mut (x, ref mut j)) = stack.last_mut() {
        if *j < succs[x].len() {
            let s = succs[x][*j];
            *j += 1;
            if !seen[s] {
                seen[s] = true;
                stack.push((s, 0));
            }
        } else {
            post.push(x);
            stack.pop();
        }
    }
    post.reverse();
    let mut rank = vec![usize::MAX; nb];
    for (r, &x) in post.iter().enumerate() {
        rank[x] = r;
    }
    let mut preds = vec![Vec::new(); nb];
    for x in 0..nb {
        if rank[x] == usize::MAX {
            continue;
        }
        for &s in &succs[x] {
            preds[s].push(x);
        }
    }
    let mut idom = vec![usize::MAX; nb];
    idom[0] = 0;
    let meet = |idom: &[usize], mut a: usize, mut b: usize| {
        while a != b {
            while rank[a] > rank[b] {
                a = idom[a];
            }
            while rank[b] > rank[a] {
                b = idom[b];
            }
        }
        a
    };
    loop {
        let mut changed = false;
        for &x in &post[1..] {
            let mut d = usize::MAX;
            for &q in &preds[x] {
                if idom[q] == usize::MAX {
                    continue;
                }
                d = if d == usize::MAX { q } else { meet(&idom, d, q) };
            }
            if idom[x] != d {
                idom[x] = d;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let header: Vec<bool> = (0..nb).map(|x| rank[x] != usize::MAX && preds[x].iter().any(|&q| rank[q] >= rank[x])).collect();
    let merge: Vec<bool> = (0..nb).map(|x| rank[x] != usize::MAX && preds[x].iter().filter(|&&q| rank[q] < rank[x]).count() >= 2).collect();

    let mut cg = FnCg { ssa, f, fi, lay, callee_idx, w, vals, s_i32, s_i64, s_f32, s_f64, s_v128, rank, idom, header, merge, labels: Vec::new() };
    cg.tree(0)?;

    // Ensure valid WASM stack if function returns values and control falls through unreachable tail.
    if fi != 0 && f.ret.1 != Shape::None && f.ret.0 != M::VOID {
        cg.w.op(0x00); // unreachable
    }

    Ok(cg.w.finish())
}

#[allow(clippy::needless_range_loop)]
impl<'a> FnCg<'a> {
    fn depth_of(&self, want: Label) -> u32 {
        self.labels
            .iter()
            .rev()
            .position(|&l| l == want)
            .expect("structured label on stack") as u32
    }

    fn tree(&mut self, x: usize) -> R<()> {
        let mut kids: Vec<usize> = (0..self.f.blocks.len())
            .filter(|&y| y != x && self.idom[y] == x && self.merge[y] && self.rank[y] != usize::MAX)
            .collect();
        kids.sort_by_key(|&y| self.rank[y]);
        if self.header[x] {
            self.w.loop_();
            self.labels.push(Label::Loop(x));
            self.within(x, &kids)?;
            self.labels.pop();
            self.w.end();
        } else {
            self.within(x, &kids)?;
        }
        Ok(())
    }

    fn within(&mut self, x: usize, merges: &[usize]) -> R<()> {
        match merges.split_last() {
            None => self.emit_block(x),
            Some((&y, rest)) => {
                self.w.block();
                self.labels.push(Label::Block(y));
                self.within(x, rest)?;
                self.labels.pop();
                self.w.end();
                self.tree(y)
            }
        }
    }

    fn emit_block(&mut self, b: usize) -> R<()> {
        let insts = self.f.blocks[b].insts.clone();
        for x in insts {
            let i = *self.f.inst(x);
            match i.op {
                O::Jump => {
                    let to = i.a as usize;
                    let args: Vec<V> = self.f.args_of(&i).to_vec();
                    self.branch(b, to, &args)?;
                    return Ok(());
                }
                O::Br => {
                    self.get_u_i32(i.a);
                    self.w.if_();
                    self.labels.push(Label::Other);
                    self.branch(b, i.b as usize, &[])?;
                    self.w.else_();
                    self.branch(b, i.c as usize, &[])?;
                    self.labels.pop();
                    self.w.end();
                    return Ok(());
                }
                O::Switch => {
                    let am = self.f.inst(i.a).m;
                    let labels: Vec<(u64, u32)> = self.f.labels(&i).collect();
                    let def = self.f.default_of(&i) as usize;
                    // Emit nested if-else chain (exact for arbitrary 32-bit/64-bit switch values).
                    self.emit_switch(b, i.a, am, &labels, def)?;
                    return Ok(());
                }
                O::Ret => {
                    if self.fi != 0 && i.a != NONE && self.f.ret.1 != Shape::None && self.f.ret.0 != M::VOID {
                        self.push_as(i.a, self.f.ret.0, self.f.ret.1)?;
                    }
                    self.w.ret();
                    return Ok(());
                }
                O::Halt => {
                    self.w.ret();
                    return Ok(());
                }
                _ => self.emit_inst(x, &i)?,
            }
        }
        Ok(())
    }

    fn emit_switch(&mut self, b: usize, x: V, am: M, labels: &[(u64, u32)], def: usize) -> R<()> {
        let Some((&(val, to), rest)) = labels.split_first() else {
            return self.branch(b, def, &[]);
        };
        if wide(am) {
            self.w.get(self.vals[x as usize][0]);
            self.w.i64c(crate::ops::norm(am, val) as i64);
            self.w.op(0x51); // i64.eq
        } else {
            self.w.get(self.vals[x as usize][0]);
            self.w.i32c(crate::ops::norm(am, val) as i32);
            self.w.op(0x46); // i32.eq
        }
        self.w.if_();
        self.labels.push(Label::Other);
        self.branch(b, to as usize, &[])?;
        self.w.else_();
        self.emit_switch(b, x, am, rest, def)?;
        self.labels.pop();
        self.w.end();
        Ok(())
    }

    fn branch(&mut self, from: usize, to: usize, args: &[V]) -> R<()> {
        // Parallel phi assignment using the WebAssembly operand stack (immune to swap cycles).
        let params: Vec<V> = self.f.blocks[to].params.clone();
        let mut dsts: Vec<u32> = Vec::new();
        for (&a, &p) in args.iter().zip(&params) {
            let pi = *self.f.inst(p);
            if pi.shape == Shape::None {
                continue;
            }
            self.push_as(a, pi.m, pi.shape)?;
            dsts.extend_from_slice(&self.vals[p as usize]);
        }
        for &d in dsts.iter().rev() {
            self.w.set(d);
        }
        if self.rank[to] <= self.rank[from] {
            let d = self.depth_of(Label::Loop(to));
            self.w.br(d);
        } else if self.merge[to] {
            let d = self.depth_of(Label::Block(to));
            self.w.br(d);
        } else {
            self.tree(to)?;
        }
        Ok(())
    }

    // ---- Value access & splatting helpers ---------------------------------------------------------------

    fn push_as(&mut self, x: V, m: M, shape: Shape) -> R<()> {
        let i = *self.f.inst(x);
        match (i.shape, shape) {
            (Shape::Uniform, Shape::Uniform) | (Shape::Mask, Shape::Mask) => {
                for &l in &self.vals[x as usize].clone() {
                    self.w.get(l);
                }
            }
            (Shape::Lanes, Shape::Lanes) => {
                for &l in &self.vals[x as usize].clone() {
                    self.w.get(l);
                }
            }
            (Shape::Uniform, Shape::Lanes) => {
                let l = self.vals[x as usize][0];
                let n = lane_regs(m, self.lay.p);
                let splat_op = match m {
                    M::F32 => 19,
                    M::F64 => 20,
                    _ if wide(m) => 18,
                    _ => 17,
                };
                for _ in 0..n {
                    self.w.get(l);
                    self.w.simd(splat_op);
                }
            }
            (a, b) => return err(format!("wasm: incompatible shapes {a:?} -> {b:?} for value {x}")),
        }
        Ok(())
    }

    fn get_u_i32(&mut self, x: V) {
        let i = *self.f.inst(x);
        let l = self.vals[x as usize][0];
        self.w.get(l);
        if wide(i.m) {
            self.w.op(0xA7); // i32.wrap_i64
        }
    }

    fn get_lane_reg(&mut self, x: V, m: M, r: usize) {
        let i = *self.f.inst(x);
        if i.shape == Shape::Uniform {
            let l = self.vals[x as usize][0];
            let splat_op = match m {
                M::F32 => 19,
                M::F64 => 20,
                _ if wide(m) => 18,
                _ => 17,
            };
            self.w.get(l);
            self.w.simd(splat_op);
        } else {
            self.w.get(self.vals[x as usize][r]);
        }
    }

    /// Normalize a uniform scalar on top of stack to type `m`.
    fn norm_u(&mut self, m: M) {
        match m {
            M::B => {
                self.w.i32c(0);
                self.w.op(0x47); // i32.ne
            }
            M::U8 => {
                self.w.i32c(0xFF);
                self.w.op(0x71);
            }
            M::I8 => {
                self.w.i32c(24);
                self.w.op(0x74);
                self.w.i32c(24);
                self.w.op(0x75);
            }
            M::U16 => {
                self.w.i32c(0xFFFF);
                self.w.op(0x71);
            }
            M::I16 => {
                self.w.i32c(16);
                self.w.op(0x74);
                self.w.i32c(16);
                self.w.op(0x75);
            }
            _ => {}
        }
    }

    /// Normalize a 32-bit `v128` vector on top of stack to type `m`.
    fn norm_v32(&mut self, m: M) {
        match m {
            M::B => {
                self.w.v128_i32x4([0, 0, 0, 0]);
                self.w.simd(56); // i32x4.ne
                self.w.v128_i32x4([1, 1, 1, 1]);
                self.w.simd(78); // v128.and
            }
            M::U8 => {
                self.w.v128_i32x4([0xFF; 4]);
                self.w.simd(78);
            }
            M::I8 => {
                self.w.i32c(24);
                self.w.simd(171); // i32x4.shl
                self.w.i32c(24);
                self.w.simd(172); // i32x4.shr_s
            }
            M::U16 => {
                self.w.v128_i32x4([0xFFFF; 4]);
                self.w.simd(78);
            }
            M::I16 => {
                self.w.i32c(16);
                self.w.simd(171);
                self.w.i32c(16);
                self.w.simd(172);
            }
            _ => {}
        }
    }

    /// Push `any(mask)` (`i32` 0 or 1) onto the stack.
    fn push_any(&mut self, mask: V) {
        let ks = self.vals[mask as usize].clone();
        for (idx, &k) in ks.iter().enumerate() {
            self.w.get(k);
            self.w.simd(83); // v128.any_true
            if idx > 0 {
                self.w.op(0x72); // i32.or
            }
        }
    }

    /// Push `bits(mask)` (`i32` bitmask, bit `j` = lane `j`) onto the stack.
    fn push_bits(&mut self, mask: V) {
        let ks = self.vals[mask as usize].clone();
        for (idx, &k) in ks.iter().enumerate() {
            self.w.get(k);
            self.w.simd(164); // i32x4.bitmask
            if idx > 0 {
                self.w.i32c((idx * 4) as i32);
                self.w.op(0x74); // i32.shl
                self.w.op(0x72); // i32.or
            }
        }
    }

    /// Push a 64-bit mask register `r64` (0..2*p) widened from 32-bit mask `mask`.
    fn push_mask64(&mut self, mask: V, r64: usize) {
        let k = self.vals[mask as usize][r64 / 2];
        self.w.get(k);
        self.w.simd(if r64.is_multiple_of(2) { 199 } else { 200 }); // i64x2.extend_low/high_i32x4_s
    }

    /// Return default values from the current function (leaving `fail_addr` untouched).
    fn emit_ret_default(&mut self) {
        if self.fi != 0 && self.f.ret.1 != Shape::None && self.f.ret.0 != M::VOID {
            for t in val_types(self.f.ret.0, self.f.ret.1, self.lay.p) {
                match t {
                    ValType::I32 => self.w.i32c(0),
                    ValType::I64 => self.w.i64c(0),
                    ValType::F32 => self.w.f32c(0.0),
                    ValType::F64 => self.w.f64c(0.0),
                    ValType::V128 => self.w.v128c([0; 16]),
                }
            }
        }
        self.w.ret();
    }

    /// Record fail code and return from the current function.
    fn emit_fail(&mut self, code: i32) {
        self.w.i32c(self.lay.fail_addr as i32);
        self.w.i32c(code);
        self.w.mem(0x36, 2, 0);
        self.emit_ret_default();
    }

    // ---- Individual SSA instruction lowering ------------------------------------------------------------

    fn emit_inst(&mut self, x: V, i: &Inst) -> R<()> {
        let m = i.m;
        let p = self.lay.p as usize;
        let dst = self.vals[x as usize].clone();
        match i.op {
            O::Entry | O::Param => {}
            O::Const => {
                let raw = u64::from(i.a) | u64::from(i.b) << 32;
                let v = crate::ops::norm(m, raw);
                match m {
                    M::F32 => self.w.f32c(f32::from_bits(v as u32)),
                    M::F64 => self.w.f64c(f64::from_bits(v)),
                    _ if wide(m) => self.w.i64c(v as i64),
                    _ => self.w.i32c(v as i32),
                }
                self.w.set(dst[0]);
            }
            O::Arg => {
                if self.fi == 0 {
                    let (_, pm) = self.ssa.params[i.a as usize];
                    // Load pointer `argv[i.a]`.
                    self.w.get(P_ARGV);
                    self.w.i32c((i.a * 4) as i32);
                    self.w.op(0x6A);
                    self.w.mem(0x28, 2, 0);
                    if pm.is_agg() {
                        self.w.op(0xAD); // i64.extend_i32_u (aggregate's address)
                    } else if m == M::PTR {
                        // Read 32-bit linear-memory address and zero-extend to i64.
                        self.w.mem(0x28, 0, 0);
                        self.w.op(0xAD);
                    } else {
                        self.emit_scalar_load(m);
                    }
                    self.w.set(dst[0]);
                }
            }
            O::AllLanes => {
                for &d in &dst {
                    self.w.v128c([0xFF; 16]);
                    self.w.set(d);
                }
            }
            O::NoLanes => {
                for &d in &dst {
                    self.w.v128c([0; 16]);
                    self.w.set(d);
                }
            }
            O::Undef => {
                for &d in &dst {
                    match i.shape {
                        Shape::Uniform => match m {
                            M::F32 => self.w.f32c(0.0),
                            M::F64 => self.w.f64c(0.0),
                            _ if wide(m) => self.w.i64c(0),
                            _ => self.w.i32c(0),
                        },
                        _ => self.w.v128c([0; 16]),
                    }
                    self.w.set(d);
                }
            }
            O::Global => {
                self.w.i64c(i64::from(self.lay.data_base + i.a));
                self.w.set(dst[0]);
            }
            O::Shared => {
                self.w.get(P_TG);
                self.w.i32c(i.a as i32);
                self.w.op(0x6A);
                self.w.op(0xAD);
                self.w.set(dst[0]);
            }
            O::FrameAddr => {
                if i.shape == Shape::Uniform {
                    self.w.get(P_FP);
                    self.w.i32c(i.a as i32);
                    self.w.op(0x6A);
                    self.w.op(0xAD);
                    self.w.set(dst[0]);
                } else {
                    // Each lane `j`: `fp + i.a + j * i.b` as `i64x2`.
                    let base = self.s_i64[0];
                    self.w.get(P_FP);
                    self.w.i32c(i.a as i32);
                    self.w.op(0x6A);
                    self.w.op(0xAD);
                    self.w.set(base);
                    let stride = i64::from(i.b);
                    for r in 0..dst.len() {
                        let j0 = (2 * r) as i64;
                        self.w.get(base);
                        self.w.simd(18); // i64x2.splat
                        self.w.v128_i64x2([j0 * stride, (j0 + 1) * stride]);
                        self.w.simd(206); // i64x2.add
                        self.w.set(dst[r]);
                    }
                }
            }
            O::Lid | O::Gid => {
                let dim = self.s_i32[0];
                self.get_u_i32(i.a);
                self.w.set(dim);
                let is_gid = i.op == O::Gid;
                if i.shape == Shape::Uniform {
                    self.emit_dim_base(dim, is_gid);
                    if wide(m) {
                        self.w.op(0xAD);
                    }
                    self.w.set(dst[0]);
                } else {
                    // Dim 0 adds lane index `0..w`; dims 1, 2 are uniform `0` (1-D groups) or `gy*by`/`gz*bz`.
                    let base = self.s_i32[1];
                    self.emit_dim_base(dim, is_gid);
                    self.w.set(base);
                    let is_d0 = self.s_i32[2];
                    self.w.get(dim);
                    self.w.op(0x45); // dim == 0
                    self.w.set(is_d0);
                    if wide(m) {
                        for r in 0..dst.len() {
                            let j0 = (2 * r) as i64;
                            self.w.get(base);
                            self.w.op(0xAD);
                            self.w.simd(18);
                            self.w.get(is_d0);
                            self.w.if_t(ValType::V128);
                            self.w.v128_i64x2([j0, j0 + 1]);
                            self.w.else_();
                            self.w.v128c([0; 16]);
                            self.w.end();
                            self.w.simd(206); // i64x2.add
                            self.w.set(dst[r]);
                        }
                    } else {
                        for r in 0..p {
                            let j0 = (4 * r) as i32;
                            self.w.get(base);
                            self.w.simd(17);
                            self.w.get(is_d0);
                            self.w.if_t(ValType::V128);
                            self.w.v128_i32x4([j0, j0 + 1, j0 + 2, j0 + 3]);
                            self.w.else_();
                            self.w.v128c([0; 16]);
                            self.w.end();
                            self.w.simd(174); // i32x4.add
                            self.w.set(dst[r]);
                        }
                    }
                }
            }
            O::Lane => {
                // `(lid0 + lane) & 31`
                let base = self.s_i32[0];
                self.w.get(P_LID0);
                self.w.i32c(31);
                self.w.op(0x71);
                self.w.set(base);
                for r in 0..p {
                    let j0 = (4 * r) as i32;
                    self.w.get(base);
                    self.w.simd(17);
                    self.w.v128_i32x4([j0, j0 + 1, j0 + 2, j0 + 3]);
                    self.w.simd(174);
                    self.w.v128_i32x4([31; 4]);
                    self.w.simd(78);
                    self.w.set(dst[r]);
                }
            }
            O::GroupInfo => {
                let dim = self.s_i32[0];
                self.get_u_i32(i.a);
                self.w.set(dim);
                let b = Builtin::of(u32::from(i.sub));
                self.emit_group_info(b, dim);
                if wide(m) {
                    self.w.op(0xAD);
                }
                self.w.set(dst[0]);
            }
            O::MaskOf => {
                for r in 0..p {
                    self.get_lane_reg(i.a, M::B, r);
                    self.w.v128c([0; 16]);
                    self.w.simd(56); // i32x4.ne
                    self.w.set(dst[r]);
                }
            }
            O::MAnd => {
                for r in 0..p {
                    self.w.get(self.vals[i.a as usize][r]);
                    self.w.get(self.vals[i.b as usize][r]);
                    self.w.simd(78);
                    self.w.set(dst[r]);
                }
            }
            O::MOr => {
                for r in 0..p {
                    self.w.get(self.vals[i.a as usize][r]);
                    self.w.get(self.vals[i.b as usize][r]);
                    self.w.simd(80);
                    self.w.set(dst[r]);
                }
            }
            O::MAndNot => {
                for r in 0..p {
                    self.w.get(self.vals[i.a as usize][r]);
                    self.w.get(self.vals[i.b as usize][r]);
                    self.w.simd(79); // v128.andnot(a, b) = a & !b
                    self.w.set(dst[r]);
                }
            }
            O::Any | O::AnyGroup => {
                self.push_any(i.a);
                self.w.set(dst[0]);
            }
            O::Bits => {
                self.push_bits(i.a);
                if wide(m) {
                    self.w.op(0xAD);
                }
                self.w.set(dst[0]);
            }
            O::First => {
                if self.f.inst(i.a).shape == Shape::Uniform {
                    self.w.get(self.vals[i.a as usize][0]);
                    self.w.set(dst[0]);
                } else {
                    // Spill `i.a` to `xchg_base` and load lane `ctz(bits(i.b))` (0 if empty).
                    let lane = self.s_i32[0];
                    let bits = self.s_i32[1];
                    self.push_bits(i.b);
                    self.w.tee(bits);
                    self.w.op(0x45); // bits == 0
                    self.w.if_t(ValType::I32);
                    self.w.i32c(0);
                    self.w.else_();
                    self.w.get(bits);
                    self.w.op(0x68); // i32.ctz
                    self.w.end();
                    self.w.set(lane);
                    let src = self.vals[i.a as usize].clone();
                    for (r, &reg) in src.iter().enumerate() {
                        self.w.i32c((self.lay.xchg_base + 16 * r as u32) as i32);
                        self.w.get(reg);
                        self.w.simd_mem(11, 4, 0); // v128.store
                    }
                    let step = if wide(m) { 8 } else { 4 };
                    self.w.i32c(self.lay.xchg_base as i32);
                    self.w.get(lane);
                    self.w.i32c(step);
                    self.w.op(0x6C);
                    self.w.op(0x6A);
                    match m {
                        M::F32 => self.w.mem(0x2A, 2, 0),
                        M::F64 => self.w.mem(0x2B, 3, 0),
                        _ if wide(m) => self.w.mem(0x29, 3, 0),
                        _ => {
                            self.w.mem(0x28, 2, 0);
                            self.norm_u(m);
                        }
                    }
                    self.w.set(dst[0]);
                }
            }
            O::Select => {
                if i.shape == Shape::Uniform {
                    if self.f.inst(i.a).shape == Shape::Uniform {
                        self.get_u_i32(i.a);
                    } else {
                        self.push_any(i.a);
                    }
                    self.w.if_t(uniform_val_type(m));
                    self.w.get(self.vals[i.b as usize][0]);
                    self.w.else_();
                    self.w.get(self.vals[i.c as usize][0]);
                    self.w.end();
                    self.w.set(dst[0]);
                } else if wide(m) {
                    for r in 0..dst.len() {
                        self.get_lane_reg(i.b, m, r);
                        self.get_lane_reg(i.c, m, r);
                        self.push_mask64(i.a, r);
                        // A7: i64x2.relaxed_laneselect (268) in Relaxed-SIMD mode, else v128.bitselect (82).
                        self.w.simd(if self.lay.relaxed { 268 } else { 82 });
                        self.w.set(dst[r]);
                    }
                } else {
                    for r in 0..p {
                        self.get_lane_reg(i.b, m, r);
                        self.get_lane_reg(i.c, m, r);
                        self.w.get(self.vals[i.a as usize][r]);
                        // A7: i32x4.relaxed_laneselect (267) in Relaxed-SIMD mode, else v128.bitselect (82).
                        self.w.simd(if self.lay.relaxed { 267 } else { 82 });
                        self.w.set(dst[r]);
                    }
                }
            }
            O::Bin => self.emit_bin(x, i)?,
            O::Un => self.emit_un(x, i)?,
            O::Cast => self.emit_cast(x, i)?,
            O::LaneOp => self.emit_lane_op(x, i)?,
            O::Load => self.emit_load(x, i)?,
            O::Store => self.emit_store(i)?,
            O::Copy | O::Zero => self.emit_copy_zero(i)?,
            O::Atomic => self.emit_atomic(x, i)?,
            O::Shuffle => self.emit_shuffle(x, i)?,
            O::Reduce => self.emit_reduce(x, i)?,
            O::Agree => {
                if m != M::VOID && i.shape != Shape::None {
                    self.w.get(self.vals[i.c as usize][0]);
                    self.w.set(dst[0]);
                }
            }
            O::Bar | O::SgBar | O::Yield | O::Prefetch => {}
            O::Clock => {
                self.w.i64c(0);
                self.w.set(dst[0]);
            }
            O::LanesAllEqual => {
                if self.f.inst(i.a).shape == Shape::Uniform {
                    self.w.i32c(1);
                    self.w.set(dst[0]);
                } else {
                    // Conservative chunk-local hint on WASM: false unless statically uniform.
                    self.w.i32c(0);
                    self.w.set(dst[0]);
                }
            }
            O::Call => self.emit_call(x, i)?,
            O::MatrixGemm | O::MatrixSgMma => return err("wasm: CPU matrix unit builtins are not supported"),
            O::Jump | O::Br | O::Switch | O::Ret | O::Halt => unreachable!(),
        }
        Ok(())
    }

    fn emit_dim_base(&mut self, dim: u32, is_gid: bool) {
        // dim == 0 => lid0 (+ gx * bx if is_gid)
        // dim == 1 => 0 (+ gy * by if is_gid)
        // dim == 2 => 0 (+ gz * bz if is_gid)
        self.w.get(dim);
        self.w.op(0x45); // dim == 0
        self.w.if_t(ValType::I32);
        self.w.get(P_LID0);
        if is_gid {
            self.w.get(P_GX);
            self.w.get(P_BX);
            self.w.op(0x6C);
            self.w.op(0x6A);
        }
        self.w.else_();
        if is_gid {
            self.w.get(dim);
            self.w.i32c(1);
            self.w.op(0x46);
            self.w.if_t(ValType::I32);
            self.w.get(P_GY);
            self.w.get(P_BY);
            self.w.op(0x6C);
            self.w.else_();
            self.w.get(dim);
            self.w.i32c(2);
            self.w.op(0x46);
            self.w.if_t(ValType::I32);
            self.w.get(P_GZ);
            self.w.get(P_BZ);
            self.w.op(0x6C);
            self.w.else_();
            self.w.i32c(0);
            self.w.end();
            self.w.end();
        } else {
            self.w.i32c(0);
        }
        self.w.end();
    }

    fn emit_group_info(&mut self, b: Builtin, dim: u32) {
        let pick3 = |w: &mut W, p0: u32, p1: u32, p2: u32, def: i32| {
            w.get(dim);
            w.op(0x45);
            w.if_t(ValType::I32);
            w.get(p0);
            w.else_();
            w.get(dim);
            w.i32c(1);
            w.op(0x46);
            w.if_t(ValType::I32);
            w.get(p1);
            w.else_();
            w.get(dim);
            w.i32c(2);
            w.op(0x46);
            w.if_t(ValType::I32);
            w.get(p2);
            w.else_();
            w.i32c(def);
            w.end();
            w.end();
            w.end();
        };
        match b {
            Builtin::GroupId => pick3(&mut self.w, P_GX, P_GY, P_GZ, 0),
            Builtin::LocalSize => pick3(&mut self.w, P_BX, P_BY, P_BZ, 1),
            Builtin::NumGroups => pick3(&mut self.w, P_NX, P_NY, P_NZ, 1),
            Builtin::GlobalSize => {
                pick3(&mut self.w, P_BX, P_BY, P_BZ, 1);
                pick3(&mut self.w, P_NX, P_NY, P_NZ, 1);
                self.w.op(0x6C);
            }
            _ => self.w.i32c(0),
        }
    }

    // ---- Arithmetic & Bitwise (Uniform & SIMD128) -------------------------------------------------------

    fn emit_bin(&mut self, x: V, i: &Inst) -> R<()> {
        let op = Op::of(u32::from(i.sub));
        let om = M(i.d);
        let rm = i.m;
        let dst = self.vals[x as usize].clone();

        if i.shape == Shape::Uniform {
            let la = self.vals[i.a as usize][0];
            let lb = self.vals[i.b as usize][0];
            if matches!(op, Op::Div | Op::Rem) && !om.float() {
                self.emit_u_div(op, om, la, lb, i.c);
                self.w.set(dst[0]);
                return Ok(());
            }
            self.w.get(la);
            self.w.get(lb);
            self.emit_scalar_bin(op, om)?;
            if !op.compares() {
                self.norm_u(rm);
            }
            self.w.set(dst[0]);
            return Ok(());
        }

        // Lanes: SIMD128!
        let p = self.lay.p as usize;
        if wide(om) {
            // 64-bit lanes (`i64x2` / `f64x2`, 2 * p regs).
            if matches!(op, Op::Div | Op::Rem) && !om.float() {
                return self.emit_lanes_div64(op, om, i.a, i.b, i.c, &dst);
            }
            if matches!(op, Op::Shl | Op::Shr) {
                return self.emit_lanes_shift64(op, om, i.a, i.b, &dst);
            }
            if op.compares() {
                // Compare two `i64x2`/`f64x2` regs -> pack 4 boolean results into one `i32x4` reg (& 1).
                let t0 = self.s_v128[0];
                let t1 = self.s_v128[1];
                for r in 0..p {
                    self.emit_cmp64_reg(op, om, i.a, i.b, 2 * r);
                    self.w.set(t0);
                    self.emit_cmp64_reg(op, om, i.a, i.b, 2 * r + 1);
                    self.w.set(t1);
                    self.w.get(t0);
                    self.w.get(t1);
                    // Low 32 bits of each 64-bit comparison mask -> 4 i32 lanes.
                    self.w.shuffle([0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27]);
                    self.w.v128_i32x4([1, 1, 1, 1]);
                    self.w.simd(78);
                    self.w.set(dst[r]);
                }
                return Ok(());
            }
            for r in 0..2 * p {
                self.get_lane_reg(i.a, om, r);
                self.get_lane_reg(i.b, om, r);
                match (op, om) {
                    (Op::Add, M::F64) => self.w.simd(240),
                    (Op::Sub, M::F64) => self.w.simd(241),
                    (Op::Mul, M::F64) => self.w.simd(242),
                    (Op::Div, M::F64) => self.w.simd(243),
                    (Op::Add, _) => self.w.simd(206),
                    (Op::Sub, _) => self.w.simd(209),
                    (Op::Mul, _) => self.w.simd(213),
                    (Op::And, _) => self.w.simd(78),
                    (Op::Or, _) => self.w.simd(80),
                    (Op::Xor, _) => self.w.simd(81),
                    _ => return err(format!("wasm: unsupported 64-bit lane bin {op:?} {om:?}")),
                }
                self.w.set(dst[r]);
            }
            return Ok(());
        }

        // 32-bit (or narrower) lanes (`i32x4` / `f32x4`, p regs).
        if matches!(op, Op::Div | Op::Rem) && !om.float() {
            return self.emit_lanes_div32(op, om, i.a, i.b, i.c, &dst);
        }
        if matches!(op, Op::Shl | Op::Shr) {
            return self.emit_lanes_shift32(op, om, i.a, i.b, &dst);
        }
        for r in 0..p {
            self.get_lane_reg(i.a, om, r);
            self.get_lane_reg(i.b, om, r);
            match (op, om) {
                (Op::Add, M::F32) => self.w.simd(228),
                (Op::Sub, M::F32) => self.w.simd(229),
                (Op::Mul, M::F32) => self.w.simd(230),
                (Op::Div, M::F32) => self.w.simd(231),
                (Op::Add, _) => self.w.simd(174),
                (Op::Sub, _) => self.w.simd(177),
                (Op::Mul, _) => self.w.simd(181),
                (Op::And, _) => self.w.simd(78),
                (Op::Or, _) => self.w.simd(80),
                (Op::Xor, _) => self.w.simd(81),
                (Op::Eq, M::F32) => self.w.simd(65),
                (Op::Ne, M::F32) => self.w.simd(66),
                (Op::Lt, M::F32) => self.w.simd(67),
                (Op::Gt, M::F32) => self.w.simd(68),
                (Op::Le, M::F32) => self.w.simd(69),
                (Op::Ge, M::F32) => self.w.simd(70),
                (Op::Eq, _) => self.w.simd(55),
                (Op::Ne, _) => self.w.simd(56),
                (Op::Lt, _) => self.w.simd(if om.signed() { 57 } else { 58 }),
                (Op::Gt, _) => self.w.simd(if om.signed() { 59 } else { 60 }),
                (Op::Le, _) => self.w.simd(if om.signed() { 61 } else { 62 }),
                (Op::Ge, _) => self.w.simd(if om.signed() { 63 } else { 64 }),
                _ => return err(format!("wasm: unsupported 32-bit lane bin {op:?} {om:?}")),
            }
            if op.compares() {
                self.w.v128_i32x4([1, 1, 1, 1]);
                self.w.simd(78);
            } else {
                self.norm_v32(rm);
            }
            self.w.set(dst[r]);
        }
        Ok(())
    }

    fn emit_cmp64_reg(&mut self, op: Op, om: M, a: V, b: V, r: usize) {
        if om == M::F64 {
            self.get_lane_reg(a, om, r);
            self.get_lane_reg(b, om, r);
            self.w.simd(match op {
                Op::Eq => 71,
                Op::Ne => 72,
                Op::Lt => 73,
                Op::Gt => 74,
                Op::Le => 75,
                _ => 76,
            });
            return;
        }
        self.get_lane_reg(a, om, r);
        let unsigned_ord = !om.signed() && matches!(op, Op::Lt | Op::Le | Op::Gt | Op::Ge);
        if unsigned_ord {
            self.w.v128_i64x2([i64::MIN, i64::MIN]);
            self.w.simd(81); // flip sign bit
        }
        self.get_lane_reg(b, om, r);
        if unsigned_ord {
            self.w.v128_i64x2([i64::MIN, i64::MIN]);
            self.w.simd(81);
        }
        self.w.simd(match op {
            Op::Eq => 214,
            Op::Ne => 215,
            Op::Lt => 216,
            Op::Gt => 217,
            Op::Le => 218,
            _ => 219,
        });
    }

    fn emit_scalar_bin(&mut self, op: Op, m: M) -> R<()> {
        match (op, m) {
            (Op::Add, M::F32) => self.w.op(0x92),
            (Op::Sub, M::F32) => self.w.op(0x93),
            (Op::Mul, M::F32) => self.w.op(0x94),
            (Op::Div, M::F32) => self.w.op(0x95),
            (Op::Eq, M::F32) => self.w.op(0x5B),
            (Op::Ne, M::F32) => self.w.op(0x5C),
            (Op::Lt, M::F32) => self.w.op(0x5D),
            (Op::Gt, M::F32) => self.w.op(0x5E),
            (Op::Le, M::F32) => self.w.op(0x5F),
            (Op::Ge, M::F32) => self.w.op(0x60),
            (Op::Add, M::F64) => self.w.op(0xA0),
            (Op::Sub, M::F64) => self.w.op(0xA1),
            (Op::Mul, M::F64) => self.w.op(0xA2),
            (Op::Div, M::F64) => self.w.op(0xA3),
            (Op::Eq, M::F64) => self.w.op(0x61),
            (Op::Ne, M::F64) => self.w.op(0x62),
            (Op::Lt, M::F64) => self.w.op(0x63),
            (Op::Gt, M::F64) => self.w.op(0x64),
            (Op::Le, M::F64) => self.w.op(0x65),
            (Op::Ge, M::F64) => self.w.op(0x66),
            _ if wide(m) => self.w.op(match op {
                Op::Add => 0x7C,
                Op::Sub => 0x7D,
                Op::Mul => 0x7E,
                Op::And => 0x83,
                Op::Or => 0x84,
                Op::Xor => 0x85,
                Op::Shl => 0x86,
                Op::Shr => if m.signed() { 0x87 } else { 0x88 },
                Op::Eq => 0x51,
                Op::Ne => 0x52,
                Op::Lt => if m.signed() { 0x53 } else { 0x54 },
                Op::Gt => if m.signed() { 0x55 } else { 0x56 },
                Op::Le => if m.signed() { 0x57 } else { 0x58 },
                Op::Ge => if m.signed() { 0x59 } else { 0x5A },
                _ => return err(format!("wasm: scalar 64-bit bin {op:?}")),
            }),
            _ => self.w.op(match op {
                Op::Add => 0x6A,
                Op::Sub => 0x6B,
                Op::Mul => 0x6C,
                Op::And => 0x71,
                Op::Or => 0x72,
                Op::Xor => 0x73,
                Op::Shl => 0x74,
                Op::Shr => if m.signed() { 0x75 } else { 0x76 },
                Op::Eq => 0x46,
                Op::Ne => 0x47,
                Op::Lt => if m.signed() { 0x48 } else { 0x49 },
                Op::Gt => if m.signed() { 0x4A } else { 0x4B },
                Op::Le => if m.signed() { 0x4C } else { 0x4D },
                Op::Ge => if m.signed() { 0x4E } else { 0x4F },
                _ => return err(format!("wasm: scalar 32-bit bin {op:?}")),
            }),
        }
        Ok(())
    }

    fn emit_u_div(&mut self, op: Op, m: M, la: u32, lb: u32, mask: V) {
        let code = if op == Op::Div { FAIL_DIV } else { FAIL_REM };
        let z = self.s_i32[0];
        if wide(m) {
            self.w.get(lb);
            self.w.op(0x50); // i64.eqz
        } else {
            self.w.get(lb);
            self.w.op(0x45); // i32.eqz
        }
        self.w.set(z);
        if mask != NONE {
            self.w.get(z);
            self.push_any(mask);
            self.w.op(0x71);
        } else {
            self.w.get(z);
        }
        self.w.if_();
        self.emit_fail(code);
        self.w.end();
        self.emit_safe_div_val(op, m, la, lb, z);
    }

    fn emit_safe_div_val(&mut self, op: Op, m: M, la: u32, lb: u32, is_zero_i32: u32) {
        if wide(m) {
            let safe = self.s_i64[2];
            self.w.i64c(1);
            self.w.get(lb);
            self.w.get(is_zero_i32);
            self.w.op(0x1B); // select(1, lb, is_zero)
            self.w.set(safe);
            if m.signed() {
                // Guard i64::MIN / -1 (which traps in WASM).
                self.w.get(safe);
                self.w.i64c(-1);
                self.w.op(0x51);
                self.w.if_t(ValType::I64);
                if op == Op::Div {
                    self.w.i64c(0);
                    self.w.get(la);
                    self.w.op(0x7D);
                } else {
                    self.w.i64c(0);
                }
                self.w.else_();
                self.w.get(la);
                self.w.get(safe);
                self.w.op(if op == Op::Div { 0x7F } else { 0x81 });
                self.w.end();
            } else {
                self.w.get(la);
                self.w.get(safe);
                self.w.op(if op == Op::Div { 0x80 } else { 0x82 });
            }
        } else {
            let safe = self.s_i32[2];
            self.w.i32c(1);
            self.w.get(lb);
            self.w.get(is_zero_i32);
            self.w.op(0x1B);
            self.w.set(safe);
            if m.signed() {
                self.w.get(safe);
                self.w.i32c(-1);
                self.w.op(0x46);
                self.w.if_t(ValType::I32);
                if op == Op::Div {
                    self.w.i32c(0);
                    self.w.get(la);
                    self.w.op(0x6B);
                } else {
                    self.w.i32c(0);
                }
                self.w.else_();
                self.w.get(la);
                self.w.get(safe);
                self.w.op(if op == Op::Div { 0x6D } else { 0x6F });
                self.w.end();
            } else {
                self.w.get(la);
                self.w.get(safe);
                self.w.op(if op == Op::Div { 0x6E } else { 0x70 });
            }
            self.norm_u(m);
        }
    }

    fn emit_lanes_div32(&mut self, op: Op, m: M, a: V, b: V, mask: V, dst: &[u32]) -> R<()> {
        let code = if op == Op::Div { FAIL_DIV } else { FAIL_REM };
        let va = self.s_v128[0];
        let vb = self.s_v128[1];
        let vr = self.s_v128[2];
        let la = self.s_i32[0];
        let lb = self.s_i32[1];
        let bits = self.s_i32[3];
        for r in 0..dst.len() {
            self.get_lane_reg(a, m, r);
            self.w.set(va);
            self.get_lane_reg(b, m, r);
            self.w.set(vb);
            if mask != NONE {
                self.w.get(self.vals[mask as usize][r]);
                self.w.simd(164); // i32x4.bitmask
            } else {
                self.w.i32c(0xF);
            }
            self.w.set(bits);
            self.w.v128c([0; 16]);
            self.w.set(vr);
            for lane in 0..4u8 {
                self.w.get(bits);
                self.w.i32c(1 << lane);
                self.w.op(0x71);
                self.w.if_();
                self.w.get(va);
                self.w.simd_lane(27, lane); // i32x4.extract_lane
                self.w.set(la);
                self.w.get(vb);
                self.w.simd_lane(27, lane);
                self.w.tee(lb);
                self.w.op(0x45);
                self.w.if_();
                self.emit_fail(code);
                self.w.end();
                self.w.get(vr);
                self.w.i32c(0);
                self.w.set(self.s_i32[2]); // non-zero flag = 0
                self.emit_safe_div_val(op, m, la, lb, self.s_i32[2]);
                self.w.simd_lane(28, lane); // i32x4.replace_lane
                self.w.set(vr);
                self.w.end();
            }
            self.w.get(vr);
            self.w.set(dst[r]);
        }
        Ok(())
    }

    fn emit_lanes_div64(&mut self, op: Op, m: M, a: V, b: V, mask: V, dst: &[u32]) -> R<()> {
        let code = if op == Op::Div { FAIL_DIV } else { FAIL_REM };
        let va = self.s_v128[0];
        let vb = self.s_v128[1];
        let vr = self.s_v128[2];
        let la = self.s_i64[0];
        let lb = self.s_i64[1];
        let bits = self.s_i32[3];
        for r in 0..dst.len() {
            self.get_lane_reg(a, m, r);
            self.w.set(va);
            self.get_lane_reg(b, m, r);
            self.w.set(vb);
            if mask != NONE {
                self.push_mask64(mask, r);
                self.w.simd(196); // i64x2.bitmask
            } else {
                self.w.i32c(0x3);
            }
            self.w.set(bits);
            self.w.v128c([0; 16]);
            self.w.set(vr);
            for lane in 0..2u8 {
                self.w.get(bits);
                self.w.i32c(1 << lane);
                self.w.op(0x71);
                self.w.if_();
                self.w.get(va);
                self.w.simd_lane(29, lane); // i64x2.extract_lane
                self.w.set(la);
                self.w.get(vb);
                self.w.simd_lane(29, lane);
                self.w.tee(lb);
                self.w.op(0x50);
                self.w.if_();
                self.emit_fail(code);
                self.w.end();
                self.w.get(vr);
                self.w.i32c(0);
                self.w.set(self.s_i32[0]);
                self.emit_safe_div_val(op, m, la, lb, self.s_i32[0]);
                self.w.simd_lane(30, lane); // i64x2.replace_lane
                self.w.set(vr);
                self.w.end();
            }
            self.w.get(vr);
            self.w.set(dst[r]);
        }
        Ok(())
    }

    fn emit_lanes_shift32(&mut self, op: Op, m: M, a: V, b: V, dst: &[u32]) -> R<()> {
        let mask_amt = (m.bits().max(1) - 1) as i32;
        if self.f.inst(b).shape == Shape::Uniform {
            let amt = self.s_i32[0];
            self.get_u_i32(b);
            self.w.i32c(mask_amt);
            self.w.op(0x71);
            self.w.set(amt);
            let sop = match (op, m.signed()) {
                (Op::Shl, _) => 171,
                (_, true) => 172,
                _ => 173,
            };
            for r in 0..dst.len() {
                self.get_lane_reg(a, m, r);
                self.w.get(amt);
                self.w.simd(sop);
                self.norm_v32(m);
                self.w.set(dst[r]);
            }
            return Ok(());
        }
        // Per-lane shift count: WASM SIMD shifts all lanes by one count, so extract/shift/replace per lane.
        let va = self.s_v128[0];
        let vb = self.s_v128[1];
        let vr = self.s_v128[2];
        let sop = match (op, m.signed()) {
            (Op::Shl, _) => 0x74,
            (_, true) => 0x75,
            _ => 0x76,
        };
        for r in 0..dst.len() {
            self.get_lane_reg(a, m, r);
            self.w.set(va);
            self.get_lane_reg(b, m, r);
            self.w.set(vb);
            self.w.v128c([0; 16]);
            self.w.set(vr);
            for lane in 0..4u8 {
                self.w.get(vr);
                self.w.get(va);
                self.w.simd_lane(27, lane);
                self.w.get(vb);
                self.w.simd_lane(27, lane);
                self.w.i32c(mask_amt);
                self.w.op(0x71);
                self.w.op(sop);
                self.w.simd_lane(28, lane);
                self.w.set(vr);
            }
            self.w.get(vr);
            self.norm_v32(m);
            self.w.set(dst[r]);
        }
        Ok(())
    }

    fn emit_lanes_shift64(&mut self, op: Op, m: M, a: V, b: V, dst: &[u32]) -> R<()> {
        if self.f.inst(b).shape == Shape::Uniform {
            let amt = self.s_i32[0];
            self.get_u_i32(b);
            self.w.i32c(63);
            self.w.op(0x71);
            self.w.set(amt);
            let sop = match (op, m.signed()) {
                (Op::Shl, _) => 203,
                (_, true) => 204,
                _ => 205,
            };
            for r in 0..dst.len() {
                self.get_lane_reg(a, m, r);
                self.w.get(amt);
                self.w.simd(sop);
                self.w.set(dst[r]);
            }
            return Ok(());
        }
        let va = self.s_v128[0];
        let vb = self.s_v128[1];
        let vr = self.s_v128[2];
        let sop = match (op, m.signed()) {
            (Op::Shl, _) => 0x86,
            (_, true) => 0x87,
            _ => 0x88,
        };
        for r in 0..dst.len() {
            self.get_lane_reg(a, m, r);
            self.w.set(va);
            self.get_lane_reg(b, m, r);
            self.w.set(vb);
            self.w.v128c([0; 16]);
            self.w.set(vr);
            for lane in 0..2u8 {
                self.w.get(vr);
                self.w.get(va);
                self.w.simd_lane(29, lane);
                self.w.get(vb);
                self.w.simd_lane(29, lane);
                self.w.op(sop);
                self.w.simd_lane(30, lane);
                self.w.set(vr);
            }
            self.w.get(vr);
            self.w.set(dst[r]);
        }
        Ok(())
    }

    fn emit_un(&mut self, x: V, i: &Inst) -> R<()> {
        let op = Op::of(u32::from(i.sub));
        let m = i.m;
        let am = self.f.inst(i.a).m;
        let dst = self.vals[x as usize].clone();
        if i.shape == Shape::Uniform {
            let la = self.vals[i.a as usize][0];
            match op {
                Op::Neg => match m {
                    M::F32 => { self.w.get(la); self.w.op(0x8C); }
                    M::F64 => { self.w.get(la); self.w.op(0x9A); }
                    _ if wide(m) => { self.w.i64c(0); self.w.get(la); self.w.op(0x7D); }
                    _ => { self.w.i32c(0); self.w.get(la); self.w.op(0x6B); self.norm_u(m); }
                },
                Op::Not => {
                    self.w.get(la);
                    if wide(m) {
                        self.w.i64c(-1);
                        self.w.op(0x85);
                    } else {
                        self.w.i32c(-1);
                        self.w.op(0x73);
                        self.norm_u(m);
                    }
                }
                Op::LNot => {
                    self.w.get(la);
                    match am {
                        M::F32 => { self.w.f32c(0.0); self.w.op(0x5B); }
                        M::F64 => { self.w.f64c(0.0); self.w.op(0x61); }
                        _ if wide(am) => self.w.op(0x50),
                        _ => self.w.op(0x45),
                    }
                }
                _ => return err(format!("wasm: unexpected uniform unary {op:?}")),
            }
            self.w.set(dst[0]);
            return Ok(());
        }
        // Lanes
        for r in 0..dst.len() {
            match op {
                Op::Neg => {
                    self.get_lane_reg(i.a, m, r);
                    match m {
                        M::F32 => self.w.simd(225),
                        M::F64 => self.w.simd(237),
                        _ if wide(m) => self.w.simd(193),
                        _ => { self.w.simd(161); self.norm_v32(m); }
                    }
                }
                Op::Not => {
                    self.get_lane_reg(i.a, m, r);
                    self.w.simd(77); // v128.not
                    if !wide(m) {
                        self.norm_v32(m);
                    }
                }
                Op::LNot => {
                    if wide(am) {
                        let t0 = self.s_v128[0];
                        let t1 = self.s_v128[1];
                        for k in 0..2 {
                            self.get_lane_reg(i.a, am, 2 * r + k);
                            self.w.v128c([0; 16]);
                            self.w.simd(if am == M::F64 { 71 } else { 214 });
                            self.w.set(if k == 0 { t0 } else { t1 });
                        }
                        self.w.get(t0);
                        self.w.get(t1);
                        self.w.shuffle([0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27]);
                    } else {
                        self.get_lane_reg(i.a, am, r);
                        self.w.v128c([0; 16]);
                        self.w.simd(if am == M::F32 { 65 } else { 55 });
                    }
                    self.w.v128_i32x4([1, 1, 1, 1]);
                    self.w.simd(78);
                }
                _ => return err(format!("wasm: unexpected lane unary {op:?}")),
            }
            self.w.set(dst[r]);
        }
        Ok(())
    }

    // ---- Casts ------------------------------------------------------------------------------------------

    fn emit_cast(&mut self, x: V, i: &Inst) -> R<()> {
        let to = i.m;
        let from = M(i.b);
        let dst = self.vals[x as usize].clone();
        if i.shape == Shape::Uniform {
            self.w.get(self.vals[i.a as usize][0]);
            self.emit_scalar_cast(from, to)?;
            self.w.set(dst[0]);
            return Ok(());
        }
        let p = self.lay.p as usize;
        match (wide(from), wide(to)) {
            (false, false) => {
                for r in 0..p {
                    self.get_lane_reg(i.a, from, r);
                    match (from, to) {
                        (M::F32, M::F32) => {}
                        (M::F32, M::B) => {
                            self.w.v128c([0; 16]);
                            self.w.simd(66); // f32x4.ne
                            self.w.v128_i32x4([1; 4]);
                            self.w.simd(78);
                        }
                        (M::F32, _) => {
                            self.w.simd(if to.signed() { 248 } else { 249 }); // i32x4.trunc_sat_f32x4_s/u
                            self.norm_v32(to);
                        }
                        (_, M::F32) => {
                            self.w.simd(if from.signed() { 250 } else { 251 }); // f32x4.convert_i32x4_s/u
                        }
                        _ => self.norm_v32(to),
                    }
                    self.w.set(dst[r]);
                }
            }
            (false, true) => {
                // 32-bit -> 64-bit: each 4-lane `v128` expands into two 2-lane `v128`s.
                let va = self.s_v128[0];
                for r in 0..p {
                    self.get_lane_reg(i.a, from, r);
                    self.w.set(va);
                    for half in 0..2 {
                        self.w.get(va);
                        match (from, to) {
                            (M::F32, M::F64) => {
                                if half == 1 {
                                    self.w.get(va);
                                    self.w.shuffle([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7]);
                                }
                                self.w.simd(95); // f64x2.promote_low_f32x4
                            }
                            (M::F32, _) => {
                                // Promote to f64 then scalar trunc_sat to i64 per lane.
                                let vr = self.s_v128[1];
                                self.w.v128c([0; 16]);
                                self.w.set(vr);
                                for lane in 0..2u8 {
                                    self.w.get(vr);
                                    self.w.get(va);
                                    self.w.simd_lane(31, (2 * half) as u8 + lane); // f32x4.extract_lane
                                    self.w.fc(if to.signed() { 4 } else { 5 }); // i64.trunc_sat_f32_s/u
                                    self.w.simd_lane(30, lane);
                                    self.w.set(vr);
                                }
                                self.w.get(vr);
                            }
                            (_, M::F64) => {
                                if half == 1 {
                                    self.w.get(va);
                                    self.w.shuffle([8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7]);
                                }
                                self.w.simd(if from.signed() { 254 } else { 255 }); // f64x2.convert_low_i32x4_s/u
                            }
                            _ => {
                                let op = match (half, from.signed()) {
                                    (0, true) => 199,
                                    (1, true) => 200,
                                    (0, false) => 201,
                                    _ => 202,
                                };
                                self.w.simd(op);
                            }
                        }
                        self.w.set(dst[2 * r + half]);
                    }
                }
            }
            (true, false) => {
                // 64-bit -> 32-bit: pair two 2-lane `v128`s into one 4-lane `v128`.
                let t0 = self.s_v128[0];
                let t1 = self.s_v128[1];
                for r in 0..p {
                    for half in 0..2 {
                        self.get_lane_reg(i.a, from, 2 * r + half);
                        match (from, to) {
                            (M::F64, M::F32) => self.w.simd(94), // f32x4.demote_f64x2_zero
                            (M::F64, M::B) => {
                                self.w.v128c([0; 16]);
                                self.w.simd(72); // f64x2.ne
                            }
                            (M::F64, _) => self.w.simd(if to.signed() { 252 } else { 253 }),
                            (_, M::F32) => {
                                let vsrc = self.s_v128[2];
                                let vr = self.s_v128[3];
                                self.w.set(vsrc);
                                self.w.v128c([0; 16]);
                                self.w.set(vr);
                                for lane in 0..2u8 {
                                    self.w.get(vr);
                                    self.w.get(vsrc);
                                    self.w.simd_lane(29, lane);
                                    self.w.op(if from.signed() { 0xB4 } else { 0xB5 });
                                    self.w.simd_lane(32, lane); // f32x4.replace_lane
                                    self.w.set(vr);
                                }
                                self.w.get(vr);
                            }
                            (_, M::B) => {
                                self.w.v128c([0; 16]);
                                self.w.simd(215); // i64x2.ne
                            }
                            _ => {}
                        }
                        self.w.set(if half == 0 { t0 } else { t1 });
                    }
                    self.w.get(t0);
                    self.w.get(t1);
                    let packed_low = matches!((from, to), (M::F64, M::F32) | (M::F64, _) | (_, M::F32)) && to != M::B;
                    if packed_low {
                        self.w.shuffle([0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23]);
                    } else {
                        self.w.shuffle([0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27]);
                    }
                    self.norm_v32(to);
                    self.w.set(dst[r]);
                }
            }
            (true, true) => {
                // 64-bit -> 64-bit
                let va = self.s_v128[0];
                let vr = self.s_v128[1];
                for r in 0..2 * p {
                    self.get_lane_reg(i.a, from, r);
                    match (from, to) {
                        (M::F64, M::F64) => {}
                        (M::F64, _) => {
                            self.w.set(va);
                            self.w.v128c([0; 16]);
                            self.w.set(vr);
                            for lane in 0..2u8 {
                                self.w.get(vr);
                                self.w.get(va);
                                self.w.simd_lane(33, lane);
                                self.w.fc(if to.signed() { 6 } else { 7 });
                                self.w.simd_lane(30, lane);
                                self.w.set(vr);
                            }
                            self.w.get(vr);
                        }
                        (_, M::F64) => {
                            self.w.set(va);
                            self.w.v128c([0; 16]);
                            self.w.set(vr);
                            for lane in 0..2u8 {
                                self.w.get(vr);
                                self.w.get(va);
                                self.w.simd_lane(29, lane);
                                self.w.op(if from.signed() { 0xB9 } else { 0xBA });
                                self.w.simd_lane(34, lane);
                                self.w.set(vr);
                            }
                            self.w.get(vr);
                        }
                        _ => {}
                    }
                    self.w.set(dst[r]);
                }
            }
        }
        Ok(())
    }

    fn emit_scalar_cast(&mut self, from: M, to: M) -> R<()> {
        if from == to {
            return Ok(());
        }
        match (from, to) {
            (M::F32, M::F64) => self.w.op(0xBB),
            (M::F64, M::F32) => self.w.op(0xB6),
            (M::F32, M::B) => { self.w.f32c(0.0); self.w.op(0x5C); }
            (M::F64, M::B) => { self.w.f64c(0.0); self.w.op(0x62); }
            (M::F32, _) if wide(to) => self.w.fc(if to.signed() { 4 } else { 5 }),
            (M::F32, _) => { self.w.fc(if to.signed() { 0 } else { 1 }); self.norm_u(to); }
            (M::F64, _) if wide(to) => self.w.fc(if to.signed() { 6 } else { 7 }),
            (M::F64, _) => { self.w.fc(if to.signed() { 2 } else { 3 }); self.norm_u(to); }
            (_, M::F32) if wide(from) => self.w.op(if from.signed() { 0xB4 } else { 0xB5 }),
            (_, M::F32) => self.w.op(if from.signed() { 0xB2 } else { 0xB3 }),
            (_, M::F64) if wide(from) => self.w.op(if from.signed() { 0xB9 } else { 0xBA }),
            (_, M::F64) => self.w.op(if from.signed() { 0xB7 } else { 0xB8 }),
            (_, M::B) if wide(from) => { self.w.i64c(0); self.w.op(0x52); }
            _ if wide(from) && !wide(to) => { self.w.op(0xA7); self.norm_u(to); }
            _ if !wide(from) && wide(to) => self.w.op(if from.signed() { 0xAC } else { 0xAD }),
            _ if wide(from) && wide(to) => {}
            _ => self.norm_u(to),
        }
        Ok(())
    }

    // ---- LaneOps (Popcount, Clz, MulHi, As, Min, Max, Fma) ----------------------------------------------

    fn emit_lane_op(&mut self, x: V, i: &Inst) -> R<()> {
        let b = Builtin::of(u32::from(i.sub));
        let m = i.m;
        let from = M(i.c);
        let dst = self.vals[x as usize].clone();

        if i.shape == Shape::Uniform {
            let la = self.vals[i.a as usize][0];
            match b {
                Builtin::Popcount => {
                    self.w.get(la);
                    if wide(from) {
                        self.w.op(0x7B); // i64.popcnt
                        if !wide(m) { self.w.op(0xA7); }
                    } else {
                        self.w.op(0x69); // i32.popcnt
                        if wide(m) { self.w.op(0xAD); }
                    }
                }
                Builtin::Clz => {
                    self.w.get(la);
                    if wide(from) {
                        self.w.op(0x79);
                        if !wide(m) { self.w.op(0xA7); }
                    } else {
                        self.w.op(0x67);
                        if wide(m) { self.w.op(0xAD); }
                    }
                }
                Builtin::MulHi => {
                    let lb = self.vals[i.b as usize][0];
                    if wide(m) {
                        // 64x64 -> high 64 bits via 32-bit partial products.
                        self.emit_u_mulhi64(la, lb, m.signed());
                    } else {
                        self.w.get(la);
                        self.w.op(if m.signed() { 0xAC } else { 0xAD });
                        self.w.get(lb);
                        self.w.op(if m.signed() { 0xAC } else { 0xAD });
                        self.w.op(0x7E);
                        self.w.i64c(32);
                        self.w.op(0x88);
                        self.w.op(0xA7);
                    }
                }
                Builtin::As => {
                    self.w.get(la);
                    match (from, m) {
                        (M::F32, _) if !m.float() && !wide(m) => { self.w.op(0xBC); self.norm_u(m); }
                        (_, M::F32) if !from.float() && !wide(from) => self.w.op(0xBE),
                        (M::F64, _) if !m.float() && wide(m) => self.w.op(0xBD),
                        (_, M::F64) if !from.float() && wide(from) => self.w.op(0xBF),
                        _ => self.emit_scalar_cast(from, m)?,
                    }
                }
                Builtin::Min | Builtin::Max => {
                    let lb = self.vals[i.b as usize][0];
                    let is_min = b == Builtin::Min;
                    match m {
                        M::F32 => { self.w.get(la); self.w.get(lb); self.w.op(if is_min { 0x96 } else { 0x97 }); }
                        M::F64 => { self.w.get(la); self.w.get(lb); self.w.op(if is_min { 0xA4 } else { 0xA5 }); }
                        _ => {
                            self.w.get(la);
                            self.w.get(lb);
                            self.w.get(la);
                            self.w.get(lb);
                            self.emit_scalar_bin(if is_min { Op::Lt } else { Op::Gt }, m)?;
                            self.w.op(0x1B); // select(la, lb, cmp)
                        }
                    }
                }
                Builtin::Fma => {
                    let lb = self.vals[i.b as usize][0];
                    let lc = self.vals[i.d as usize][0];
                    self.w.get(la);
                    self.w.get(lb);
                    self.w.op(if m == M::F64 { 0xA2 } else { 0x94 });
                    self.w.get(lc);
                    self.w.op(if m == M::F64 { 0xA0 } else { 0x92 });
                }
                Builtin::Sqrt => {
                    self.w.get(la);
                    self.w.op(if m == M::F64 { 0x9F } else { 0x91 });
                }
                _ => return err(format!("wasm: unsupported uniform lane_op {b:?}")),
            }
            self.w.set(dst[0]);
            return Ok(());
        }

        // Lanes: SIMD128!
        for r in 0..dst.len() {
            match b {
                Builtin::Popcount if !wide(from) && !wide(m) => {
                    self.get_lane_reg(i.a, from, r);
                    self.w.simd(98);  // i8x16.popcnt
                    self.w.simd(125); // i16x8.extadd_pairwise_i8x16_u
                    self.w.simd(127); // i32x4.extadd_pairwise_i16x8_u
                }
                Builtin::Clz if !wide(from) && !wide(m) => {
                    let va = self.s_v128[0];
                    let vr = self.s_v128[1];
                    self.get_lane_reg(i.a, from, r);
                    self.w.set(va);
                    self.w.v128c([0; 16]);
                    self.w.set(vr);
                    for lane in 0..4u8 {
                        self.w.get(vr);
                        self.w.get(va);
                        self.w.simd_lane(27, lane);
                        self.w.op(0x67);
                        self.w.simd_lane(28, lane);
                        self.w.set(vr);
                    }
                    self.w.get(vr);
                }
                Builtin::MulHi if !wide(m) => {
                    let va = self.s_v128[0];
                    let vb = self.s_v128[1];
                    let lo = self.s_v128[2];
                    self.get_lane_reg(i.a, m, r);
                    self.w.set(va);
                    self.get_lane_reg(i.b, m, r);
                    self.w.set(vb);
                    self.w.get(va);
                    self.w.get(vb);
                    self.w.simd(if m.signed() { 220 } else { 222 }); // i64x2.extmul_low_i32x4_s/u
                    self.w.set(lo);
                    self.w.get(va);
                    self.w.get(vb);
                    self.w.simd(if m.signed() { 221 } else { 223 }); // i64x2.extmul_high_i32x4_s/u
                    self.w.set(self.s_v128[3]);
                    self.w.get(lo);
                    self.w.get(self.s_v128[3]);
                    // High 32 bits of each 64-bit product: lanes 1, 3 of lo and 1, 3 of hi.
                    self.w.shuffle([4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31]);
                }
                Builtin::As if wide(from) == wide(m) => {
                    self.get_lane_reg(i.a, from, r);
                    if !wide(m) && !m.float() {
                        self.norm_v32(m);
                    }
                }
                Builtin::Min | Builtin::Max => {
                    let is_min = b == Builtin::Min;
                    self.get_lane_reg(i.a, m, r);
                    self.get_lane_reg(i.b, m, r);
                    match m {
                        M::F32 => self.w.simd(if self.lay.relaxed {
                            if is_min { 269 } else { 270 } // f32x4.relaxed_min / relaxed_max
                        } else if is_min {
                            232
                        } else {
                            233
                        }),
                        M::F64 => self.w.simd(if self.lay.relaxed {
                            if is_min { 271 } else { 272 } // f64x2.relaxed_min / relaxed_max
                        } else if is_min {
                            244
                        } else {
                            245
                        }),
                        _ if !wide(m) => self.w.simd(match (is_min, m.signed()) {
                            (true, true) => 182,
                            (true, false) => 183,
                            (false, true) => 184,
                            (false, false) => 185,
                        }),
                        _ => {
                            // 64-bit integer min/max via compare + bitselect.
                            let va = self.s_v128[0];
                            let vb = self.s_v128[1];
                            self.w.set(vb);
                            self.w.set(va);
                            self.w.get(va);
                            self.w.get(vb);
                            self.emit_cmp64_reg(if is_min { Op::Lt } else { Op::Gt }, m, i.a, i.b, r);
                            self.w.simd(82);
                        }
                    }
                }
                Builtin::Fma => {
                    self.get_lane_reg(i.a, m, r);
                    self.get_lane_reg(i.b, m, r);
                    if self.lay.relaxed {
                        self.get_lane_reg(i.d, m, r);
                        // Relaxed-SIMD fused multiply-add: f32x4.relaxed_madd (261) / f64x2.relaxed_madd (263).
                        self.w.simd(if m == M::F64 { 263 } else { 261 });
                    } else {
                        self.w.simd(if m == M::F64 { 242 } else { 230 });
                        self.get_lane_reg(i.d, m, r);
                        self.w.simd(if m == M::F64 { 240 } else { 228 });
                    }
                }
                Builtin::Sqrt => {
                    self.get_lane_reg(i.a, m, r);
                    // f32x4.sqrt (227) / f64x2.sqrt (239).
                    self.w.simd(if m == M::F64 { 239 } else { 227 });
                }
                Builtin::Popcount | Builtin::Clz if wide(from) => {
                    let va = self.s_v128[0];
                    let vr = self.s_v128[1];
                    let op = if b == Builtin::Popcount { 0x7B } else { 0x79 };
                    if wide(m) {
                        self.get_lane_reg(i.a, from, r);
                        self.w.set(va);
                        self.w.v128c([0; 16]);
                        self.w.set(vr);
                        for lane in 0..2u8 {
                            self.w.get(vr);
                            self.w.get(va);
                            self.w.simd_lane(29, lane);
                            self.w.op(op);
                            self.w.simd_lane(30, lane);
                            self.w.set(vr);
                        }
                        self.w.get(vr);
                    } else {
                        self.w.v128c([0; 16]);
                        self.w.set(vr);
                        for half in 0..2 {
                            self.get_lane_reg(i.a, from, 2 * r + half);
                            self.w.set(va);
                            for lane in 0..2u8 {
                                self.w.get(vr);
                                self.w.get(va);
                                self.w.simd_lane(29, lane);
                                self.w.op(op);
                                self.w.op(0xA7);
                                self.w.simd_lane(28, (2 * half) as u8 + lane);
                                self.w.set(vr);
                            }
                        }
                        self.w.get(vr);
                    }
                }
                _ => return err(format!("wasm: unsupported lane_op {b:?} {from:?} -> {m:?}")),
            }
            self.w.set(dst[r]);
        }
        Ok(())
    }

    fn emit_u_mulhi64(&mut self, la: u32, lb: u32, signed: bool) {
        // Unsigned high 64 bits of la * lb via 32-bit partial products; adjust for signed if needed.
        let al = self.s_i64[0];
        let ah = self.s_i64[1];
        let bl = self.s_i64[2];
        let bh = self.s_i64[3];
        self.w.get(la); self.w.i64c(0xFFFF_FFFF); self.w.op(0x83); self.w.set(al);
        self.w.get(la); self.w.i64c(32); self.w.op(0x88); self.w.set(ah);
        self.w.get(lb); self.w.i64c(0xFFFF_FFFF); self.w.op(0x83); self.w.set(bl);
        self.w.get(lb); self.w.i64c(32); self.w.op(0x88); self.w.set(bh);
        // p0 = al*bl, p1 = ah*bl, p2 = al*bh, p3 = ah*bh
        // mid = (p0 >> 32) + (p1 & mask) + (p2 & mask)
        // hi = p3 + (p1 >> 32) + (p2 >> 32) + (mid >> 32)
        self.w.get(ah); self.w.get(bh); self.w.op(0x7E); // p3
        self.w.get(ah); self.w.get(bl); self.w.op(0x7E); self.w.i64c(32); self.w.op(0x88); self.w.op(0x7C);
        self.w.get(al); self.w.get(bh); self.w.op(0x7E); self.w.i64c(32); self.w.op(0x88); self.w.op(0x7C);
        self.w.get(al); self.w.get(bl); self.w.op(0x7E); self.w.i64c(32); self.w.op(0x88);
        self.w.get(ah); self.w.get(bl); self.w.op(0x7E); self.w.i64c(0xFFFF_FFFF); self.w.op(0x83); self.w.op(0x7C);
        self.w.get(al); self.w.get(bh); self.w.op(0x7E); self.w.i64c(0xFFFF_FFFF); self.w.op(0x83); self.w.op(0x7C);
        self.w.i64c(32); self.w.op(0x88);
        self.w.op(0x7C);
        if signed {
            // hi -= ((la >> 63) & lb) + ((lb >> 63) & la)
            self.w.get(la); self.w.i64c(63); self.w.op(0x87); self.w.get(lb); self.w.op(0x83); self.w.op(0x7D);
            self.w.get(lb); self.w.i64c(63); self.w.op(0x87); self.w.get(la); self.w.op(0x83); self.w.op(0x7D);
        }
    }

    // ---- Memory (Load, Store, Copy, Zero, Atomic) -------------------------------------------------------

    fn emit_scalar_load(&mut self, m: M) {
        match m {
            M::B => { self.w.mem(0x2D, 0, 0); self.norm_u(M::B); }
            M::I8 => self.w.mem(0x2C, 0, 0),
            M::U8 => self.w.mem(0x2D, 0, 0),
            M::I16 => self.w.mem(0x2E, 0, 0),
            M::U16 => self.w.mem(0x2F, 0, 0),
            M::I32 | M::U32 => self.w.mem(0x28, 0, 0),
            M::I64 | M::U64 | M::PTR => self.w.mem(0x29, 0, 0),
            M::F32 => self.w.mem(0x2A, 0, 0),
            M::F64 => self.w.mem(0x2B, 0, 0),
            _ => unreachable!("scalar load of {m:?}"),
        }
    }

    fn emit_scalar_store(&mut self, m: M) {
        match m {
            M::B | M::I8 | M::U8 => self.w.mem(0x3A, 0, 0),
            M::I16 | M::U16 => self.w.mem(0x3B, 0, 0),
            M::I32 | M::U32 => self.w.mem(0x36, 0, 0),
            M::I64 | M::U64 | M::PTR => self.w.mem(0x37, 0, 0),
            M::F32 => self.w.mem(0x38, 0, 0),
            M::F64 => self.w.mem(0x39, 0, 0),
            _ => unreachable!("scalar store of {m:?}"),
        }
    }

    fn emit_load(&mut self, x: V, i: &Inst) -> R<()> {
        let m = i.m;
        let dst = self.vals[x as usize].clone();
        let ai = *self.f.inst(i.a);

        // Uniform address load: once if any lane of mask runs (else 0).
        if ai.shape == Shape::Uniform {
            let t = uniform_val_type(m);
            if i.b != NONE {
                self.push_any(i.b);
                self.w.if_t(t);
                self.get_u_i32(i.a);
                self.emit_scalar_load(m);
                self.w.else_();
                match t {
                    ValType::I32 => self.w.i32c(0),
                    ValType::I64 => self.w.i64c(0),
                    ValType::F32 => self.w.f32c(0.0),
                    ValType::F64 => self.w.f64c(0.0),
                    ValType::V128 => self.w.v128c([0; 16]),
                }
                self.w.end();
            } else {
                self.get_u_i32(i.a);
                self.emit_scalar_load(m);
            }
            if i.shape == Shape::Uniform {
                self.w.set(dst[0]);
            } else {
                let tmp = match t {
                    ValType::I32 => self.s_i32[0],
                    ValType::I64 => self.s_i64[0],
                    ValType::F32 => self.s_f32[0],
                    ValType::F64 => self.s_f64[0],
                    ValType::V128 => self.s_v128[0],
                };
                self.w.set(tmp);
                let splat = match m {
                    M::F32 => 19,
                    M::F64 => 20,
                    _ if wide(m) => 18,
                    _ => 17,
                };
                for &d in &dst {
                    self.w.get(tmp);
                    self.w.simd(splat);
                    self.w.set(d);
                }
            }
            return Ok(());
        }

        // P11 fast path 1: contiguous `FrameAddr` with `stride == m.bytes()` and `m.bytes() == 4 | 8`
        // (both unmasked and masked: frame memory is always owned by all lanes, so `v128.load` + `v128.and`
        // replaces 4x scalar load + replace_lane per v128 register).
        if ai.op == O::FrameAddr && ai.b == m.bytes() && matches!(m.bytes(), 4 | 8) && m != M::B {
            for (r, &d) in dst.iter().enumerate() {
                self.w.get(P_FP);
                self.w.i32c((ai.a + 16 * r as u32) as i32);
                self.w.op(0x6A);
                self.w.simd_mem(0, 0, 0); // v128.load
                if i.b != NONE {
                    if wide(m) {
                        self.push_mask64(i.b, r);
                    } else {
                        self.w.get(self.vals[i.b as usize][r]);
                    }
                    self.w.simd(78); // v128.and
                }
                self.w.set(d);
            }
            return Ok(());
        }

        // P11 fast path 2: contiguous buffer address (`addr_step == m.bytes()`, e.g. `a[gid]`, `shared[lid]`).
        // Emits `v128.load` directly when all lanes in the v128 register are active (unconditionally when
        // unmasked, or guarded by `bits == full_bits` when masked so partial tail chunks never read OOB).
        let contig = matches!(m.bytes(), 4 | 8) && m != M::B && self.addr_step(i.a, 0) == Some(u64::from(m.bytes()));

        // General masked per-lane load (supports arbitrary addresses, partial masks, all scalar widths).
        let bits = self.s_i32[0];
        let vr = self.s_v128[0];
        if wide(m) {
            let addrs = self.vals[i.a as usize].clone();
            for r in 0..dst.len() {
                if contig && i.b == NONE {
                    self.w.get(addrs[r]);
                    self.w.simd_lane(29, 0);
                    self.w.op(0xA7);
                    self.w.simd_mem(0, 0, 0); // v128.load
                    self.w.set(dst[r]);
                    continue;
                }
                if i.b != NONE {
                    self.push_mask64(i.b, r);
                    self.w.simd(196);
                } else {
                    self.w.i32c(0x3);
                }
                self.w.set(bits);
                if contig {
                    self.w.get(bits);
                    self.w.i32c(0x3);
                    self.w.op(0x46); // i32.eq
                    self.w.if_t(ValType::V128);
                    self.w.get(addrs[r]);
                    self.w.simd_lane(29, 0);
                    self.w.op(0xA7);
                    self.w.simd_mem(0, 0, 0); // v128.load
                    self.w.else_();
                }
                self.w.v128c([0; 16]);
                self.w.set(vr);
                for lane in 0..2u8 {
                    self.w.get(bits);
                    self.w.i32c(1 << lane);
                    self.w.op(0x71);
                    self.w.if_();
                    self.w.get(vr);
                    self.w.get(addrs[r]);
                    self.w.simd_lane(29, lane);
                    self.w.op(0xA7);
                    self.emit_scalar_load(m);
                    self.w.simd_lane(if m == M::F64 { 34 } else { 30 }, lane);
                    self.w.set(vr);
                    self.w.end();
                }
                self.w.get(vr);
                if contig {
                    self.w.end();
                }
                self.w.set(dst[r]);
            }
        } else {
            let addrs = self.vals[i.a as usize].clone();
            for r in 0..dst.len() {
                if contig && i.b == NONE {
                    self.w.get(addrs[2 * r]);
                    self.w.simd_lane(29, 0);
                    self.w.op(0xA7);
                    self.w.simd_mem(0, 0, 0); // v128.load
                    self.w.set(dst[r]);
                    continue;
                }
                if i.b != NONE {
                    self.w.get(self.vals[i.b as usize][r]);
                    self.w.simd(164);
                } else {
                    self.w.i32c(0xF);
                }
                self.w.set(bits);
                if contig {
                    self.w.get(bits);
                    self.w.i32c(0xF);
                    self.w.op(0x46); // i32.eq
                    self.w.if_t(ValType::V128);
                    self.w.get(addrs[2 * r]);
                    self.w.simd_lane(29, 0);
                    self.w.op(0xA7);
                    self.w.simd_mem(0, 0, 0); // v128.load
                    self.w.else_();
                }
                self.w.v128c([0; 16]);
                self.w.set(vr);
                for lane in 0..4u8 {
                    self.w.get(bits);
                    self.w.i32c(1 << lane);
                    self.w.op(0x71);
                    self.w.if_();
                    self.w.get(vr);
                    self.w.get(addrs[2 * r + (lane as usize / 2)]);
                    self.w.simd_lane(29, lane & 1);
                    self.w.op(0xA7);
                    self.emit_scalar_load(m);
                    self.w.simd_lane(if m == M::F32 { 32 } else { 28 }, lane);
                    self.w.set(vr);
                    self.w.end();
                }
                self.w.get(vr);
                if contig {
                    self.w.end();
                }
                self.w.set(dst[r]);
            }
        }
        Ok(())
    }

    /// Constant byte stride between consecutive SIMD lanes of address `x`, if provably linear (`addr[j] = addr[0] + j * step`).
    fn addr_step(&self, x: V, depth: u32) -> Option<u64> {
        if depth > 12 {
            return None;
        }
        let i = self.f.inst(x);
        if i.shape == Shape::Uniform {
            return Some(0);
        }
        match i.op {
            O::FrameAddr => Some(u64::from(i.b)),
            O::Gid | O::Lid => {
                let d = self.f.inst(i.a);
                (d.op == O::Const && d.a == 0 && d.b == 0).then_some(1)
            }
            O::Lane => Some(1),
            O::Cast => {
                let from = M(i.b);
                let int = |m: M| !m.float() && m != M::B && !m.is_agg();
                if int(from) && int(i.m) && !from.signed() && i.m.bytes() >= from.bytes() {
                    self.addr_step(i.a, depth + 1)
                } else {
                    None
                }
            }
            O::Bin => {
                let op = Op::of(u32::from(i.sub));
                let ia = self.f.inst(i.a);
                let ib = self.f.inst(i.b);
                match op {
                    Op::Add if ia.shape == Shape::Uniform => self.addr_step(i.b, depth + 1),
                    Op::Add | Op::Sub if ib.shape == Shape::Uniform => self.addr_step(i.a, depth + 1),
                    Op::Mul | Op::Shl if ib.op == O::Const && ib.shape == Shape::Uniform => {
                        let c = u64::from(ib.a) | (u64::from(ib.b) << 32);
                        let s = self.addr_step(i.a, depth + 1)?;
                        if op == Op::Mul { s.checked_mul(c) } else if c < 32 { s.checked_shl(c as u32) } else { None }
                    }
                    Op::Mul if ia.op == O::Const && ia.shape == Shape::Uniform => {
                        let c = u64::from(ia.a) | (u64::from(ia.b) << 32);
                        self.addr_step(i.b, depth + 1)?.checked_mul(c)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn emit_store(&mut self, i: &Inst) -> R<()> {
        let m = i.m;
        let ai = *self.f.inst(i.a);
        let vi = *self.f.inst(i.b);

        // Uniform address store.
        if ai.shape == Shape::Uniform {
            if vi.shape == Shape::Uniform {
                if i.c != NONE {
                    self.push_any(i.c);
                    self.w.if_();
                }
                self.get_u_i32(i.a);
                self.w.get(self.vals[i.b as usize][0]);
                self.emit_scalar_store(m);
                if i.c != NONE {
                    self.w.end();
                }
            } else {
                // Lanes value stored to one address: last active lane wins (C lane-order race semantics).
                let bits = self.s_i32[0];
                let lane = self.s_i32[1];
                if i.c != NONE {
                    self.push_bits(i.c);
                } else {
                    self.w.i32c(if self.lay.w == 32 { -1 } else { (1 << self.lay.w) - 1 });
                }
                self.w.tee(bits);
                self.w.if_();
                // last = 31 - clz(bits)
                self.w.i32c(31);
                self.w.get(bits);
                self.w.op(0x67);
                self.w.op(0x6B);
                self.w.set(lane);
                let src = self.vals[i.b as usize].clone();
                for (r, &reg) in src.iter().enumerate() {
                    self.w.i32c((self.lay.xchg_base + 16 * r as u32) as i32);
                    self.w.get(reg);
                    self.w.simd_mem(11, 4, 0);
                }
                self.get_u_i32(i.a);
                let step = if wide(m) { 8 } else { 4 };
                self.w.i32c(self.lay.xchg_base as i32);
                self.w.get(lane);
                self.w.i32c(step);
                self.w.op(0x6C);
                self.w.op(0x6A);
                match m {
                    M::F32 => self.w.mem(0x2A, 2, 0),
                    M::F64 => self.w.mem(0x2B, 3, 0),
                    _ if wide(m) => self.w.mem(0x29, 3, 0),
                    _ => self.w.mem(0x28, 2, 0),
                }
                self.emit_scalar_store(m);
                self.w.end();
            }
            return Ok(());
        }

        // P11 fast path 1: contiguous `FrameAddr` with `stride == m.bytes()` and `m.bytes() == 4 | 8`
        // (both unmasked `v128.store` and masked `v128.load` + `v128.bitselect` + `v128.store`).
        if ai.op == O::FrameAddr && ai.b == m.bytes() && matches!(m.bytes(), 4 | 8) && m != M::B {
            let n = lane_regs(m, self.lay.p);
            for r in 0..n {
                let addr_tmp = self.s_i32[0];
                self.w.get(P_FP);
                self.w.i32c((ai.a + 16 * r as u32) as i32);
                self.w.op(0x6A);
                if i.c == NONE {
                    self.get_lane_reg(i.b, m, r);
                    self.w.simd_mem(11, 0, 0); // v128.store
                } else {
                    self.w.tee(addr_tmp);
                    self.get_lane_reg(i.b, m, r);
                    self.w.get(addr_tmp);
                    self.w.simd_mem(0, 0, 0); // old v128.load
                    if wide(m) {
                        self.push_mask64(i.c, r);
                    } else {
                        self.w.get(self.vals[i.c as usize][r]);
                    }
                    self.w.simd(82); // v128.bitselect(new, old, mask)
                    self.w.simd_mem(11, 0, 0); // v128.store
                }
            }
            return Ok(());
        }

        // P11 fast path 2: contiguous buffer store (`addr_step == m.bytes()`):
        // emits `v128.store` when all lanes in the v128 register are active (guarding masked tails).
        let contig = matches!(m.bytes(), 4 | 8) && m != M::B && self.addr_step(i.a, 0) == Some(u64::from(m.bytes()));

        // General masked per-lane store in lane order.
        let bits = self.s_i32[0];
        let addrs = self.vals[i.a as usize].clone();
        if wide(m) {
            for r in 0..addrs.len() {
                if contig && i.c == NONE {
                    self.w.get(addrs[r]);
                    self.w.simd_lane(29, 0);
                    self.w.op(0xA7);
                    self.get_lane_reg(i.b, m, r);
                    self.w.simd_mem(11, 0, 0); // v128.store
                    continue;
                }
                if i.c != NONE {
                    self.push_mask64(i.c, r);
                    self.w.simd(196);
                } else {
                    self.w.i32c(0x3);
                }
                self.w.set(bits);
                if contig {
                    self.w.get(bits);
                    self.w.i32c(0x3);
                    self.w.op(0x46); // i32.eq
                    self.w.if_();
                    self.w.get(addrs[r]);
                    self.w.simd_lane(29, 0);
                    self.w.op(0xA7);
                    self.get_lane_reg(i.b, m, r);
                    self.w.simd_mem(11, 0, 0); // v128.store
                    self.w.else_();
                }
                for lane in 0..2u8 {
                    self.w.get(bits);
                    self.w.i32c(1 << lane);
                    self.w.op(0x71);
                    self.w.if_();
                    self.w.get(addrs[r]);
                    self.w.simd_lane(29, lane);
                    self.w.op(0xA7);
                    if vi.shape == Shape::Uniform {
                        self.w.get(self.vals[i.b as usize][0]);
                    } else {
                        self.w.get(self.vals[i.b as usize][r]);
                        self.w.simd_lane(if m == M::F64 { 33 } else { 29 }, lane);
                    }
                    self.emit_scalar_store(m);
                    self.w.end();
                }
                if contig {
                    self.w.end();
                }
            }
        } else {
            let p = self.lay.p as usize;
            for r in 0..p {
                if contig && i.c == NONE {
                    self.w.get(addrs[2 * r]);
                    self.w.simd_lane(29, 0);
                    self.w.op(0xA7);
                    self.get_lane_reg(i.b, m, r);
                    self.w.simd_mem(11, 0, 0); // v128.store
                    continue;
                }
                if i.c != NONE {
                    self.w.get(self.vals[i.c as usize][r]);
                    self.w.simd(164);
                } else {
                    self.w.i32c(0xF);
                }
                self.w.set(bits);
                if contig {
                    self.w.get(bits);
                    self.w.i32c(0xF);
                    self.w.op(0x46); // i32.eq
                    self.w.if_();
                    self.w.get(addrs[2 * r]);
                    self.w.simd_lane(29, 0);
                    self.w.op(0xA7);
                    self.get_lane_reg(i.b, m, r);
                    self.w.simd_mem(11, 0, 0); // v128.store
                    self.w.else_();
                }
                for lane in 0..4u8 {
                    self.w.get(bits);
                    self.w.i32c(1 << lane);
                    self.w.op(0x71);
                    self.w.if_();
                    self.w.get(addrs[2 * r + (lane as usize / 2)]);
                    self.w.simd_lane(29, lane & 1);
                    self.w.op(0xA7);
                    if vi.shape == Shape::Uniform {
                        self.w.get(self.vals[i.b as usize][0]);
                    } else {
                        self.w.get(self.vals[i.b as usize][r]);
                        self.w.simd_lane(if m == M::F32 { 31 } else { 27 }, lane);
                    }
                    self.emit_scalar_store(m);
                    self.w.end();
                }
                if contig {
                    self.w.end();
                }
            }
        }
        Ok(())
    }

    fn emit_copy_zero(&mut self, i: &Inst) -> R<()> {
        let copy = i.op == O::Copy;
        let bytes = i.m.0 as i32;
        let mask = if copy { i.c } else { i.b };
        let ai = *self.f.inst(i.a);
        if ai.shape == Shape::Uniform {
            if mask != NONE {
                self.push_any(mask);
                self.w.if_();
            }
            self.get_u_i32(i.a);
            if copy {
                if self.f.inst(i.b).shape == Shape::Uniform {
                    self.get_u_i32(i.b);
                } else {
                    // First active lane's source address.
                    let lane = self.s_i32[0];
                    if mask != NONE {
                        self.push_bits(mask);
                        self.w.op(0x68);
                    } else {
                        self.w.i32c(0);
                    }
                    self.w.set(lane);
                    let src = self.vals[i.b as usize].clone();
                    for (r, &reg) in src.iter().enumerate() {
                        self.w.i32c((self.lay.xchg_base + 16 * r as u32) as i32);
                        self.w.get(reg);
                        self.w.simd_mem(11, 4, 0);
                    }
                    self.w.i32c(self.lay.xchg_base as i32);
                    self.w.get(lane);
                    self.w.i32c(8);
                    self.w.op(0x6C);
                    self.w.op(0x6A);
                    self.w.mem(0x28, 2, 0);
                }
                self.w.i32c(bytes);
                self.w.memory_copy();
            } else {
                self.w.i32c(0);
                self.w.i32c(bytes);
                self.w.memory_fill();
            }
            if mask != NONE {
                self.w.end();
            }
            return Ok(());
        }
        // Per-lane copy / zero in lane order.
        let bits = self.s_i32[0];
        let to_addrs = self.vals[i.a as usize].clone();
        for r in 0..to_addrs.len() {
            if mask != NONE {
                self.push_mask64(mask, r);
                self.w.simd(196);
            } else {
                self.w.i32c(0x3);
            }
            self.w.set(bits);
            for lane in 0..2u8 {
                self.w.get(bits);
                self.w.i32c(1 << lane);
                self.w.op(0x71);
                self.w.if_();
                self.w.get(to_addrs[r]);
                self.w.simd_lane(29, lane);
                self.w.op(0xA7);
                if copy {
                    if self.f.inst(i.b).shape == Shape::Uniform {
                        self.get_u_i32(i.b);
                    } else {
                        self.w.get(self.vals[i.b as usize][r]);
                        self.w.simd_lane(29, lane);
                        self.w.op(0xA7);
                    }
                    self.w.i32c(bytes);
                    self.w.memory_copy();
                } else {
                    self.w.i32c(0);
                    self.w.i32c(bytes);
                    self.w.memory_fill();
                }
                self.w.end();
            }
        }
        Ok(())
    }

    fn emit_atomic(&mut self, x: V, i: &Inst) -> R<()> {
        // Single-threaded WASM linear memory: load-modify-store in lane order.
        let b = Builtin::of(u32::from(i.sub));
        let m = if i.m == M::VOID { M::U32 } else { i.m };
        let is64 = wide(m);
        let dst = self.vals[x as usize].clone();
        let mask = i.d;

        let emit_rmw = |cg: &mut Self, addr_l: u32, val_l: Option<u32>, cmp_l: Option<u32>, old_l: u32| -> R<()> {
            if b == Builtin::AtomicStore {
                cg.w.get(addr_l);
                cg.w.get(val_l.unwrap());
                cg.w.mem(if is64 { 0x37 } else { 0x36 }, 0, 0);
                return Ok(());
            }
            cg.w.get(addr_l);
            cg.w.mem(if is64 { 0x29 } else { 0x28 }, 0, 0);
            cg.w.set(old_l);
            if b == Builtin::AtomicLoad {
                return Ok(());
            }
            if b == Builtin::AtomicCmpxchg {
                cg.w.get(old_l);
                cg.w.get(val_l.unwrap());
                cg.w.op(if is64 { 0x51 } else { 0x46 });
                cg.w.if_();
                cg.w.get(addr_l);
                cg.w.get(cmp_l.unwrap());
                cg.w.mem(if is64 { 0x37 } else { 0x36 }, 0, 0);
                cg.w.end();
                return Ok(());
            }
            cg.w.get(addr_l);
            match b {
                Builtin::AtomicXchg => cg.w.get(val_l.unwrap()),
                Builtin::AtomicAdd | Builtin::LocalAtomicAdd => { cg.w.get(old_l); cg.w.get(val_l.unwrap()); cg.w.op(if is64 { 0x7C } else { 0x6A }); }
                Builtin::AtomicSub | Builtin::LocalAtomicSub => { cg.w.get(old_l); cg.w.get(val_l.unwrap()); cg.w.op(if is64 { 0x7D } else { 0x6B }); }
                Builtin::AtomicAnd => { cg.w.get(old_l); cg.w.get(val_l.unwrap()); cg.w.op(if is64 { 0x83 } else { 0x71 }); }
                Builtin::AtomicOr => { cg.w.get(old_l); cg.w.get(val_l.unwrap()); cg.w.op(if is64 { 0x84 } else { 0x72 }); }
                Builtin::AtomicXor => { cg.w.get(old_l); cg.w.get(val_l.unwrap()); cg.w.op(if is64 { 0x85 } else { 0x73 }); }
                Builtin::AtomicInc | Builtin::LocalAtomicInc => {
                    cg.w.get(old_l);
                    if is64 { cg.w.i64c(1); cg.w.op(0x7C); } else { cg.w.i32c(1); cg.w.op(0x6A); }
                }
                Builtin::AtomicDec | Builtin::LocalAtomicDec => {
                    cg.w.get(old_l);
                    if is64 { cg.w.i64c(1); cg.w.op(0x7D); } else { cg.w.i32c(1); cg.w.op(0x6B); }
                }
                Builtin::AtomicMin | Builtin::AtomicMax => {
                    let vl = val_l.unwrap();
                    cg.w.get(old_l);
                    cg.w.get(vl);
                    cg.w.get(old_l);
                    cg.w.get(vl);
                    cg.emit_scalar_bin(if b == Builtin::AtomicMin { Op::Lt } else { Op::Gt }, m)?;
                    cg.w.op(0x1B);
                }
                _ => return err(format!("wasm: unsupported atomic {b:?}")),
            }
            cg.w.mem(if is64 { 0x37 } else { 0x36 }, 0, 0);
            Ok(())
        };

        if i.shape == Shape::Uniform || (i.shape == Shape::None && self.f.inst(i.a).shape == Shape::Uniform && (i.b == NONE || self.f.inst(i.b).shape == Shape::Uniform)) {
            let addr_l = self.s_i32[0];
            let old_l = if is64 { self.s_i64[0] } else { self.s_i32[1] };
            if is64 { self.w.i64c(0); } else { self.w.i32c(0); }
            self.w.set(old_l);
            if mask != NONE {
                self.push_any(mask);
                self.w.if_();
            }
            self.get_u_i32(i.a);
            self.w.set(addr_l);
            let vl = (i.b != NONE).then(|| self.vals[i.b as usize][0]);
            let cl = (i.c != NONE).then(|| self.vals[i.c as usize][0]);
            emit_rmw(self, addr_l, vl, cl, old_l)?;
            if mask != NONE {
                self.w.end();
            }
            if !dst.is_empty() {
                self.w.get(old_l);
                self.w.set(dst[0]);
            }
            return Ok(());
        }

        // Per-lane atomic in lane order.
        let bits = self.s_i32[3];
        let addr_l = self.s_i32[0];
        let old_l = if is64 { self.s_i64[0] } else { self.s_i32[1] };
        let val_l = if is64 { self.s_i64[1] } else { self.s_i32[2] };
        let cmp_l = if is64 { self.s_i64[2] } else { self.s_i32[0] }; // only used when cmpxchg; allocate dedicated if needed
        let cmp_l = if b == Builtin::AtomicCmpxchg { self.w.local(if is64 { ValType::I64 } else { ValType::I32 }) } else { cmp_l };
        let vr = self.s_v128[0];

        let n_regs = lane_regs(m, self.lay.p);
        let lanes_per = if is64 { 2u8 } else { 4u8 };
        for r in 0..n_regs {
            if mask != NONE {
                if is64 {
                    self.push_mask64(mask, r);
                    self.w.simd(196);
                } else {
                    self.w.get(self.vals[mask as usize][r]);
                    self.w.simd(164);
                }
            } else {
                self.w.i32c((1 << lanes_per) - 1);
            }
            self.w.set(bits);
            self.w.v128c([0; 16]);
            self.w.set(vr);
            for lane in 0..lanes_per {
                self.w.get(bits);
                self.w.i32c(1 << lane);
                self.w.op(0x71);
                self.w.if_();
                if self.f.inst(i.a).shape == Shape::Uniform {
                    self.get_u_i32(i.a);
                } else {
                    let ar = if is64 { r } else { 2 * r + (lane as usize / 2) };
                    let al = if is64 { lane } else { lane & 1 };
                    self.w.get(self.vals[i.a as usize][ar]);
                    self.w.simd_lane(29, al);
                    self.w.op(0xA7);
                }
                self.w.set(addr_l);
                let vl = if i.b != NONE {
                    if self.f.inst(i.b).shape == Shape::Uniform {
                        self.w.get(self.vals[i.b as usize][0]);
                    } else {
                        self.w.get(self.vals[i.b as usize][r]);
                        self.w.simd_lane(if is64 { 29 } else { 27 }, lane);
                    }
                    self.w.set(val_l);
                    Some(val_l)
                } else {
                    None
                };
                let cl = if i.c != NONE {
                    if self.f.inst(i.c).shape == Shape::Uniform {
                        self.w.get(self.vals[i.c as usize][0]);
                    } else {
                        self.w.get(self.vals[i.c as usize][r]);
                        self.w.simd_lane(if is64 { 29 } else { 27 }, lane);
                    }
                    self.w.set(cmp_l);
                    Some(cmp_l)
                } else {
                    None
                };
                emit_rmw(self, addr_l, vl, cl, old_l)?;
                if !dst.is_empty() {
                    self.w.get(vr);
                    self.w.get(old_l);
                    self.w.simd_lane(if is64 { 30 } else { 28 }, lane);
                    self.w.set(vr);
                }
                self.w.end();
            }
            if !dst.is_empty() {
                self.w.get(vr);
                self.w.set(dst[r]);
            }
        }
        Ok(())
    }

    // ---- Cross-lane SIMD-group operations (Shuffle, Reduce) ---------------------------------------------

    fn emit_shuffle(&mut self, x: V, i: &Inst) -> R<()> {
        let b = Builtin::of(u32::from(i.sub));
        let m = i.m;
        let is64 = wide(m);
        let dst = self.vals[x as usize].clone();

        // Spill `i.a` (all `w` lanes) to `xchg_base` using `v128.store`.
        let n_regs = lane_regs(m, self.lay.p);
        for r in 0..n_regs {
            self.w.i32c((self.lay.xchg_base + 16 * r as u32) as i32);
            self.get_lane_reg(i.a, m, r);
            self.w.simd_mem(11, 4, 0);
        }

        let step = if is64 { 8 } else { 4 };
        let w_mask = (self.lay.w - 1) as i32;
        let vr = self.s_v128[0];
        let src_lane = self.s_i32[0];
        let lanes_per = if is64 { 2usize } else { 4usize };
        let bi = *self.f.inst(i.b);

        for r in 0..n_regs {
            self.w.v128c([0; 16]);
            self.w.set(vr);
            for lane in 0..lanes_per {
                let my_lane = (r * lanes_per + lane) as i32;
                // Compute source lane index for `my_lane`.
                let push_arg = |cg: &mut Self| {
                    if bi.shape == Shape::Uniform {
                        cg.get_u_i32(i.b);
                    } else {
                        let br = (r * lanes_per + lane) / 4;
                        let bl = ((r * lanes_per + lane) % 4) as u8;
                        cg.w.get(cg.vals[i.b as usize][br]);
                        cg.w.simd_lane(27, bl);
                    }
                };
                match b {
                    Builtin::SubGroupShuffle => {
                        push_arg(self);
                        self.w.i32c(w_mask);
                        self.w.op(0x71);
                    }
                    Builtin::SubGroupShuffleXor => {
                        self.w.i32c(my_lane);
                        push_arg(self);
                        self.w.op(0x73);
                        self.w.i32c(w_mask);
                        self.w.op(0x71);
                    }
                    Builtin::SubGroupShuffleUp => {
                        self.w.i32c(my_lane);
                        push_arg(self);
                        self.w.op(0x6B);
                        self.w.tee(src_lane);
                        self.w.i32c(0);
                        self.w.op(0x48); // < 0
                        self.w.if_t(ValType::I32);
                        self.w.i32c(my_lane);
                        self.w.else_();
                        self.w.get(src_lane);
                        self.w.end();
                    }
                    Builtin::SubGroupShuffleDown => {
                        self.w.i32c(my_lane);
                        push_arg(self);
                        self.w.op(0x6A);
                        self.w.tee(src_lane);
                        self.w.i32c(self.lay.w as i32);
                        self.w.op(0x4F); // >= w
                        self.w.if_t(ValType::I32);
                        self.w.i32c(my_lane);
                        self.w.else_();
                        self.w.get(src_lane);
                        self.w.end();
                    }
                    _ => return err(format!("wasm: unsupported shuffle {b:?}")),
                }
                self.w.set(src_lane);

                self.w.get(vr);
                self.w.i32c(self.lay.xchg_base as i32);
                self.w.get(src_lane);
                self.w.i32c(step);
                self.w.op(0x6C);
                self.w.op(0x6A);
                match m {
                    M::F32 => { self.w.mem(0x2A, 2, 0); self.w.simd_lane(32, lane as u8); }
                    M::F64 => { self.w.mem(0x2B, 3, 0); self.w.simd_lane(34, lane as u8); }
                    _ if is64 => { self.w.mem(0x29, 3, 0); self.w.simd_lane(30, lane as u8); }
                    _ => { self.w.mem(0x28, 2, 0); self.w.simd_lane(28, lane as u8); }
                }
                self.w.set(vr);
            }
            self.w.get(vr);
            self.w.set(dst[r]);
        }
        Ok(())
    }

    fn emit_reduce(&mut self, x: V, i: &Inst) -> R<()> {
        let b = Builtin::of(u32::from(i.sub));
        let m = i.m;
        let is64 = wide(m);
        let dst = self.vals[x as usize][0];
        let mask = i.b;

        let acc = match m {
            M::F32 => self.s_f32[0],
            M::F64 => self.s_f64[0],
            _ if is64 => self.s_i64[0],
            _ => self.s_i32[0],
        };
        let cur = match m {
            M::F32 => self.s_f32[1],
            M::F64 => self.s_f64[1],
            _ if is64 => self.s_i64[1],
            _ => self.s_i32[1],
        };
        let first_flag = self.s_i32[2];
        let bits = self.s_i32[3];

        // Initialize acc = 0, first_flag = 1.
        match m {
            M::F32 => self.w.f32c(0.0),
            M::F64 => self.w.f64c(0.0),
            _ if is64 => self.w.i64c(0),
            _ => self.w.i32c(0),
        }
        self.w.set(acc);
        self.w.i32c(1);
        self.w.set(first_flag);

        let n_regs = lane_regs(m, self.lay.p);
        let lanes_per = if is64 { 2u8 } else { 4u8 };
        for r in 0..n_regs {
            if mask != NONE {
                if is64 {
                    self.push_mask64(mask, r);
                    self.w.simd(196);
                } else {
                    self.w.get(self.vals[mask as usize][r]);
                    self.w.simd(164);
                }
            } else {
                self.w.i32c((1 << lanes_per) - 1);
            }
            self.w.set(bits);
            for lane in 0..lanes_per {
                self.w.get(bits);
                self.w.i32c(1 << lane);
                self.w.op(0x71);
                self.w.if_();
                self.get_lane_reg(i.a, m, r);
                self.w.simd_lane(
                    match m {
                        M::F32 => 31,
                        M::F64 => 33,
                        _ if is64 => 29,
                        _ => 27,
                    },
                    lane,
                );
                self.w.set(cur);
                self.w.get(first_flag);
                self.w.if_();
                self.w.get(cur);
                self.w.set(acc);
                self.w.i32c(0);
                self.w.set(first_flag);
                self.w.else_();
                match b {
                    Builtin::SubGroupReduceAdd => {
                        self.w.get(acc);
                        self.w.get(cur);
                        self.emit_scalar_bin(Op::Add, m)?;
                        self.norm_u(m);
                    }
                    Builtin::SubGroupReduceMin | Builtin::SubGroupReduceMax => {
                        let is_min = b == Builtin::SubGroupReduceMin;
                        match m {
                            M::F32 => { self.w.get(acc); self.w.get(cur); self.w.op(if is_min { 0x96 } else { 0x97 }); }
                            M::F64 => { self.w.get(acc); self.w.get(cur); self.w.op(if is_min { 0xA4 } else { 0xA5 }); }
                            _ => {
                                self.w.get(acc);
                                self.w.get(cur);
                                self.w.get(acc);
                                self.w.get(cur);
                                self.emit_scalar_bin(if is_min { Op::Lt } else { Op::Gt }, m)?;
                                self.w.op(0x1B);
                            }
                        }
                    }
                    _ => return err(format!("wasm: unsupported reduce {b:?}")),
                }
                self.w.set(acc);
                self.w.end();
                self.w.end();
            }
        }
        self.w.get(acc);
        self.w.set(dst);
        Ok(())
    }

    // ---- Calls ------------------------------------------------------------------------------------------

    fn emit_call(&mut self, x: V, i: &Inst) -> R<()> {
        let callee_ssa = i.a as usize;
        let callee = &self.ssa.funcs[callee_ssa];
        let args: Vec<V> = self.f.extra[i.b as usize..][..i.c as usize].to_vec();
        let advance = self.f.extra[(i.b + i.c) as usize];

        // Context params 0..11: argv, gx, gy, gz, bx, by, bz, nx, ny, nz, lid0.
        for idx in 0..11 {
            self.w.get(idx);
        }
        // fp + advance * SG
        self.w.get(P_FP);
        self.w.i32c((advance * SG) as i32);
        self.w.op(0x6A);
        // tg
        self.w.get(P_TG);
        // Call mask `i.d` (`p` v128s).
        for r in 0..self.lay.p as usize {
            self.w.get(self.vals[i.d as usize][r]);
        }
        // Call arguments.
        for (&a, &(am, ashape)) in args.iter().zip(&callee.args) {
            self.push_as(a, am, ashape)?;
        }
        let fn_idx = (self.callee_idx)(callee_ssa);
        self.w.call(fn_idx);

        // Pop multi-value return in reverse order.
        for &d in self.vals[x as usize].clone().iter().rev() {
            self.w.set(d);
        }

        // Propagate callee failure immediately without overwriting `fail_addr`.
        self.w.i32c(self.lay.fail_addr as i32);
        self.w.mem(0x28, 2, 0);
        self.w.if_();
        self.emit_ret_default();
        self.w.end();
        Ok(())
    }
}
