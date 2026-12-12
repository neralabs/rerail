//! `parent_step` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b1_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let mut v9: R<8>;
	let mut v14: R<8>;
	let mut v24: u32;
	let mut v26: u64;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: R<8>;
	let mut v50: u32;
	let mut v51: R<8>;
	let mut v56: u32;
	let mut v57: R<8>;
	let mut v82: R<8>;
	let mut v65: u32;
	let mut v67: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v78: u32;
	let mut v80: R<8>;
	let mut v85: u64;
	let mut v92: u64;
	let mut v90: u64;
	let mut v94: R<8>;
	let mut v95: R<16>;
	let mut v100: R<16>;
	let mut v101: R<16>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v115: u32;
	let mut v121: u32;
	let mut v122: R<8>;
	let mut v123: u64;
	let mut v125: R<16>;
	let mut v128: R<16>;
	let mut v133: R<8>;
	let mut v134: R<16>;
	let mut v137: R<16>;
	let mut v139: u64;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v144: R<16>;
	let mut v148: R<8>;
	let mut v149: R<16>;
	let mut v152: R<16>;
	let mut v154: R<8>;
	let mut v159: u32;
	let mut v163: u64;
	let mut v168: R<8>;
	let mut v169: u64;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: R<8>;
	let mut v173: bool;
	let mut v178: u32;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v193: u32;
	let mut v196: u64;
	let mut v198: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v203: bool;
	let mut v206: R<16>;
	let mut v208: R<8>;
	let mut v209: R<8>;
	let mut v211: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v222: bool;
	let mut v224: R<16>;
	let mut v225: R<16>;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: bool;
	let mut v237: R<16>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v242: R<8>;
	let mut v243: u64;
	let mut v245: R<16>;
	let mut v248: R<8>;
	let mut v263: R<16>;
	let mut v251: R<16>;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v256: R<8>;
	let mut v257: u64;
	let mut v259: R<16>;
	let mut v270: R<8>;
	let mut v271: R<16>;
	let mut v266: R<8>;
	let mut v276: R<16>;
	let mut v288: R<8>;
	let mut v289: R<16>;
	let mut v278: R<8>;
	let mut v281: R<16>;
	let mut v284: R<16>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: bool;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v325: bool;
	let mut v297: R<8>;
	let mut v329: R<16>;
	let mut v331: R<8>;
	let mut v332: R<8>;
	let mut v334: R<8>;
	let mut v339: R<16>;
	let mut v340: R<16>;
	let mut v343: R<16>;
	let mut v345: R<16>;
	let mut v347: R<16>;
	let mut v351: R<16>;
	let mut v352: R<8>;
	let mut v354: R<8>;
	let mut v355: R<8>;
	let mut v361: R<16>;
	let mut v362: R<16>;
	let mut v365: R<8>;
	let mut v366: R<8>;
	let mut v367: bool;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v304: u32;
	let mut v308: u32;
	let mut v312: R<16>;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v317: R<8>;
	let mut v319: R<16>;
	let mut v320: bool;
	let mut v370: R<8>;
	let mut v375: R<16>;
	let mut v398: R<8>;
	let mut v399: R<16>;
	let mut v379: R<16>;
	let mut v380: R<16>;
	let mut v383: R<16>;
	let mut v385: R<8>;
	let mut v386: R<8>;
	let mut v388: R<8>;
	let mut v393: R<16>;
	let mut v402: u64;
	let mut v409: u64;
	let mut v407: u64;
	let mut v411: R<16>;
	'b3: {
		v9 = k;
		v14 = R([vdupq_n_u32(0); 8]);
		v24 = 0u32;
		v26 = 0u64;
		v40 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = (v40.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v44 = 1u32.wrapping_add(a3);
		v45 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v50 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v51 = mul_r(v45, splat(v50 as u32));
		v56 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v57 = add_r(v51, splat(v56 as u32));
		if ((v44 == 0u32)) {
			v82 = v57;
			break 'b3;
		} else {
			v65 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v67 = sub_r(splat(v65 as u32), ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v45.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v69 = clt_r(v67, splat(1024u32 as u32));
			v70 = bic_r(v9, v69);
			v71 = bsl_r(v70, splat(1024u32 as u32), v67);
			v78 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(v44)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = add_r(v57, mul_r(v71, splat(v78 as u32)));
			v82 = v80;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 >= 8u32)) {
			v85 = (!0u64);
			v92 = v85;
			break 'b6;
		} else {
			v90 = 1u64.wrapping_shl(((v43.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v92 = v90;
			break 'b6;
		}
	}
	'b11: {
		v94 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v43 as u32));
		v95 = cat_w(v82, R([vdupq_n_u32(0); 8]));
		v100 = lda_u64(add64(splat64(a0 as u64), add64(v95, cat_w(v94, R([vdupq_n_u32(0); 8])))), v9);
		v101 = and_r(v100, splat64(v92 as u64));
		v103 = eq64(v101, splat64(v92 as u64));
		v104 = and_r(v9, v103);
		v105 = bic_r(v9, v103);
		v106 = any(&v104);
		if v106 {
			'b12: {
				v109 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = (((a1.wrapping_add((((44u32.wrapping_add(v109).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v121 = (((a1.wrapping_add((((60u32.wrapping_add(v109).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v122 = mul_r(v45, splat(4u32 as u32));
				v123 = (v121 as u64);
				v125 = add64(splat64(v123 as u64), cat_w(v122, R([vdupq_n_u32(0); 8])));
				if v106 {
					v133 = ld_u32((0u64.wrapping_add((v123 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v122), 1);
					v134 = cat_w(v133, R([vdupq_n_u32(0); 8]));
					v137 = v134;
					break 'b12;
				} else {
					v137 = splat64(v26 as u64);
					break 'b12;
				}
			}
			'b15: {
				v139 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v141 = lo::<8, 16>(and_r(v137, splat64(v139 as u64)));
				v142 = add_r(v122, splat(4u32 as u32));
				v144 = add64(splat64(v123 as u64), cat_w(v142, R([vdupq_n_u32(0); 8])));
				if v106 {
					v148 = ld_u32((0u64.wrapping_add((v123 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v142), 1);
					v149 = cat_w(v148, R([vdupq_n_u32(0); 8]));
					v152 = v149;
					break 'b15;
				} else {
					v152 = splat64(v26 as u64);
					break 'b15;
				}
			}
			'b20: {
				v154 = lo::<8, 16>(and_r(v152, splat64(v139 as u64)));
				v159 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v159 != 0u32)) {
					v163 = ((v115 as u64)).wrapping_add(8u64);
					if ((v163 > ((v159 as u64)))) {
						(v168, v169, v170, v171, v172) = (v14, 0u64, v104, v141, v154);
						break 'b20;
					} else {
						if v106 {
							v178 = v159.wrapping_sub(v115).wrapping_sub(8u32);
							v180 = clt_r(v154, splat(v178 as u32));
							v181 = bic_r(v104, v180);
							v182 = bsl_r(v181, splat(v178 as u32), v154);
							v184 = clt_r(v141, v182);
							v185 = bic_r(v104, v184);
							v186 = bsl_r(v185, v182, v141);
							(v168, v169, v170, v171, v172) = (v104, v26, v14, v186, v182);
							break 'b20;
						} else {
							(v168, v169, v170, v171, v172) = (v104, v26, v14, v141, v154);
							break 'b20;
						}
					}
				} else {
					(v168, v169, v170, v171, v172) = (v104, v26, v14, v141, v154);
					break 'b20;
				}
			}
			v173 = any(&v168);
			if v173 {
				'b27: {
					v193 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v196 = (((v193 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
					v198 = mul64(cat_w(v45, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
					v200 = lt64(v198, splat64(v196 as u64));
					v201 = and_r(v168, v200);
					v202 = bic_r(v168, v200);
					v203 = any(&v201);
					if v203 {
						v206 = sub64(splat64(v196 as u64), v198);
						v208 = lt64(splat64(4u64 as u64), v206);
						v209 = bic_r(v201, v208);
						v211 = lo::<8, 16>(bsl_w(v209, v206, splat64(4u64 as u64)));
						v214 = v211;
						break 'b27;
					} else {
						v214 = splat(v24 as u32);
						break 'b27;
					}
				}
				v215 = bsl_r(v202, splat(0u32 as u32), v214);
				v217 = ceq_r(v215, splat(0u32 as u32));
				v218 = and_r(v168, v217);
				v219 = bsl_w(v218, splat64(0u64 as u64), splat64(v169 as u64));
				v220 = orr_r(v170, v218);
				v221 = bic_r(v168, v220);
				v222 = any(&v221);
				if v222 {
					'b34: {
						v224 = cat_w(v171, R([vdupq_n_u32(0); 8]));
						v225 = cat_w(v172, R([vdupq_n_u32(0); 8]));
						v227 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
						v229 = ceq_r(v227, splat(0u32 as u32));
						v230 = bic_r(v221, v229);
						v231 = any(&v230);
						if v231 {
							'b37: {
								v237 = add64(v224, mul64(splat64(2u64 as u64), cat_w(sub_r(v227, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
								v239 = lt64(v237, v225);
								v240 = bic_r(v230, v239);
								v242 = lo::<8, 16>(bsl_w(v240, v225, v237));
								v243 = (v115 as u64);
								v245 = add64(splat64(v243 as u64), cat_w(v242, R([vdupq_n_u32(0); 8])));
								if v231 {
									if v231 {
										v270 = ld_u16((0u64.wrapping_add((v243 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v230, v242), 1);
										v271 = cat_w(v270, R([vdupq_n_u32(0); 8]));
										v263 = v271;
										break 'b37;
									} else {
										v263 = splat64(v26 as u64);
										break 'b37;
									}
								} else {
									v263 = splat64(v26 as u64);
									break 'b37;
								}
							}
							v266 = bsl_r(v230, (lo::<8, 16>(and_r(v263, splat64(65535u64 as u64)))), splat(0u32 as u32));
							v248 = v266;
							break 'b34;
						} else {
							v248 = splat(0u32 as u32);
							break 'b34;
						}
					}
					'b42: {
						v251 = add64(v224, mul64(splat64(2u64 as u64), cat_w(v227, R([vdupq_n_u32(0); 8]))));
						v253 = lt64(v251, v225);
						v254 = bic_r(v221, v253);
						v256 = lo::<8, 16>(bsl_w(v254, v225, v251));
						v257 = (v115 as u64);
						v259 = add64(splat64(v257 as u64), cat_w(v256, R([vdupq_n_u32(0); 8])));
						if v222 {
							if v222 {
								v288 = ld_u16((0u64.wrapping_add((v257 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v221, v256), 1);
								v289 = cat_w(v288, R([vdupq_n_u32(0); 8]));
								v276 = v289;
								break 'b42;
							} else {
								v276 = splat64(v26 as u64);
								break 'b42;
							}
						} else {
							v276 = splat64(v26 as u64);
							break 'b42;
						}
					}
					v278 = lo::<8, 16>(and_r(v276, splat64(65535u64 as u64)));
					v281 = add64(v224, mul64(splat64(2u64 as u64), cat_w(v215, R([vdupq_n_u32(0); 8]))));
					v284 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
					(v292, v293, v294) = (v221, v248, v248);
					'l43: loop {
						'b48: {
							v295 = any(&v292);
							if v295 {
								v323 = clt_r(v293, v278);
								v324 = and_r(v292, v323);
								v325 = any(&v324);
								if v325 {
									v329 = add64(v281, cat_w(v293, R([vdupq_n_u32(0); 8])));
									v331 = lt64(v329, v225);
									v332 = bic_r(v324, v331);
									v334 = lo::<8, 16>(bsl_w(v332, v225, v329));
									v339 = ld_u64((0u64.wrapping_add((v257 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v324, v334), 1);
									v340 = orr_r(v339, splat64(9259542123273814144u64 as u64));
									v343 = sub64(v340, and_r(v284, splat64(((!9259542123273814144u64)) as u64)));
									v345 = and_r(mvn_r(v339), v284);
									v347 = mvn_r(eor_r(v339, v284));
									v351 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v345, and_r(v347, mvn_r(v343))));
									v352 = sub_r(v278, v293);
									v354 = cge_r(v352, splat(8u32 as u32));
									v355 = bic_r(v324, v354);
									v361 = bsl_w(v355, and_r(v351, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v352), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v351);
									v362 = { let w0 = l64(v361); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v365 = bsl_r(v324, add_r(v294, (lo::<8, 16>(v362))), v294);
									v366 = bic_r(v324, v220);
									v367 = any(&v366);
									if v367 {
										v370 = add_r(v293, splat(8u32 as u32));
										(v292, v293, v294) = (v366, v370, v365);
										continue 'l43;
									} else {
										v297 = v365;
										break 'b48;
									}
								} else {
									v297 = v294;
									break 'b48;
								}
							} else {
								v297 = v294;
								break 'b48;
							}
						}
						'b55: {
							v298 = bic_r(v221, v220);
							v299 = bsl_r(v298, v297, v248);
							v304 = (((base_on(&v298, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v308 = (v304.wrapping_shr(((v109.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
							v312 = add64(v224, mul64(splat64(2u64 as u64), cat_w(sub_r(v215, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
							v314 = lt64(v312, v225);
							v315 = bic_r(v298, v314);
							v317 = lo::<8, 16>(bsl_w(v315, v225, v312));
							v319 = add64(splat64(v257 as u64), cat_w(v317, R([vdupq_n_u32(0); 8])));
							v320 = any(&v298);
							if v320 {
								if v320 {
									v398 = ld_u16((0u64.wrapping_add((v257 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v298, v317), 1);
									v399 = cat_w(v398, R([vdupq_n_u32(0); 8]));
									v375 = v399;
									break 'b55;
								} else {
									v375 = splat64(v26 as u64);
									break 'b55;
								}
							} else {
								v375 = splat64(v26 as u64);
								break 'b55;
							}
						}
						'b58: {
							v379 = add64(v281, cat_w((lo::<8, 16>(and_r(v375, splat64(65535u64 as u64)))), R([vdupq_n_u32(0); 8])));
							v380 = cat_w(v299, R([vdupq_n_u32(0); 8]));
							v383 = add64(v379, mul64(v380, splat64(((v308 as u64)) as u64)));
							v385 = lt64(v383, v225);
							v386 = bic_r(v298, v385);
							v388 = lo::<8, 16>(bsl_w(v386, v225, v383));
							v393 = ld_u64(base_on(&v298, 0u64.wrapping_add((v257 as u64)).wrapping_add((a0 as u64))), ix_on(v298, v388), 1);
							if ((v308 >= 8u32)) {
								v402 = (!0u64);
								v409 = v402;
								break 'b58;
							} else {
								v407 = 1u64.wrapping_shl(((v308.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
								v409 = v407;
								break 'b58;
							}
						}
						v411 = bsl_w(v298, and_r(v393, splat64(v409 as u64)), v219);
						v128 = v411;
						break 'b11;
					}
				} else {
					v128 = v219;
					break 'b11;
				}
			} else {
				v128 = splat64(v169 as u64);
				break 'b11;
			}
		} else {
			v128 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v105, v101, v128);
}

/// `parent_step`'s chunk of some lanes.
unsafe fn b0_parent_step_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v17: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v48: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: bool;
	let mut v38: u32;
	let mut v43: u32;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v58: u64;
	let mut v59: R<8>;
	let mut v60: bool;
	let mut v63: R<8>;
	let mut v64: R<16>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v70: R<16>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: bool;
	let mut v76: R<16>;
	let mut v91: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<16>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: bool;
	let mut v79: R<16>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v102: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<16>;
	let mut v108: R<16>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: R<16>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v119: R<16>;
	'b5: {
		v4 = k;
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v17 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v20 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v24 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v20 >= v24)) {
				return;
			} else {
				v29 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v34 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v29 >= v34)) {
					return;
				} else {
					v38 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v43 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v38 >= v43)) {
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
	v48 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v50 = cge_r(v48, splat(v17 as u32));
	v51 = and_r(v4, v50);
	v52 = bic_r(v4, v51);
	v53 = any(&v52);
	if v53 {
		'b16: {
			v56 = ceq_r(v48, splat(0u32 as u32));
			v57 = and_r(v52, v56);
			v58 = (4294967295u32 as u64);
			v59 = bic_r(v52, v57);
			v60 = any(&v59);
			if v60 {
				v63 = sub_r(v48, splat(1u32 as u32));
				v64 = b1_clif_f16_get(cx, fp.wrapping_add(8704), v59[0], v59[1], v59[2], v59[3], v59[4], v59[5], v59[6], v59[7], 0u32, v63[0], v63[1], v63[2], v63[3], v63[4], v63[5], v63[6], v63[7]);
				v67 = eq64(and_r(v64, splat64(1u64 as u64)), splat64(0u64 as u64));
				v68 = and_r(v59, v67);
				v70 = bsl_w(v68, cat_w(v63, R([vdupq_n_u32(0); 8])), splat64(v58 as u64));
				v71 = orr_r(v57, v68);
				v72 = bic_r(v59, v71);
				v73 = any(&v72);
				if v73 {
					v91 = lo::<8, 16>(shr64(v64, (2u64 as u32) % 64));
					v94 = cge_r(sub_r(v91, splat(1u32 as u32)), v48);
					v95 = and_r(v72, v94);
					v96 = bsl_w(v95, splat64(v58 as u64), v70);
					v97 = orr_r(v71, v95);
					v98 = bic_r(v72, v97);
					v99 = any(&v98);
					if v99 {
						v102 = sub_r(v48, v91);
						v105 = ne64(and_r(v64, splat64(2u64 as u64)), splat64(0u64 as u64));
						v106 = and_r(v98, v105);
						v107 = cat_w(v102, R([vdupq_n_u32(0); 8]));
						v108 = bsl_w(v106, v107, v96);
						v109 = orr_r(v97, v106);
						v110 = bic_r(v98, v109);
						v112 = ceq_r(v102, splat(0u32 as u32));
						v113 = and_r(v110, v112);
						v114 = bsl_w(v113, splat64(v58 as u64), v108);
						v115 = orr_r(v109, v113);
						v116 = bic_r(v110, v115);
						v119 = bsl_w(v116, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v107), v114);
						v76 = v119;
						break 'b16;
					} else {
						v76 = v96;
						break 'b16;
					}
				} else {
					v76 = v70;
					break 'b16;
				}
			} else {
				v76 = splat64(v58 as u64);
				break 'b16;
			}
		}
		v79 = add64(splat64(v7 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
		v83 = ne64(and_r(v76, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
		v84 = bic_r(v52, v83);
		v85 = lo::<8, 16>(v76);
		stj_u32(v52, bsl_r(v84, v85, orr_r(splat(2147483648u32 as u32), v85)), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `parent_step`'s chunk of every lane.
unsafe fn b0_parent_step_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v17: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v48: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: bool;
	let mut v38: u32;
	let mut v43: u32;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: u64;
	let mut v58: R<8>;
	let mut v59: bool;
	let mut v62: R<8>;
	let mut v63: R<16>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v69: R<16>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: bool;
	let mut v75: R<16>;
	let mut v90: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<16>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v78: R<16>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v101: R<8>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v106: R<16>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v118: R<16>;
	'b5: {
		v4 = R([vdupq_n_u32(u32::MAX); 8]);
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v17 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v20 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v24 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v20 >= v24)) {
				return;
			} else {
				v29 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v34 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v29 >= v34)) {
					return;
				} else {
					v38 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v43 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v38 >= v43)) {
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
	v48 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v50 = cge_r(v48, splat(v17 as u32));
	v51 = bic_r(v4, v50);
	v52 = any(&v51);
	if v52 {
		'b16: {
			v55 = ceq_r(v48, splat(0u32 as u32));
			v56 = and_r(v51, v55);
			v57 = (4294967295u32 as u64);
			v58 = bic_r(v51, v56);
			v59 = any(&v58);
			if v59 {
				v62 = sub_r(v48, splat(1u32 as u32));
				v63 = b1_clif_f16_get(cx, fp.wrapping_add(8704), v58[0], v58[1], v58[2], v58[3], v58[4], v58[5], v58[6], v58[7], 0u32, v62[0], v62[1], v62[2], v62[3], v62[4], v62[5], v62[6], v62[7]);
				v66 = eq64(and_r(v63, splat64(1u64 as u64)), splat64(0u64 as u64));
				v67 = and_r(v58, v66);
				v69 = bsl_w(v67, cat_w(v62, R([vdupq_n_u32(0); 8])), splat64(v57 as u64));
				v70 = orr_r(v56, v67);
				v71 = bic_r(v58, v70);
				v72 = any(&v71);
				if v72 {
					v90 = lo::<8, 16>(shr64(v63, (2u64 as u32) % 64));
					v93 = cge_r(sub_r(v90, splat(1u32 as u32)), v48);
					v94 = and_r(v71, v93);
					v95 = bsl_w(v94, splat64(v57 as u64), v69);
					v96 = orr_r(v70, v94);
					v97 = bic_r(v71, v96);
					v98 = any(&v97);
					if v98 {
						v101 = sub_r(v48, v90);
						v104 = ne64(and_r(v63, splat64(2u64 as u64)), splat64(0u64 as u64));
						v105 = and_r(v97, v104);
						v106 = cat_w(v101, R([vdupq_n_u32(0); 8]));
						v107 = bsl_w(v105, v106, v95);
						v108 = orr_r(v96, v105);
						v109 = bic_r(v97, v108);
						v111 = ceq_r(v101, splat(0u32 as u32));
						v112 = and_r(v109, v111);
						v113 = bsl_w(v112, splat64(v57 as u64), v107);
						v114 = orr_r(v108, v112);
						v115 = bic_r(v109, v114);
						v118 = bsl_w(v115, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v106), v113);
						v75 = v118;
						break 'b16;
					} else {
						v75 = v95;
						break 'b16;
					}
				} else {
					v75 = v69;
					break 'b16;
				}
			} else {
				v75 = splat64(v57 as u64);
				break 'b16;
			}
		}
		v78 = add64(splat64(v7 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
		v82 = ne64(and_r(v75, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
		v83 = bic_r(v51, v82);
		v84 = lo::<8, 16>(v75);
		stj_u32(v51, bsl_r(v83, v84, orr_r(splat(2147483648u32 as u32), v84)), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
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
pub unsafe fn parent_step_w32(argv: *const *const u8, l: &Launch) {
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
			b0_parent_step_f(cx);
		} else {
			b0_parent_step_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
