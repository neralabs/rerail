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
	let mut v324: R<8>;
	let mut v325: R<8>;
	let mut v327: R<16>;
	let mut v328: R<16>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v333: R<16>;
	let mut v336: R<16>;
	let mut v339: R<8>;
	let mut v340: u32;
	let mut v341: R<16>;
	let mut v342: bool;
	let mut v397: R<8>;
	let mut v398: R<8>;
	let mut v399: bool;
	let mut v344: R<16>;
	let mut v404: R<16>;
	let mut v405: R<8>;
	let mut v406: bool;
	let mut v345: u32;
	let mut v351: u32;
	let mut v355: R<16>;
	let mut v356: R<16>;
	let mut v360: u32;
	let mut v364: R<16>;
	let mut v365: u64;
	let mut v366: R<16>;
	let mut v369: R<8>;
	let mut v370: R<8>;
	let mut v374: u32;
	let mut v378: R<16>;
	let mut v380: R<8>;
	let mut v381: R<8>;
	let mut v385: u32;
	let mut v389: R<16>;
	let mut v390: R<16>;
	let mut v409: u32;
	let mut v414: u32;
	let mut v415: u32;
	let mut v419: R<16>;
	let mut v420: R<8>;
	let mut v423: R<16>;
	let mut v425: u32;
	let mut v429: R<16>;
	let mut v430: R<8>;
	let mut v433: R<16>;
	let mut v438: u32;
	let mut v442: R<16>;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: bool;
	let mut v466: R<8>;
	let mut v467: u32;
	let mut v468: R<16>;
	let mut v452: R<16>;
	let mut v469: bool;
	let mut v457: u32;
	let mut v458: u32;
	let mut v462: R<16>;
	let mut v463: R<8>;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v475: bool;
	let mut v489: R<16>;
	let mut v492: R<16>;
	let mut v478: R<16>;
	let mut v481: R<16>;
	let mut v493: u32;
	let mut v484: u32;
	let mut v553: u64;
	let mut v559: u64;
	let mut v557: u64;
	let mut v501: R<8>;
	let mut v502: R<16>;
	let mut v510: R<8>;
	let mut v511: R<16>;
	let mut v519: R<8>;
	let mut v520: R<16>;
	let mut v524: R<16>;
	let mut v525: u64;
	let mut v529: R<8>;
	let mut v531: R<16>;
	let mut v532: R<8>;
	let mut v533: R<16>;
	let mut v535: R<16>;
	let mut v536: R<8>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v545: R<16>;
	let mut v550: R<16>;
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
				v199 = bsl_w(v194, { let w0 = l64(v103); let w1 = l64(v105); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 16]));
				v202 = v199;
				break 'b14;
			} else {
				v202 = splat64(v39 as u64);
				break 'b14;
			}
		}
		'b17: {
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
			v295 = bsl_r(v97, { let w0 = words8(v108); let w1 = words8(splat(v60 as u32)); regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 8]));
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
				v324 = ne64(and_r(v103, splat64(2u64 as u64)), splat64(0u64 as u64));
				v325 = and_r(v321, v324);
				v327 = cat_w(sub_r(v108, v313), R([vdupq_n_u32(0); 8]));
				v328 = bsl_w(v325, v327, v319);
				v329 = orr_r(v320, v325);
				v330 = bic_r(v321, v329);
				v333 = bsl_w(v330, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v327), v328);
				v336 = v333;
				break 'b17;
			} else {
				v336 = v243;
				break 'b17;
			}
		}
		stj_u64(v97, v336, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v301 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
		(v339, v340, v341) = (v97, 0u32, v103);
		'l18: loop {
			'b23: {
				v342 = any(&v339);
				if v342 {
					v397 = clt_r(splat(v340 as u32), and_r(v108, splat(7u32 as u32)));
					v398 = and_r(v339, v397);
					v399 = any(&v398);
					if v399 {
						v404 = bsl_w(v398, add64(mul64(v341, splat64(3u64 as u64)), v105), v341);
						v405 = bic_r(v398, v96);
						v406 = any(&v405);
						if v406 {
							v409 = v340.wrapping_add(1u32);
							(v339, v340, v341) = (v405, v409, v404);
							continue 'l18;
						} else {
							v344 = v404;
							break 'b23;
						}
					} else {
						v344 = v341;
						break 'b23;
					}
				} else {
					v344 = v341;
					break 'b23;
				}
			}
			'b28: {
				v345 = 19u32.wrapping_mul(v60);
				stj_u64(v97, v344, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v345 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v351 = 20u32.wrapping_mul(v60);
				v355 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v351 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v356 = add64(v103, splat64(v62 as u64));
				stj_u64(v97, add64(v356, splat64(v62.wrapping_shl(3u64 as u32) as u64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v351 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v360 = 21u32.wrapping_mul(v60);
				v364 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v360 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v365 = (4294967295u32 as u64);
				v366 = and_r(v103, splat64(v365 as u64));
				v369 = eq64(v366, and_r(v105, splat64(v365 as u64)));
				v370 = bic_r(v97, v369);
				stj_u64(v97, cat_w(bsl_r(v370, splat(2u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v360 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v374 = 22u32.wrapping_mul(v60);
				v378 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v374 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v380 = ne64(v103, R([vdupq_n_u32(0); 16]));
				v381 = bic_r(v97, v380);
				stj_u64(v97, cat_w(bsl_r(v381, splat(6u32 as u32), splat(5u32 as u32)), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v374 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v385 = 23u32.wrapping_mul(v60);
				v389 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v385 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v390 = { let w0 = l64(v103); let w1 = l64(v105); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
				stj_u64(v97, v390, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v385 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				if ((((v62 & 1u64)) != 0u64)) {
					v414 = 8u32;
					break 'b28;
				} else {
					v414 = 4u32;
					break 'b28;
				}
			}
			'b32: {
				v415 = 24u32.wrapping_mul(v60);
				v419 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v415 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v420 = mul_r(v93, splat(v414 as u32));
				v423 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v420), 1);
				stj_u64(v97, v423, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v415 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v425 = 25u32.wrapping_mul(v60);
				v429 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v425 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v430 = add_r(v93, splat(3u32 as u32));
				v433 = mul64(cat_w(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v430.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 8])), splat64(1000u64 as u64));
				stj_u64(v97, add64(v433, cat_w(and_r(v430, splat(255u32 as u32)), R([vdupq_n_u32(0); 8]))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v425 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v438 = 26u32.wrapping_mul(v60);
				v442 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v438 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v445 = eq64(and_r(v103, splat64(3u64 as u64)), splat64(0u64 as u64));
				v446 = and_r(v97, v445);
				v447 = bic_r(v97, v445);
				v448 = any(&v446);
				if v448 {
					(v466, v467, v468) = (v446, 0u32, v105);
					'l31: loop {
						v469 = any(&v466);
						if v469 {
							v473 = clt_r(splat(v467 as u32), and_r(v108, splat(15u32 as u32)));
							v474 = and_r(v466, v473);
							v475 = any(&v474);
							if v475 {
								v478 = mul64(v468, splat64(31u64 as u64));
								v481 = bsl_w(v474, add64(v478, splat64(((v467 as u64)) as u64)), v468);
								if v475 {
									v484 = v467.wrapping_add(2u32);
									(v466, v467, v468) = (v474, v484, v481);
									continue 'l31;
								} else {
									v452 = v481;
									break 'b32;
								}
							} else {
								v452 = v468;
								break 'b32;
							}
						} else {
							v452 = v468;
							break 'b32;
						}
					}
				} else {
					v452 = splat64(v39 as u64);
					break 'b32;
				}
			}
			'b39: {
				stj_u64(v97, bsl_w(v447, v103, v452), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v438 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v457 = ((((v62 & 7u64)) as u32)).wrapping_add(1u32);
				v458 = 27u32.wrapping_mul(v60);
				v462 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v458 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v463 = mul_r(v93, splat(v457 as u32));
				if ((v457 == 8u32)) {
					v489 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v463), 1);
					v492 = v489;
					break 'b39;
				} else {
					if v98 {
						if ((v457 == 4u32)) {
							v501 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v463), 1);
							v502 = cat_w(v501, R([vdupq_n_u32(0); 8]));
							v492 = v502;
							break 'b39;
						} else {
							if v98 {
								if ((v457 == 2u32)) {
									v510 = ld_u16((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v463), 1);
									v511 = cat_w(v510, R([vdupq_n_u32(0); 8]));
									v492 = v511;
									break 'b39;
								} else {
									if v98 {
										if ((v457 == 1u32)) {
											v519 = ld_u8((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v97, v463), 1);
											v520 = cat_w(v519, R([vdupq_n_u32(0); 8]));
											v492 = v520;
											break 'b39;
										} else {
											if v98 {
												v524 = add64(splat64(v18 as u64), cat_w(v463, R([vdupq_n_u32(0); 8])));
												v525 = (v18 as u64);
												v529 = lo::<8, 16>(and_r(add64(splat64(v525 as u64), cat_w(v463, R([vdupq_n_u32(0); 8]))), splat64(7u64 as u64)));
												v531 = sub64(v524, cat_w(v529, R([vdupq_n_u32(0); 8])));
												v532 = mul_r(v529, splat(8u32 as u32));
												v533 = lda_u64(v531, v97);
												v535 = shrv64(v533, and_r(lo::<8, 16>(cat_w(v532, R([vdupq_n_u32(0); 8]))), splat(63)));
												v536 = cne_r(v532, splat(0u32 as u32));
												v541 = and_r(v536, cgt_r(add_r(v532, splat(v457.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
												v542 = and_r(v97, v541);
												v543 = bic_r(v97, v541);
												v545 = lda_u64(add64(v531, splat64(8u64 as u64)), v542);
												v550 = bsl_w(v543, v535, orr_r(v535, shlv64(v545, and_r(lo::<8, 16>(cat_w(sub_r(splat(64u32 as u32), v532), R([vdupq_n_u32(0); 8]))), splat(63)))));
												v492 = v550;
												break 'b39;
											} else {
												v492 = splat64(v39 as u64);
												break 'b39;
											}
										}
									} else {
										v492 = splat64(v39 as u64);
										break 'b39;
									}
								}
							} else {
								v492 = splat64(v39 as u64);
								break 'b39;
							}
						}
					} else {
						v492 = splat64(v39 as u64);
						break 'b39;
					}
				}
			}
			'b48: {
				v493 = 8u32.wrapping_mul(v457);
				if ((v493 >= 64u32)) {
					v553 = (!0u64);
					v559 = v553;
					break 'b48;
				} else {
					v557 = 1u64.wrapping_shl(((v493 as u64)) as u32).wrapping_sub(1u64);
					v559 = v557;
					break 'b48;
				}
			}
			stj_u64(v97, and_r(v492, splat64(v559 as u64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v458 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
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
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v326: R<16>;
	let mut v327: R<16>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v332: R<16>;
	let mut v335: R<16>;
	let mut v338: R<8>;
	let mut v339: u32;
	let mut v340: R<16>;
	let mut v341: bool;
	let mut v396: R<8>;
	let mut v397: R<8>;
	let mut v398: bool;
	let mut v343: R<16>;
	let mut v403: R<16>;
	let mut v404: R<8>;
	let mut v405: bool;
	let mut v344: u32;
	let mut v350: u32;
	let mut v354: R<16>;
	let mut v355: R<16>;
	let mut v359: u32;
	let mut v363: R<16>;
	let mut v364: u64;
	let mut v365: R<16>;
	let mut v368: R<8>;
	let mut v369: R<8>;
	let mut v373: u32;
	let mut v377: R<16>;
	let mut v379: R<8>;
	let mut v380: R<8>;
	let mut v384: u32;
	let mut v388: R<16>;
	let mut v389: R<16>;
	let mut v408: u32;
	let mut v413: u32;
	let mut v414: u32;
	let mut v418: R<16>;
	let mut v419: R<8>;
	let mut v422: R<16>;
	let mut v424: u32;
	let mut v428: R<16>;
	let mut v429: R<8>;
	let mut v432: R<16>;
	let mut v437: u32;
	let mut v441: R<16>;
	let mut v444: R<8>;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v447: bool;
	let mut v465: R<8>;
	let mut v466: u32;
	let mut v467: R<16>;
	let mut v451: R<16>;
	let mut v468: bool;
	let mut v456: u32;
	let mut v457: u32;
	let mut v461: R<16>;
	let mut v462: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v474: bool;
	let mut v488: R<16>;
	let mut v491: R<16>;
	let mut v477: R<16>;
	let mut v480: R<16>;
	let mut v492: u32;
	let mut v483: u32;
	let mut v552: u64;
	let mut v558: u64;
	let mut v556: u64;
	let mut v500: R<8>;
	let mut v501: R<16>;
	let mut v509: R<8>;
	let mut v510: R<16>;
	let mut v518: R<8>;
	let mut v519: R<16>;
	let mut v523: R<16>;
	let mut v524: u64;
	let mut v528: R<8>;
	let mut v530: R<16>;
	let mut v531: R<8>;
	let mut v532: R<16>;
	let mut v534: R<16>;
	let mut v535: R<8>;
	let mut v540: R<8>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v544: R<16>;
	let mut v549: R<16>;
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
				v198 = bsl_w(v193, { let w0 = l64(v102); let w1 = l64(v104); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 16]));
				v201 = v198;
				break 'b14;
			} else {
				v201 = splat64(v39 as u64);
				break 'b14;
			}
		}
		'b17: {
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
			v294 = bsl_r(v96, { let w0 = words8(v107); let w1 = words8(splat(v60 as u32)); regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 8]));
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
				v323 = ne64(and_r(v102, splat64(2u64 as u64)), splat64(0u64 as u64));
				v324 = and_r(v320, v323);
				v326 = cat_w(sub_r(v107, v312), R([vdupq_n_u32(0); 8]));
				v327 = bsl_w(v324, v326, v318);
				v328 = orr_r(v319, v324);
				v329 = bic_r(v320, v328);
				v332 = bsl_w(v329, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v326), v327);
				v335 = v332;
				break 'b17;
			} else {
				v335 = v242;
				break 'b17;
			}
		}
		stj_u64(v96, v335, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v300 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
		(v338, v339, v340) = (v96, 0u32, v102);
		'l18: loop {
			'b23: {
				v341 = any(&v338);
				if v341 {
					v396 = clt_r(splat(v339 as u32), and_r(v107, splat(7u32 as u32)));
					v397 = and_r(v338, v396);
					v398 = any(&v397);
					if v398 {
						v403 = bsl_w(v397, add64(mul64(v340, splat64(3u64 as u64)), v104), v340);
						v404 = bic_r(v397, v95);
						v405 = any(&v404);
						if v405 {
							v408 = v339.wrapping_add(1u32);
							(v338, v339, v340) = (v404, v408, v403);
							continue 'l18;
						} else {
							v343 = v403;
							break 'b23;
						}
					} else {
						v343 = v340;
						break 'b23;
					}
				} else {
					v343 = v340;
					break 'b23;
				}
			}
			'b28: {
				v344 = 19u32.wrapping_mul(v60);
				stj_u64(v96, v343, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v344 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v350 = 20u32.wrapping_mul(v60);
				v354 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v350 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v355 = add64(v102, splat64(v62 as u64));
				stj_u64(v96, add64(v355, splat64(v62.wrapping_shl(3u64 as u32) as u64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v350 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v359 = 21u32.wrapping_mul(v60);
				v363 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v359 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v364 = (4294967295u32 as u64);
				v365 = and_r(v102, splat64(v364 as u64));
				v368 = eq64(v365, and_r(v104, splat64(v364 as u64)));
				v369 = bic_r(v96, v368);
				stj_u64(v96, cat_w(bsl_r(v369, splat(2u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v359 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v373 = 22u32.wrapping_mul(v60);
				v377 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v373 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v379 = ne64(v102, R([vdupq_n_u32(0); 16]));
				v380 = bic_r(v96, v379);
				stj_u64(v96, cat_w(bsl_r(v380, splat(6u32 as u32), splat(5u32 as u32)), R([vdupq_n_u32(0); 8])), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v373 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v384 = 23u32.wrapping_mul(v60);
				v388 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v384 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v389 = { let w0 = l64(v102); let w1 = l64(v104); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
				stj_u64(v96, v389, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v384 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				if ((((v62 & 1u64)) != 0u64)) {
					v413 = 8u32;
					break 'b28;
				} else {
					v413 = 4u32;
					break 'b28;
				}
			}
			'b32: {
				v414 = 24u32.wrapping_mul(v60);
				v418 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v414 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v419 = mul_r(v93, splat(v413 as u32));
				v422 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v419), 1);
				stj_u64(v96, v422, |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v414 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v424 = 25u32.wrapping_mul(v60);
				v428 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v424 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v429 = add_r(v93, splat(3u32 as u32));
				v432 = mul64(cat_w(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v429.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 8])), splat64(1000u64 as u64));
				stj_u64(v96, add64(v432, cat_w(and_r(v429, splat(255u32 as u32)), R([vdupq_n_u32(0); 8]))), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v424 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v437 = 26u32.wrapping_mul(v60);
				v441 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v437 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v444 = eq64(and_r(v102, splat64(3u64 as u64)), splat64(0u64 as u64));
				v445 = and_r(v96, v444);
				v446 = bic_r(v96, v444);
				v447 = any(&v445);
				if v447 {
					(v465, v466, v467) = (v445, 0u32, v104);
					'l31: loop {
						v468 = any(&v465);
						if v468 {
							v472 = clt_r(splat(v466 as u32), and_r(v107, splat(15u32 as u32)));
							v473 = and_r(v465, v472);
							v474 = any(&v473);
							if v474 {
								v477 = mul64(v467, splat64(31u64 as u64));
								v480 = bsl_w(v473, add64(v477, splat64(((v466 as u64)) as u64)), v467);
								if v474 {
									v483 = v466.wrapping_add(2u32);
									(v465, v466, v467) = (v473, v483, v480);
									continue 'l31;
								} else {
									v451 = v480;
									break 'b32;
								}
							} else {
								v451 = v467;
								break 'b32;
							}
						} else {
							v451 = v467;
							break 'b32;
						}
					}
				} else {
					v451 = splat64(v39 as u64);
					break 'b32;
				}
			}
			'b39: {
				stj_u64(v96, bsl_w(v446, v102, v451), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v437 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
				v456 = ((((v62 & 7u64)) as u32)).wrapping_add(1u32);
				v457 = 27u32.wrapping_mul(v60);
				v461 = add64(splat64(v21 as u64), mul64(cat_w(add_r(splat(v457 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(8u64 as u64)));
				v462 = mul_r(v93, splat(v456 as u32));
				if ((v456 == 8u32)) {
					v488 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v462), 1);
					v491 = v488;
					break 'b39;
				} else {
					if v97 {
						if ((v456 == 4u32)) {
							v500 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v462), 1);
							v501 = cat_w(v500, R([vdupq_n_u32(0); 8]));
							v491 = v501;
							break 'b39;
						} else {
							if v97 {
								if ((v456 == 2u32)) {
									v509 = ld_u16((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v462), 1);
									v510 = cat_w(v509, R([vdupq_n_u32(0); 8]));
									v491 = v510;
									break 'b39;
								} else {
									if v97 {
										if ((v456 == 1u32)) {
											v518 = ld_u8((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v96, v462), 1);
											v519 = cat_w(v518, R([vdupq_n_u32(0); 8]));
											v491 = v519;
											break 'b39;
										} else {
											if v97 {
												v523 = add64(splat64(v18 as u64), cat_w(v462, R([vdupq_n_u32(0); 8])));
												v524 = (v18 as u64);
												v528 = lo::<8, 16>(and_r(add64(splat64(v524 as u64), cat_w(v462, R([vdupq_n_u32(0); 8]))), splat64(7u64 as u64)));
												v530 = sub64(v523, cat_w(v528, R([vdupq_n_u32(0); 8])));
												v531 = mul_r(v528, splat(8u32 as u32));
												v532 = lda_u64(v530, v96);
												v534 = shrv64(v532, and_r(lo::<8, 16>(cat_w(v531, R([vdupq_n_u32(0); 8]))), splat(63)));
												v535 = cne_r(v531, splat(0u32 as u32));
												v540 = and_r(v535, cgt_r(add_r(v531, splat(v456.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
												v541 = and_r(v96, v540);
												v542 = bic_r(v96, v540);
												v544 = lda_u64(add64(v530, splat64(8u64 as u64)), v541);
												v549 = bsl_w(v542, v534, orr_r(v534, shlv64(v544, and_r(lo::<8, 16>(cat_w(sub_r(splat(64u32 as u32), v531), R([vdupq_n_u32(0); 8]))), splat(63)))));
												v491 = v549;
												break 'b39;
											} else {
												v491 = splat64(v39 as u64);
												break 'b39;
											}
										}
									} else {
										v491 = splat64(v39 as u64);
										break 'b39;
									}
								}
							} else {
								v491 = splat64(v39 as u64);
								break 'b39;
							}
						}
					} else {
						v491 = splat64(v39 as u64);
						break 'b39;
					}
				}
			}
			'b48: {
				v492 = 8u32.wrapping_mul(v456);
				if ((v492 >= 64u32)) {
					v552 = (!0u64);
					v558 = v552;
					break 'b48;
				} else {
					v556 = 1u64.wrapping_shl(((v492 as u64)) as u32).wrapping_sub(1u64);
					v558 = v556;
					break 'b48;
				}
			}
			stj_u64(v96, and_r(v491, splat64(v558 as u64)), |j| ((0u64.wrapping_add((v21 as u64))).wrapping_add(((((v457 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 8)) as *mut u8);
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
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 8704);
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
