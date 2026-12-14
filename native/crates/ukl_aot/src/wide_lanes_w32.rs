//! `wide_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<16>) -> [u64; 32] {
	let x = words16(a);
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = x[j] as u64 | (x[j + 32] as u64) << 32; j += 1; }
	_o
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	let mut _o = [0u32; 64];
	let mut j = 0usize;
	while j < 32 { _o[j] = a[j] as u32; _o[j + 32] = (a[j] >> 32) as u32; j += 1; }
	regs16(_o)
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<8>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
unsafe fn at(b: u64, i: R<8>, s: u64) -> [u64; 32] {
	let i = words8(i);
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = b.wrapping_add((i[j] as u64).wrapping_mul(s)); j += 1; }
	_o
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned(); j += 1; }
	r64(_o)
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<16>) {
	let a = l64(v);
	for j in 0..32 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<16> {
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = b.wrapping_add((j as u64).wrapping_mul(s)); j += 1; }
	r64(_o)
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
unsafe fn cpy(t: [u64; 32], f: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
unsafe fn zro(t: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
unsafe fn cpyb(t: u64, f: u64, k: &R<8>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 32 * n);
	} else {
		let mut b = bits(k);
		while b != 0 {
			let j = b.trailing_zeros() as usize;
			core::ptr::copy((f as usize).wrapping_add(j.wrapping_mul(n)) as *const u8, (t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, n);
			b &= b - 1;
		}
	}
}
/// Lanes' places a block (`cpyb`) zeroed.
#[inline(always)]
unsafe fn zrob(t: u64, k: &R<8>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 32 * n);
	} else {
		let mut b = bits(k);
		while b != 0 {
			let j = b.trailing_zeros() as usize;
			core::ptr::write_bytes((t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, 0, n);
			b &= b - 1;
		}
	}
}
/// A thread's frames for a kernel's entry, at least `need` bytes: one buffer for every kernel (an entry runs no other).
#[inline(never)]
unsafe fn scratch(need: usize) -> *mut u8 {
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	})
}

/// Woven places (`weave`): lane `j`'s `n` bytes word by word, its word at byte `c` at `t + 32 c + 4 j`, from
/// `f`'s: each word's lanes a run, the lanes of `k` its, the others' as they were.
unsafe fn cpyw(t: u64, f: u64, k: &R<8>, n: usize) {
	for c in (0..n).step_by(4) {
		let (s, d) = ((f as usize + 32 * c) as *const u32, (t as usize + 32 * c) as *mut u32);
		let a: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(s.add(4 * r)); r += 1; } R(_o) };
		let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(d.add(4 * r)); r += 1; } R(_o) };
		let v: R<8> = bsl_r(*k, a, o);
		for r in 0..8 {
			vst1q_u32(d.add(4 * r), v.0[r]);
		}
	}
}
/// Woven places zeroed (`cpyw`).
unsafe fn zrow(t: u64, k: &R<8>, n: usize) {
	for c in (0..n).step_by(4) {
		let d = (t as usize + 32 * c) as *mut u32;
		let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(d.add(4 * r)); r += 1; } R(_o) };
		let v: R<8> = bsl_r(*k, R([vdupq_n_u32(0); 8]), o);
		for r in 0..8 {
			vst1q_u32(d.add(4 * r), v.0[r]);
		}
	}
}
/// Woven places at each lane's own address (`cpyw`).
#[inline(always)]
unsafe fn cpywg(t: [u64; 32], f: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::copy((f[j] as usize + 32 * c) as *const u8, (t[j] as usize + 32 * c) as *mut u8, 4);
			}
		}
	}
}
#[inline(always)]
unsafe fn zrowg(t: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::write_bytes((t[j] as usize + 32 * c) as *mut u8, 0, 4);
			}
		}
	}
}
/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's, a pointer)`, each
/// lane's at its place and the lane times its bytes, else once, in the first lane's. A pointer is the host's `usize`
/// widened to the device's 8 bytes (wasm32's 4-byte pointers; elsewhere the same 8 bytes).
#[inline(never)]
unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool, bool)]) {
	for &(j, off, n, each, ptr) in at {
		let a = argv.wrapping_add(j).read_unaligned();
		let wide = if ptr { (a as *const usize).read_unaligned() as u64 } else { 0 };
		let s = if ptr { &wide as *const u64 as *const u8 } else { a };
		if each {
			for lane in 0..32 {
				core::ptr::copy(s, fp.add(off + lane * n), n);
			}
		} else {
			core::ptr::copy(s, fp.add(off), n);
		}
	}
}
/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
pub(super) struct Cx<'a> {
	pub(super) l: &'a Launch,
	pub(super) lid0: u32,
	pub(super) fp: *mut u8,
	pub(super) tg: *mut u8,
	pub(super) argv: *const *const u8,
}

/// `wide_lanes`'s chunk of some lanes.
unsafe fn b0_wide_lanes_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<8>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v39: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v83: u32;
	let mut v88: u32;
	let mut v100: R<16>;
	let mut v101: R<16>;
	let mut v103: R<16>;
	let mut v105: R<16>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v110: u32;
	let mut v114: R<16>;
	let mut v117: u32;
	let mut v121: R<16>;
	let mut v124: u32;
	let mut v128: R<16>;
	let mut v129: R<16>;
	let mut v132: u32;
	let mut v136: R<16>;
	let mut v139: u32;
	let mut v143: R<16>;
	let mut v144: R<16>;
	let mut v149: u32;
	let mut v153: R<16>;
	let mut v154: R<16>;
	let mut v158: u32;
	let mut v162: R<16>;
	let mut v165: u32;
	let mut v169: R<16>;
	let mut v172: u32;
	let mut v176: R<16>;
	let mut v180: u32;
	let mut v184: R<16>;
	let mut v187: u32;
	let mut v191: R<16>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: bool;
	let mut v199: R<16>;
	let mut v202: R<16>;
	let mut v205: u32;
	let mut v209: R<16>;
	let mut v211: R<16>;
	let mut v215: R<16>;
	let mut v219: R<16>;
	let mut v223: R<16>;
	let mut v224: R<16>;
	let mut v228: R<16>;
	let mut v232: R<16>;
	let mut v238: u32;
	let mut v242: R<16>;
	let mut v243: R<16>;
	let mut v246: u32;
	let mut v250: R<16>;
	let mut v254: u32;
	let mut v258: R<16>;
	let mut v263: R<16>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<16>;
	let mut v269: R<16>;
	let mut v270: u32;
	let mut v276: u32;
	let mut v280: R<16>;
	let mut v281: R<16>;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v290: u32;
	let mut v294: R<16>;
	let mut v295: R<8>;
	let mut v299: R<16>;
	let mut v301: u32;
	let mut v305: R<16>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: bool;
	let mut v313: R<8>;
	let mut v316: R<8>;
	let mut v317: R<8>;
	let mut v319: R<16>;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: bool;
	let mut v325: R<16>;
	let mut v330: R<8>;
	let mut v331: R<8>;
	let mut v333: R<16>;
	let mut v334: R<16>;
	let mut v335: R<8>;
	let mut v336: R<8>;
	let mut v339: R<16>;
	let mut v342: R<8>;
	let mut v343: u32;
	let mut v344: R<16>;
	let mut v345: bool;
	let mut v400: R<8>;
	let mut v401: R<8>;
	let mut v402: bool;
	let mut v347: R<16>;
	let mut v407: R<16>;
	let mut v408: R<8>;
	let mut v409: bool;
	let mut v348: u32;
	let mut v354: u32;
	let mut v358: R<16>;
	let mut v359: R<16>;
	let mut v363: u32;
	let mut v367: R<16>;
	let mut v368: u64;
	let mut v369: R<16>;
	let mut v372: R<8>;
	let mut v373: R<8>;
	let mut v377: u32;
	let mut v381: R<16>;
	let mut v383: R<8>;
	let mut v384: R<8>;
	let mut v388: u32;
	let mut v392: R<16>;
	let mut v393: R<16>;
	let mut v412: u32;
	let mut v417: u32;
	let mut v418: u32;
	let mut v422: R<16>;
	let mut v423: R<8>;
	let mut v426: R<16>;
	let mut v428: u32;
	let mut v432: R<16>;
	let mut v433: R<8>;
	let mut v436: R<16>;
	let mut v441: u32;
	let mut v445: R<16>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: bool;
	let mut v469: R<8>;
	let mut v470: u32;
	let mut v471: R<16>;
	let mut v455: R<16>;
	let mut v472: bool;
	let mut v460: u32;
	let mut v461: u32;
	let mut v465: R<16>;
	let mut v466: R<8>;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v478: bool;
	let mut v492: R<16>;
	let mut v495: R<16>;
	let mut v481: R<16>;
	let mut v484: R<16>;
	let mut v496: u32;
	let mut v487: u32;
	let mut v556: u64;
	let mut v562: u64;
	let mut v560: u64;
	let mut v504: R<8>;
	let mut v505: R<16>;
	let mut v513: R<8>;
	let mut v514: R<16>;
	let mut v522: R<8>;
	let mut v523: R<16>;
	let mut v527: R<16>;
	let mut v528: u64;
	let mut v532: R<8>;
	let mut v534: R<16>;
	let mut v535: R<8>;
	let mut v536: R<16>;
	let mut v538: R<16>;
	let mut v539: R<8>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v548: R<16>;
	let mut v553: R<16>;
	'b5: {
		v17 = k;
		v18 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as u64);
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v39 = 0u64;
		v60 = (((v22 as u64)) as *const u32).read_unaligned();
		v62 = (((v22.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v23 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v95 = cge_r(v93, splat(v60 as u32));
	v96 = and_r(v17, v95);
	v97 = bic_r(v17, v96);
	v98 = any(&v97);
	if v98 {
		'b14: {
			v100 = cat_w(v93, R([vdupq_n_u32(0); 8]));
			v101 = mul64(v100, splat64(8u64 as u64));
			v103 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v93), 8);
			v105 = ld_u64((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v97, v93), 8);
			v108 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v97, v93), 4);
			v109 = and_r(v108, splat(63u32 as u32));
			v110 = 0u32.wrapping_mul(v60);
			v114 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v110 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, add64(v103, v105), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v117 = 1u32.wrapping_mul(v60);
			v121 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v117 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, sub64(v103, v105), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v117 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v124 = 2u32.wrapping_mul(v60);
			v128 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v124 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v129 = cat_w(v109, R([vdupq_n_u32(0); 8]));
			stj_u64(v97, shlv64(v103, and_r(lo::<8, 16>(v129), splat(63))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v124 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v132 = 3u32.wrapping_mul(v60);
			v136 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v132 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, shrv64(v103, and_r(lo::<8, 16>(v129), splat(63))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v132 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v139 = 4u32.wrapping_mul(v60);
			v143 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v139 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v144 = v103;
			stj_u64(v97, sarv64(v144, and_r(lo::<8, 16>(cat_w(v109, R([vdupq_n_u32(0); 8]))), splat(63))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v139 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v149 = 5u32.wrapping_mul(v60);
			v153 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v149 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v154 = shl64(v103, (13u64 as u32) % 64);
			stj_u64(v97, orr_r(v154, shr64(v105, (51u64 as u32) % 64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v149 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v158 = 6u32.wrapping_mul(v60);
			v162 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v158 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, shl64(v103, (40u64 as u32) % 64), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v158 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v165 = 7u32.wrapping_mul(v60);
			v169 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v165 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, shr64(v103, (35u64 as u32) % 64), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v165 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v172 = 8u32.wrapping_mul(v60);
			v176 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v172 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, sar64(v144, ((40i64 as i64) as u32) % 64), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v172 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v180 = 9u32.wrapping_mul(v60);
			v184 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v180 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, mul64(v103, v105), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v180 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v187 = 10u32.wrapping_mul(v60);
			v191 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v187 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v193 = ne64(v105, splat64(0u64 as u64));
			v194 = and_r(v97, v193);
			v195 = bic_r(v97, v193);
			v196 = any(&v194);
			if v196 {
				v199 = { let w0 = l64(v103); let w1 = l64(v105); let mut _o = [0u64; 32]; let mut _m = bits(&v194); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) };
				v202 = v199;
				break 'b14;
			} else {
				v202 = splat64(v39 as u64);
				break 'b14;
			}
		}
		'b19: {
			stj_u64(v97, bsl_w(v195, splat64(7u64 as u64), v202), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v187 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v205 = 11u32.wrapping_mul(v60);
			v209 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v205 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v211 = cat_w(and_r(lt64(v103, v105), splat(1)), R([vdupq_n_u32(0); 8]));
			v215 = orr_r(v211, shl64(cat_w(and_r(ge64(v105, v103), splat(1)), R([vdupq_n_u32(0); 8])), (1u64 as u32) % 64));
			v219 = orr_r(v215, shl64(cat_w(and_r(eq64(v103, v105), splat(1)), R([vdupq_n_u32(0); 8])), (2u64 as u32) % 64));
			v223 = orr_r(v219, shl64(cat_w(and_r(ne64(v103, v105), splat(1)), R([vdupq_n_u32(0); 8])), (3u64 as u32) % 64));
			v224 = v105;
			v228 = orr_r(v223, shl64(cat_w(and_r(lt64s(v144, v224), splat(1)), R([vdupq_n_u32(0); 8])), (4u64 as u32) % 64));
			v232 = orr_r(v228, shl64(cat_w(and_r(ge64s(v144, v224), splat(1)), R([vdupq_n_u32(0); 8])), (5u64 as u32) % 64));
			stj_u64(v97, orr_r(v232, shl64(cat_w(and_r(lt64(v105, v103), splat(1)), R([vdupq_n_u32(0); 8])), (6u64 as u32) % 64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v205 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v238 = 12u32.wrapping_mul(v60);
			v242 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v238 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v243 = cat_w(v108, R([vdupq_n_u32(0); 8]));
			stj_u64(v97, add64(v243, v103), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v238 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v246 = 13u32.wrapping_mul(v60);
			v250 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v246 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, sx64(v108), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v246 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v254 = 14u32.wrapping_mul(v60);
			v258 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v254 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v97, cat_w((lo::<8, 16>(shr64(v103, (3u64 as u32) % 64))), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v254 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v263 = and_r(v103, splat64(1u64 as u64));
			v265 = ne64(v263, R([vdupq_n_u32(0); 16]));
			v266 = bic_r(v97, v265);
			v267 = eor_r(v103, v105);
			v269 = bsl_w(v266, add64(v103, v243), v267);
			v270 = 15u32.wrapping_mul(v60);
			stj_u64(v97, v269, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v270 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v276 = 16u32.wrapping_mul(v60);
			v280 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v276 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v281 = { let w0 = l64(v103); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
			v283 = cat_w((lo::<8, 16>(v281)), R([vdupq_n_u32(0); 8]));
			v284 = { let w0 = l64(v105); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
			stj_u64(v97, add64(v283, shl64(cat_w((lo::<8, 16>(v284)), R([vdupq_n_u32(0); 8])), (8u64 as u32) % 64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v276 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v290 = 17u32.wrapping_mul(v60);
			v294 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v290 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v295 = { let w0 = words8(v108); let w1 = words8(splat(v60 as u32)); let mut _o = [0u32; 32]; let mut _m = bits(&v97); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs8(_o) };
			v299 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v295), 8);
			stj_u64(v97, v299, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v290 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v301 = 18u32.wrapping_mul(v60);
			v305 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v301 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v307 = eq64(v263, splat64(0u64 as u64));
			v308 = and_r(v97, v307);
			v309 = bic_r(v97, v308);
			v310 = any(&v309);
			if v310 {
				v313 = lo::<8, 16>(shr64(v103, (2u64 as u32) % 64));
				v316 = cge_r(sub_r(v313, splat(1u32 as u32)), v108);
				v317 = and_r(v309, v316);
				v319 = bsl_w(v317, splat64(((4294967295u32 as u64)) as u64), v243);
				v320 = orr_r(v308, v317);
				v321 = bic_r(v309, v320);
				v322 = any(&v321);
				if v322 {
					v330 = ne64(and_r(v103, splat64(2u64 as u64)), splat64(0u64 as u64));
					v331 = and_r(v321, v330);
					v333 = cat_w(sub_r(v108, v313), R([vdupq_n_u32(0); 8]));
					v334 = bsl_w(v331, v333, v319);
					v335 = orr_r(v320, v331);
					v336 = bic_r(v321, v335);
					v339 = bsl_w(v336, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v333), v334);
					v325 = v339;
					break 'b19;
				} else {
					v325 = v319;
					break 'b19;
				}
			} else {
				v325 = v243;
				break 'b19;
			}
		}
		stj_u64(v97, v325, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v301 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
		(v342, v343, v344) = (v97, 0u32, v103);
		'l20: loop {
			'b25: {
				v345 = any(&v342);
				if v345 {
					v400 = clt_r(splat(v343 as u32), and_r(v108, splat(7u32 as u32)));
					v401 = and_r(v342, v400);
					v402 = any(&v401);
					if v402 {
						v407 = bsl_w(v401, add64(mul64(v344, splat64(3u64 as u64)), v105), v344);
						v408 = bic_r(v401, v96);
						v409 = any(&v408);
						if v409 {
							v412 = v343.wrapping_add(1u32);
							(v342, v343, v344) = (v408, v412, v407);
							continue 'l20;
						} else {
							v347 = v407;
							break 'b25;
						}
					} else {
						v347 = v344;
						break 'b25;
					}
				} else {
					v347 = v344;
					break 'b25;
				}
			}
			'b30: {
				v348 = 19u32.wrapping_mul(v60);
				stj_u64(v97, v347, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v348 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v354 = 20u32.wrapping_mul(v60);
				v358 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v354 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v359 = add64(v103, splat64(v62 as u64));
				stj_u64(v97, add64(v359, splat64(v62.wrapping_shl(3u64 as u32) as u64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v354 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v363 = 21u32.wrapping_mul(v60);
				v367 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v363 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v368 = (4294967295u32 as u64);
				v369 = and_r(v103, splat64(v368 as u64));
				v372 = eq64(v369, and_r(v105, splat64(v368 as u64)));
				v373 = bic_r(v97, v372);
				stj_u64(v97, cat_w(bsl_r(v373, splat(2u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v363 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v377 = 22u32.wrapping_mul(v60);
				v381 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v377 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v383 = ne64(v103, R([vdupq_n_u32(0); 16]));
				v384 = bic_r(v97, v383);
				stj_u64(v97, cat_w(bsl_r(v384, splat(6u32 as u32), splat(5u32 as u32)), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v377 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v388 = 23u32.wrapping_mul(v60);
				v392 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v388 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v393 = { let w0 = l64(v103); let w1 = l64(v105); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
				stj_u64(v97, v393, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v388 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				if ((((v62 & 1u64)) != 0u64)) {
					v417 = 8u32;
					break 'b30;
				} else {
					v417 = 4u32;
					break 'b30;
				}
			}
			'b34: {
				v418 = 24u32.wrapping_mul(v60);
				v422 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v418 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v423 = mul_r(v93, splat(v417 as u32));
				v426 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v423), 1);
				stj_u64(v97, v426, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v418 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v428 = 25u32.wrapping_mul(v60);
				v432 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v428 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v433 = add_r(v93, splat(3u32 as u32));
				v436 = mul64(cat_w(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v433.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 8])), splat64(1000u64 as u64));
				stj_u64(v97, add64(v436, cat_w(and_r(v433, splat(255u32 as u32)), R([vdupq_n_u32(0); 8]))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v428 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v441 = 26u32.wrapping_mul(v60);
				v445 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v441 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v448 = eq64(and_r(v103, splat64(3u64 as u64)), splat64(0u64 as u64));
				v449 = and_r(v97, v448);
				v450 = bic_r(v97, v448);
				v451 = any(&v449);
				if v451 {
					(v469, v470, v471) = (v449, 0u32, v105);
					'l33: loop {
						v472 = any(&v469);
						if v472 {
							v476 = clt_r(splat(v470 as u32), and_r(v108, splat(15u32 as u32)));
							v477 = and_r(v469, v476);
							v478 = any(&v477);
							if v478 {
								v481 = mul64(v471, splat64(31u64 as u64));
								v484 = bsl_w(v477, add64(v481, splat64(((v470 as u64)) as u64)), v471);
								if v478 {
									v487 = v470.wrapping_add(2u32);
									(v469, v470, v471) = (v477, v487, v484);
									continue 'l33;
								} else {
									v455 = v484;
									break 'b34;
								}
							} else {
								v455 = v471;
								break 'b34;
							}
						} else {
							v455 = v471;
							break 'b34;
						}
					}
				} else {
					v455 = splat64(v39 as u64);
					break 'b34;
				}
			}
			'b41: {
				stj_u64(v97, bsl_w(v450, v103, v455), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v441 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v460 = ((((v62 & 7u64)) as u32)).wrapping_add(1u32);
				v461 = 27u32.wrapping_mul(v60);
				v465 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v461 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v466 = mul_r(v93, splat(v460 as u32));
				if ((v460 == 8u32)) {
					v492 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v466), 1);
					v495 = v492;
					break 'b41;
				} else {
					if v98 {
						if ((v460 == 4u32)) {
							v504 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v466), 1);
							v505 = cat_w(v504, R([vdupq_n_u32(0); 8]));
							v495 = v505;
							break 'b41;
						} else {
							if v98 {
								if ((v460 == 2u32)) {
									v513 = ld_u16((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v466), 1);
									v514 = cat_w(v513, R([vdupq_n_u32(0); 8]));
									v495 = v514;
									break 'b41;
								} else {
									if v98 {
										if ((v460 == 1u32)) {
											v522 = ld_u8((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v466), 1);
											v523 = cat_w(v522, R([vdupq_n_u32(0); 8]));
											v495 = v523;
											break 'b41;
										} else {
											if v98 {
												v527 = add64(splat64(v18 as u64), cat_w(v466, R([vdupq_n_u32(0); 8])));
												v528 = (v18 as u64);
												v532 = lo::<8, 16>(and_r(add64(splat64(v528 as u64), cat_w(v466, R([vdupq_n_u32(0); 8]))), splat64(7u64 as u64)));
												v534 = sub64(v527, cat_w(v532, R([vdupq_n_u32(0); 8])));
												v535 = mul_r(v532, splat(8u32 as u32));
												v536 = lda_u64(v534, v97);
												v538 = shrv64(v536, and_r(lo::<8, 16>(cat_w(v535, R([vdupq_n_u32(0); 8]))), splat(63)));
												v539 = cne_r(v535, splat(0u32 as u32));
												v544 = and_r(v539, cgt_r(add_r(v535, splat(v460.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
												v545 = and_r(v97, v544);
												v546 = bic_r(v97, v544);
												v548 = lda_u64(add64(v534, splat64(8u64 as u64)), v545);
												v553 = bsl_w(v546, v538, orr_r(v538, shlv64(v548, and_r(lo::<8, 16>(cat_w(sub_r(splat(64u32 as u32), v535), R([vdupq_n_u32(0); 8]))), splat(63)))));
												v495 = v553;
												break 'b41;
											} else {
												v495 = splat64(v39 as u64);
												break 'b41;
											}
										}
									} else {
										v495 = splat64(v39 as u64);
										break 'b41;
									}
								}
							} else {
								v495 = splat64(v39 as u64);
								break 'b41;
							}
						}
					} else {
						v495 = splat64(v39 as u64);
						break 'b41;
					}
				}
			}
			'b50: {
				v496 = 8u32.wrapping_mul(v460);
				if ((v496 >= 64u32)) {
					v556 = (!0u64);
					v562 = v556;
					break 'b50;
				} else {
					v560 = 1u64.wrapping_shl(((v496 as u64)) as u32).wrapping_sub(1u64);
					v562 = v560;
					break 'b50;
				}
			}
			stj_u64(v97, and_r(v495, splat64(v562 as u64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v461 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			return;
		}
	} else {
		return;
	}
}

/// `wide_lanes`'s chunk of every lane.
unsafe fn b0_wide_lanes_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<8>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v39: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: bool;
	let mut v83: u32;
	let mut v88: u32;
	let mut v99: R<16>;
	let mut v100: R<16>;
	let mut v102: R<16>;
	let mut v104: R<16>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: u32;
	let mut v113: R<16>;
	let mut v116: u32;
	let mut v120: R<16>;
	let mut v123: u32;
	let mut v127: R<16>;
	let mut v128: R<16>;
	let mut v131: u32;
	let mut v135: R<16>;
	let mut v138: u32;
	let mut v142: R<16>;
	let mut v143: R<16>;
	let mut v148: u32;
	let mut v152: R<16>;
	let mut v153: R<16>;
	let mut v157: u32;
	let mut v161: R<16>;
	let mut v164: u32;
	let mut v168: R<16>;
	let mut v171: u32;
	let mut v175: R<16>;
	let mut v179: u32;
	let mut v183: R<16>;
	let mut v186: u32;
	let mut v190: R<16>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v195: bool;
	let mut v198: R<16>;
	let mut v201: R<16>;
	let mut v204: u32;
	let mut v208: R<16>;
	let mut v210: R<16>;
	let mut v214: R<16>;
	let mut v218: R<16>;
	let mut v222: R<16>;
	let mut v223: R<16>;
	let mut v227: R<16>;
	let mut v231: R<16>;
	let mut v237: u32;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v245: u32;
	let mut v249: R<16>;
	let mut v253: u32;
	let mut v257: R<16>;
	let mut v262: R<16>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v266: R<16>;
	let mut v268: R<16>;
	let mut v269: u32;
	let mut v275: u32;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v282: R<16>;
	let mut v283: R<16>;
	let mut v289: u32;
	let mut v293: R<16>;
	let mut v294: R<8>;
	let mut v298: R<16>;
	let mut v300: u32;
	let mut v304: R<16>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: bool;
	let mut v312: R<8>;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v318: R<16>;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: bool;
	let mut v324: R<16>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v332: R<16>;
	let mut v333: R<16>;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v338: R<16>;
	let mut v341: R<8>;
	let mut v342: u32;
	let mut v343: R<16>;
	let mut v344: bool;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: bool;
	let mut v346: R<16>;
	let mut v406: R<16>;
	let mut v407: R<8>;
	let mut v408: bool;
	let mut v347: u32;
	let mut v353: u32;
	let mut v357: R<16>;
	let mut v358: R<16>;
	let mut v362: u32;
	let mut v366: R<16>;
	let mut v367: u64;
	let mut v368: R<16>;
	let mut v371: R<8>;
	let mut v372: R<8>;
	let mut v376: u32;
	let mut v380: R<16>;
	let mut v382: R<8>;
	let mut v383: R<8>;
	let mut v387: u32;
	let mut v391: R<16>;
	let mut v392: R<16>;
	let mut v411: u32;
	let mut v416: u32;
	let mut v417: u32;
	let mut v421: R<16>;
	let mut v422: R<8>;
	let mut v425: R<16>;
	let mut v427: u32;
	let mut v431: R<16>;
	let mut v432: R<8>;
	let mut v435: R<16>;
	let mut v440: u32;
	let mut v444: R<16>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: bool;
	let mut v468: R<8>;
	let mut v469: u32;
	let mut v470: R<16>;
	let mut v454: R<16>;
	let mut v471: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v464: R<16>;
	let mut v465: R<8>;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v477: bool;
	let mut v491: R<16>;
	let mut v494: R<16>;
	let mut v480: R<16>;
	let mut v483: R<16>;
	let mut v495: u32;
	let mut v486: u32;
	let mut v555: u64;
	let mut v561: u64;
	let mut v559: u64;
	let mut v503: R<8>;
	let mut v504: R<16>;
	let mut v512: R<8>;
	let mut v513: R<16>;
	let mut v521: R<8>;
	let mut v522: R<16>;
	let mut v526: R<16>;
	let mut v527: u64;
	let mut v531: R<8>;
	let mut v533: R<16>;
	let mut v534: R<8>;
	let mut v535: R<16>;
	let mut v537: R<16>;
	let mut v538: R<8>;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v547: R<16>;
	let mut v552: R<16>;
	'b5: {
		v17 = R([vdupq_n_u32(u32::MAX); 8]);
		v18 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as u64);
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v39 = 0u64;
		v60 = (((v22 as u64)) as *const u32).read_unaligned();
		v62 = (((v22.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v23 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v23.wrapping_add((((v24 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v23.wrapping_add((((v24.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v23.wrapping_add((((v24.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v93 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v95 = cge_r(v93, splat(v60 as u32));
	v96 = bic_r(v17, v95);
	v97 = any(&v96);
	if v97 {
		'b14: {
			v99 = cat_w(v93, R([vdupq_n_u32(0); 8]));
			v100 = mul64(v99, splat64(8u64 as u64));
			v102 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v93), 8);
			v104 = ld_u64((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v96, v93), 8);
			v107 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v96, v93), 4);
			v108 = and_r(v107, splat(63u32 as u32));
			v109 = 0u32.wrapping_mul(v60);
			v113 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v109 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, add64(v102, v104), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v109 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v116 = 1u32.wrapping_mul(v60);
			v120 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v116 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, sub64(v102, v104), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v116 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v123 = 2u32.wrapping_mul(v60);
			v127 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v123 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v128 = cat_w(v108, R([vdupq_n_u32(0); 8]));
			stj_u64(v96, shlv64(v102, and_r(lo::<8, 16>(v128), splat(63))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v123 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v131 = 3u32.wrapping_mul(v60);
			v135 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v131 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, shrv64(v102, and_r(lo::<8, 16>(v128), splat(63))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v131 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v138 = 4u32.wrapping_mul(v60);
			v142 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v138 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v143 = v102;
			stj_u64(v96, sarv64(v143, and_r(lo::<8, 16>(cat_w(v108, R([vdupq_n_u32(0); 8]))), splat(63))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v138 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v148 = 5u32.wrapping_mul(v60);
			v152 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v148 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v153 = shl64(v102, (13u64 as u32) % 64);
			stj_u64(v96, orr_r(v153, shr64(v104, (51u64 as u32) % 64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v148 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v157 = 6u32.wrapping_mul(v60);
			v161 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v157 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, shl64(v102, (40u64 as u32) % 64), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v157 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v164 = 7u32.wrapping_mul(v60);
			v168 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v164 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, shr64(v102, (35u64 as u32) % 64), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v164 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v171 = 8u32.wrapping_mul(v60);
			v175 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v171 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, sar64(v143, ((40i64 as i64) as u32) % 64), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v171 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v179 = 9u32.wrapping_mul(v60);
			v183 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v179 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, mul64(v102, v104), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v179 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v186 = 10u32.wrapping_mul(v60);
			v190 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v186 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v192 = ne64(v104, splat64(0u64 as u64));
			v193 = and_r(v96, v192);
			v194 = bic_r(v96, v192);
			v195 = any(&v193);
			if v195 {
				v198 = { let w0 = l64(v102); let w1 = l64(v104); let mut _o = [0u64; 32]; let mut _m = bits(&v193); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) };
				v201 = v198;
				break 'b14;
			} else {
				v201 = splat64(v39 as u64);
				break 'b14;
			}
		}
		'b19: {
			stj_u64(v96, bsl_w(v194, splat64(7u64 as u64), v201), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v186 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v204 = 11u32.wrapping_mul(v60);
			v208 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v204 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v210 = cat_w(and_r(lt64(v102, v104), splat(1)), R([vdupq_n_u32(0); 8]));
			v214 = orr_r(v210, shl64(cat_w(and_r(ge64(v104, v102), splat(1)), R([vdupq_n_u32(0); 8])), (1u64 as u32) % 64));
			v218 = orr_r(v214, shl64(cat_w(and_r(eq64(v102, v104), splat(1)), R([vdupq_n_u32(0); 8])), (2u64 as u32) % 64));
			v222 = orr_r(v218, shl64(cat_w(and_r(ne64(v102, v104), splat(1)), R([vdupq_n_u32(0); 8])), (3u64 as u32) % 64));
			v223 = v104;
			v227 = orr_r(v222, shl64(cat_w(and_r(lt64s(v143, v223), splat(1)), R([vdupq_n_u32(0); 8])), (4u64 as u32) % 64));
			v231 = orr_r(v227, shl64(cat_w(and_r(ge64s(v143, v223), splat(1)), R([vdupq_n_u32(0); 8])), (5u64 as u32) % 64));
			stj_u64(v96, orr_r(v231, shl64(cat_w(and_r(lt64(v104, v102), splat(1)), R([vdupq_n_u32(0); 8])), (6u64 as u32) % 64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v204 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v237 = 12u32.wrapping_mul(v60);
			v241 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v237 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v242 = cat_w(v107, R([vdupq_n_u32(0); 8]));
			stj_u64(v96, add64(v242, v102), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v237 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v245 = 13u32.wrapping_mul(v60);
			v249 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v245 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, sx64(v107), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v245 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v253 = 14u32.wrapping_mul(v60);
			v257 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v253 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			stj_u64(v96, cat_w((lo::<8, 16>(shr64(v102, (3u64 as u32) % 64))), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v253 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v262 = and_r(v102, splat64(1u64 as u64));
			v264 = ne64(v262, R([vdupq_n_u32(0); 16]));
			v265 = bic_r(v96, v264);
			v266 = eor_r(v102, v104);
			v268 = bsl_w(v265, add64(v102, v242), v266);
			v269 = 15u32.wrapping_mul(v60);
			stj_u64(v96, v268, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v269 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v275 = 16u32.wrapping_mul(v60);
			v279 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v275 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v280 = { let w0 = l64(v102); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
			v282 = cat_w((lo::<8, 16>(v280)), R([vdupq_n_u32(0); 8]));
			v283 = { let w0 = l64(v104); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
			stj_u64(v96, add64(v282, shl64(cat_w((lo::<8, 16>(v283)), R([vdupq_n_u32(0); 8])), (8u64 as u32) % 64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v275 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v289 = 17u32.wrapping_mul(v60);
			v293 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v289 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v294 = { let w0 = words8(v107); let w1 = words8(splat(v60 as u32)); let mut _o = [0u32; 32]; let mut _m = bits(&v96); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs8(_o) };
			v298 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v294), 8);
			stj_u64(v96, v298, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v289 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			v300 = 18u32.wrapping_mul(v60);
			v304 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v300 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
			v306 = eq64(v262, splat64(0u64 as u64));
			v307 = and_r(v96, v306);
			v308 = bic_r(v96, v307);
			v309 = any(&v308);
			if v309 {
				v312 = lo::<8, 16>(shr64(v102, (2u64 as u32) % 64));
				v315 = cge_r(sub_r(v312, splat(1u32 as u32)), v107);
				v316 = and_r(v308, v315);
				v318 = bsl_w(v316, splat64(((4294967295u32 as u64)) as u64), v242);
				v319 = orr_r(v307, v316);
				v320 = bic_r(v308, v319);
				v321 = any(&v320);
				if v321 {
					v329 = ne64(and_r(v102, splat64(2u64 as u64)), splat64(0u64 as u64));
					v330 = and_r(v320, v329);
					v332 = cat_w(sub_r(v107, v312), R([vdupq_n_u32(0); 8]));
					v333 = bsl_w(v330, v332, v318);
					v334 = orr_r(v319, v330);
					v335 = bic_r(v320, v334);
					v338 = bsl_w(v335, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v332), v333);
					v324 = v338;
					break 'b19;
				} else {
					v324 = v318;
					break 'b19;
				}
			} else {
				v324 = v242;
				break 'b19;
			}
		}
		stj_u64(v96, v324, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v300 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
		(v341, v342, v343) = (v96, 0u32, v102);
		'l20: loop {
			'b25: {
				v344 = any(&v341);
				if v344 {
					v399 = clt_r(splat(v342 as u32), and_r(v107, splat(7u32 as u32)));
					v400 = and_r(v341, v399);
					v401 = any(&v400);
					if v401 {
						v406 = bsl_w(v400, add64(mul64(v343, splat64(3u64 as u64)), v104), v343);
						v407 = bic_r(v400, v95);
						v408 = any(&v407);
						if v408 {
							v411 = v342.wrapping_add(1u32);
							(v341, v342, v343) = (v407, v411, v406);
							continue 'l20;
						} else {
							v346 = v406;
							break 'b25;
						}
					} else {
						v346 = v343;
						break 'b25;
					}
				} else {
					v346 = v343;
					break 'b25;
				}
			}
			'b30: {
				v347 = 19u32.wrapping_mul(v60);
				stj_u64(v96, v346, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v347 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v353 = 20u32.wrapping_mul(v60);
				v357 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v353 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v358 = add64(v102, splat64(v62 as u64));
				stj_u64(v96, add64(v358, splat64(v62.wrapping_shl(3u64 as u32) as u64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v353 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v362 = 21u32.wrapping_mul(v60);
				v366 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v362 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v367 = (4294967295u32 as u64);
				v368 = and_r(v102, splat64(v367 as u64));
				v371 = eq64(v368, and_r(v104, splat64(v367 as u64)));
				v372 = bic_r(v96, v371);
				stj_u64(v96, cat_w(bsl_r(v372, splat(2u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v362 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v376 = 22u32.wrapping_mul(v60);
				v380 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v376 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v382 = ne64(v102, R([vdupq_n_u32(0); 16]));
				v383 = bic_r(v96, v382);
				stj_u64(v96, cat_w(bsl_r(v383, splat(6u32 as u32), splat(5u32 as u32)), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v376 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v387 = 23u32.wrapping_mul(v60);
				v391 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v387 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v392 = { let w0 = l64(v102); let w1 = l64(v104); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
				stj_u64(v96, v392, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v387 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				if ((((v62 & 1u64)) != 0u64)) {
					v416 = 8u32;
					break 'b30;
				} else {
					v416 = 4u32;
					break 'b30;
				}
			}
			'b34: {
				v417 = 24u32.wrapping_mul(v60);
				v421 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v417 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v422 = mul_r(v93, splat(v416 as u32));
				v425 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v422), 1);
				stj_u64(v96, v425, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v417 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v427 = 25u32.wrapping_mul(v60);
				v431 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v427 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v432 = add_r(v93, splat(3u32 as u32));
				v435 = mul64(cat_w(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v432.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 8])), splat64(1000u64 as u64));
				stj_u64(v96, add64(v435, cat_w(and_r(v432, splat(255u32 as u32)), R([vdupq_n_u32(0); 8]))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v427 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v440 = 26u32.wrapping_mul(v60);
				v444 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v440 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v447 = eq64(and_r(v102, splat64(3u64 as u64)), splat64(0u64 as u64));
				v448 = and_r(v96, v447);
				v449 = bic_r(v96, v447);
				v450 = any(&v448);
				if v450 {
					(v468, v469, v470) = (v448, 0u32, v104);
					'l33: loop {
						v471 = any(&v468);
						if v471 {
							v475 = clt_r(splat(v469 as u32), and_r(v107, splat(15u32 as u32)));
							v476 = and_r(v468, v475);
							v477 = any(&v476);
							if v477 {
								v480 = mul64(v470, splat64(31u64 as u64));
								v483 = bsl_w(v476, add64(v480, splat64(((v469 as u64)) as u64)), v470);
								if v477 {
									v486 = v469.wrapping_add(2u32);
									(v468, v469, v470) = (v476, v486, v483);
									continue 'l33;
								} else {
									v454 = v483;
									break 'b34;
								}
							} else {
								v454 = v470;
								break 'b34;
							}
						} else {
							v454 = v470;
							break 'b34;
						}
					}
				} else {
					v454 = splat64(v39 as u64);
					break 'b34;
				}
			}
			'b41: {
				stj_u64(v96, bsl_w(v449, v102, v454), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v440 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v459 = ((((v62 & 7u64)) as u32)).wrapping_add(1u32);
				v460 = 27u32.wrapping_mul(v60);
				v464 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v460 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v465 = mul_r(v93, splat(v459 as u32));
				if ((v459 == 8u32)) {
					v491 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v465), 1);
					v494 = v491;
					break 'b41;
				} else {
					if v97 {
						if ((v459 == 4u32)) {
							v503 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v465), 1);
							v504 = cat_w(v503, R([vdupq_n_u32(0); 8]));
							v494 = v504;
							break 'b41;
						} else {
							if v97 {
								if ((v459 == 2u32)) {
									v512 = ld_u16((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v465), 1);
									v513 = cat_w(v512, R([vdupq_n_u32(0); 8]));
									v494 = v513;
									break 'b41;
								} else {
									if v97 {
										if ((v459 == 1u32)) {
											v521 = ld_u8((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v465), 1);
											v522 = cat_w(v521, R([vdupq_n_u32(0); 8]));
											v494 = v522;
											break 'b41;
										} else {
											if v97 {
												v526 = add64(splat64(v18 as u64), cat_w(v465, R([vdupq_n_u32(0); 8])));
												v527 = (v18 as u64);
												v531 = lo::<8, 16>(and_r(add64(splat64(v527 as u64), cat_w(v465, R([vdupq_n_u32(0); 8]))), splat64(7u64 as u64)));
												v533 = sub64(v526, cat_w(v531, R([vdupq_n_u32(0); 8])));
												v534 = mul_r(v531, splat(8u32 as u32));
												v535 = lda_u64(v533, v96);
												v537 = shrv64(v535, and_r(lo::<8, 16>(cat_w(v534, R([vdupq_n_u32(0); 8]))), splat(63)));
												v538 = cne_r(v534, splat(0u32 as u32));
												v543 = and_r(v538, cgt_r(add_r(v534, splat(v459.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
												v544 = and_r(v96, v543);
												v545 = bic_r(v96, v543);
												v547 = lda_u64(add64(v533, splat64(8u64 as u64)), v544);
												v552 = bsl_w(v545, v537, orr_r(v537, shlv64(v547, and_r(lo::<8, 16>(cat_w(sub_r(splat(64u32 as u32), v534), R([vdupq_n_u32(0); 8]))), splat(63)))));
												v494 = v552;
												break 'b41;
											} else {
												v494 = splat64(v39 as u64);
												break 'b41;
											}
										}
									} else {
										v494 = splat64(v39 as u64);
										break 'b41;
									}
								}
							} else {
								v494 = splat64(v39 as u64);
								break 'b41;
							}
						}
					} else {
						v494 = splat64(v39 as u64);
						break 'b41;
					}
				}
			}
			'b50: {
				v495 = 8u32.wrapping_mul(v459);
				if ((v495 >= 64u32)) {
					v555 = (!0u64);
					v561 = v555;
					break 'b50;
				} else {
					v559 = 1u64.wrapping_shl(((v495 as u64)) as u32).wrapping_sub(1u64);
					v561 = v559;
					break 'b50;
				}
			}
			stj_u64(v96, and_r(v494, splat64(v561 as u64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v460 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
			return;
		}
	} else {
		return;
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn wide_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = core::ptr::null_mut();
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_wide_lanes_f(cx);
		} else {
			b0_wide_lanes_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
