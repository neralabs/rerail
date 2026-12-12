//! `parent_back` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `parent_back`'s chunk of some lanes.
unsafe fn b0_parent_back_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v22: R<8>;
	let mut v28: u32;
	let mut v30: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v54: u32;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v73: u32;
	let mut v74: u64;
	let mut v77: u32;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v58: u32;
	let mut v63: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v86: R<8>;
	let mut v89: R<8>;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: bool;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: bool;
	let mut v113: R<8>;
	let mut v114: R<8>;
	let mut v115: bool;
	let mut v129: R<8>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v110: R<8>;
	let mut v133: u32;
	let mut v124: R<8>;
	let mut v139: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v144: R<8>;
	let mut v145: bool;
	let mut v147: u32;
	let mut v137: bool;
	let mut v156: R<8>;
	let mut v159: R<8>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: bool;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v169: bool;
	let mut v173: R<16>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: u64;
	let mut v178: R<8>;
	let mut v179: bool;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: u64;
	let mut v322: R<8>;
	let mut v323: bool;
	let mut v326: R<8>;
	let mut v182: R<8>;
	let mut v183: R<16>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v189: R<16>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: bool;
	let mut v227: R<8>;
	let mut v228: R<16>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v332: R<8>;
	let mut v333: R<16>;
	let mut v336: R<8>;
	let mut v337: R<8>;
	let mut v339: R<16>;
	let mut v340: R<8>;
	let mut v341: R<8>;
	let mut v342: bool;
	let mut v345: R<16>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v330: bool;
	let mut v196: R<8>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: R<16>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: bool;
	let mut v232: bool;
	let mut v361: R<8>;
	let mut v364: R<8>;
	let mut v365: R<8>;
	let mut v366: R<16>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: bool;
	let mut v349: R<8>;
	let mut v350: R<8>;
	let mut v351: R<8>;
	let mut v354: R<8>;
	let mut v358: R<8>;
	let mut v392: R<8>;
	let mut v395: R<16>;
	let mut v399: R<8>;
	let mut v207: R<8>;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: R<16>;
	let mut v213: R<16>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v220: R<8>;
	let mut v221: R<8>;
	let mut v224: R<16>;
	let mut v239: u64;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: bool;
	let mut v372: R<8>;
	let mut v375: R<8>;
	let mut v376: R<8>;
	let mut v377: R<16>;
	let mut v378: R<16>;
	let mut v379: R<8>;
	let mut v380: R<8>;
	let mut v382: R<8>;
	let mut v383: R<8>;
	let mut v384: R<16>;
	let mut v385: R<8>;
	let mut v386: R<8>;
	let mut v389: R<16>;
	let mut v403: R<8>;
	let mut v404: R<8>;
	let mut v405: R<8>;
	let mut v406: bool;
	let mut v247: u32;
	let mut v234: R<8>;
	let mut v237: R<8>;
	let mut v410: R<8>;
	let mut v411: u32;
	let mut v412: R<8>;
	let mut v251: R<8>;
	let mut v252: R<8>;
	let mut v255: R<8>;
	let mut v256: R<16>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v413: bool;
	let mut v259: R<8>;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v267: R<8>;
	let mut v268: bool;
	let mut v424: bool;
	let mut v415: R<8>;
	let mut v271: R<8>;
	let mut v272: R<16>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v278: R<16>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v281: bool;
	let mut v284: R<16>;
	let mut v428: R<8>;
	let mut v431: R<8>;
	let mut v434: R<8>;
	let mut v417: R<8>;
	let mut v420: R<8>;
	let mut v421: R<8>;
	let mut v422: bool;
	let mut v288: R<8>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: R<16>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v296: bool;
	let mut v285: R<16>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v437: bool;
	let mut v544: R<8>;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: u64;
	let mut v549: R<8>;
	let mut v550: bool;
	let mut v553: R<8>;
	let mut v299: R<8>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<16>;
	let mut v305: R<16>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v312: R<8>;
	let mut v313: R<8>;
	let mut v315: R<16>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v453: R<8>;
	let mut v454: R<8>;
	let mut v455: bool;
	let mut v559: R<8>;
	let mut v560: R<16>;
	let mut v563: R<8>;
	let mut v564: R<8>;
	let mut v566: R<16>;
	let mut v567: R<8>;
	let mut v568: R<8>;
	let mut v569: bool;
	let mut v604: R<8>;
	let mut v605: R<16>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v557: R<8>;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v465: R<8>;
	let mut v573: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v578: R<16>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v581: bool;
	let mut v609: bool;
	let mut v467: R<8>;
	let mut v468: R<8>;
	let mut v469: bool;
	let mut v584: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v589: R<16>;
	let mut v590: R<16>;
	let mut v591: R<8>;
	let mut v592: R<8>;
	let mut v594: R<8>;
	let mut v595: R<8>;
	let mut v596: R<16>;
	let mut v597: R<8>;
	let mut v598: R<8>;
	let mut v601: R<16>;
	let mut v616: u64;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v621: bool;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v474: u64;
	let mut v475: R<8>;
	let mut v476: bool;
	let mut v479: R<8>;
	let mut v624: u32;
	let mut v611: R<8>;
	let mut v614: R<8>;
	let mut v484: R<8>;
	let mut v485: R<16>;
	let mut v488: R<8>;
	let mut v489: R<8>;
	let mut v491: R<16>;
	let mut v492: R<8>;
	let mut v493: R<8>;
	let mut v494: bool;
	let mut v497: R<16>;
	let mut v480: R<8>;
	let mut v481: R<8>;
	let mut v482: bool;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v632: R<8>;
	let mut v633: R<16>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v509: R<8>;
	let mut v512: R<8>;
	let mut v513: R<8>;
	let mut v514: R<16>;
	let mut v515: R<8>;
	let mut v516: R<8>;
	let mut v517: bool;
	let mut v501: R<8>;
	let mut v502: R<8>;
	let mut v503: R<8>;
	let mut v506: R<8>;
	let mut v540: u32;
	let mut v636: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: bool;
	let mut v520: R<8>;
	let mut v523: R<8>;
	let mut v524: R<8>;
	let mut v525: R<16>;
	let mut v526: R<16>;
	let mut v527: R<8>;
	let mut v528: R<8>;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: R<16>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v537: R<16>;
	let mut v648: R<8>;
	let mut v649: R<16>;
	let mut v652: R<8>;
	let mut v653: R<8>;
	let mut v655: R<16>;
	let mut v656: R<8>;
	let mut v657: R<8>;
	let mut v658: bool;
	let mut v661: R<16>;
	let mut v665: R<8>;
	let mut v668: R<8>;
	let mut v669: R<8>;
	let mut v670: R<16>;
	let mut v671: R<8>;
	let mut v672: R<8>;
	let mut v673: bool;
	let mut v662: R<16>;
	let mut v676: R<8>;
	let mut v679: R<8>;
	let mut v680: R<8>;
	let mut v681: R<16>;
	let mut v682: R<16>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v686: R<8>;
	let mut v687: R<8>;
	let mut v688: R<16>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v692: R<16>;
	'b5: {
		v10 = k;
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as u64);
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v22 = R([vdupq_n_u32(0); 8]);
		v28 = 0u32;
		v30 = false;
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v17 != 0)) {
			v40 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v44 = (((v17.wrapping_add((((v18 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v40 >= v44)) {
				return;
			} else {
				v49 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v54 = (((v17.wrapping_add((((v18.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v49 >= v54)) {
					return;
				} else {
					v58 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v63 = (((v17.wrapping_add((((v18.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v58 >= v63)) {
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
	v68 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v69 = iota(cx.lid0);
	v70 = and_r(v69, splat(31u32 as u32));
	v73 = v37.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32);
	v74 = v15.wrapping_add(128u64);
	v77 = v73.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	(v79, v80) = (v10, v22);
	'l8: loop {
		'b13: {
			v81 = v74.wrapping_add(0u64);
			v82 = (if any(&v79) { AtomicU32::from_ptr((v81 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v82 < v77)) {
				v86 = { let b = bits(&v79); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v81 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
				v89 = v86;
				break 'b13;
			} else {
				v89 = splat(v77 as u32);
				break 'b13;
			}
		}
		'b17: {
			v91 = cge_r(v89, splat(v77 as u32));
			v92 = and_r(v79, v91);
			v93 = orr_r(v80, v92);
			v94 = bic_r(v79, v93);
			v95 = any(&v94);
			if v95 {
				v97 = mul_r(v89, splat(256u32 as u32));
				v98 = add_r(v97, splat(256u32 as u32));
				v100 = clt_r(v98, splat(v73 as u32));
				v101 = bic_r(v94, v100);
				v102 = bsl_r(v101, splat(v73 as u32), v98);
				(v105, v106) = (v94, v97);
				'l16: loop {
					'b24: {
						v107 = any(&v105);
						if v107 {
							v113 = clt_r(v106, v102);
							v114 = and_r(v105, v113);
							v115 = any(&v114);
							if v115 {
								{ let i = words8(v106); stj_u32(v114, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v115 {
									v124 = add_r(v106, splat(1u32 as u32));
									(v105, v106) = (v114, v124);
									continue 'l16;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					{ let b = bits(&v94); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
					break 'b17;
				}
			} else {
				break 'b17;
			}
		}
		if v95 {
			(v79, v80) = (v94, v93);
			continue 'l8;
		} else {
			(v129, v130, v131) = (v22, 0u32, v30);
			'l25: loop {
				'b30: {
					v133 = (if true { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v133 >= v77)) {
						v139 = orr_r(v129, v10);
						(v142, v143) = (v139, true);
						break 'b30;
					} else {
						(v142, v143) = (v129, v131);
						break 'b30;
					}
				}
				'b35: {
					v144 = bic_r(v10, v142);
					v145 = any(&v144);
					if v145 {
						v147 = v130.wrapping_add(1u32);
						if v145 {
							if ((v147 < 65536u32)) {
								(v129, v130, v131) = (v142, v147, v143);
								continue 'l25;
							} else {
								break 'b35;
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				'b40: {
					v137 = (!(if any(&v144) { false } else { v143 }));
					if v137 {
						{ let b = bits(&v10); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v159 = sub_r(v68, v69);
				if v137 {
					v162 = clt_r(v68, splat(v37 as u32));
					v163 = and_r(v10, v162);
					v164 = any(&v163);
					if v164 {
						'b54: {
							v173 = add64(splat64(v13 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v175 = ceq_r(v68, splat(0u32 as u32));
							v176 = and_r(v163, v175);
							v177 = (4294967295u32 as u64);
							v178 = bic_r(v163, v176);
							v179 = any(&v178);
							if v179 {
								v182 = sub_r(v68, splat(1u32 as u32));
								v183 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v178[0], v178[1], v178[2], v178[3], v178[4], v178[5], v178[6], v178[7], 0u32, v182[0], v182[1], v182[2], v182[3], v182[4], v182[5], v182[6], v182[7]);
								v186 = eq64(and_r(v183, splat64(1u64 as u64)), splat64(0u64 as u64));
								v187 = and_r(v178, v186);
								v189 = bsl_w(v187, cat_w(v182, R([vdupq_n_u32(0); 8])), splat64(v177 as u64));
								v190 = orr_r(v176, v187);
								v191 = bic_r(v178, v190);
								v192 = any(&v191);
								if v192 {
									v196 = lo::<8, 16>(shr64(v183, (2u64 as u32) % 64));
									v199 = cge_r(sub_r(v196, splat(1u32 as u32)), v68);
									v200 = and_r(v191, v199);
									v201 = bsl_w(v200, splat64(v177 as u64), v189);
									v202 = orr_r(v190, v200);
									v203 = bic_r(v191, v202);
									v204 = any(&v203);
									if v204 {
										v207 = sub_r(v68, v196);
										v210 = ne64(and_r(v183, splat64(2u64 as u64)), splat64(0u64 as u64));
										v211 = and_r(v203, v210);
										v212 = cat_w(v207, R([vdupq_n_u32(0); 8]));
										v213 = bsl_w(v211, v212, v201);
										v214 = orr_r(v202, v211);
										v215 = bic_r(v203, v214);
										v217 = ceq_r(v207, splat(0u32 as u32));
										v218 = and_r(v215, v217);
										v219 = bsl_w(v218, splat64(v177 as u64), v213);
										v220 = orr_r(v214, v218);
										v221 = bic_r(v215, v220);
										v224 = bsl_w(v221, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v212), v219);
										(v227, v228, v229, v230, v231) = (v163, v224, splat(0u32 as u32), splat(v28 as u32), v22);
										break 'b54;
									} else {
										(v227, v228, v229, v230, v231) = (v163, v201, splat(0u32 as u32), splat(v28 as u32), v22);
										break 'b54;
									}
								} else {
									(v227, v228, v229, v230, v231) = (v163, v189, splat(0u32 as u32), splat(v28 as u32), v22);
									break 'b54;
								}
							} else {
								(v227, v228, v229, v230, v231) = (v163, splat64(v177 as u64), splat(0u32 as u32), splat(v28 as u32), v22);
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v232 = any(&v227);
								if v232 {
									v239 = 1u64.wrapping_shl(32u64 as u32);
									v242 = ne64(and_r(v228, splat64(v239 as u64)), splat64(0u64 as u64));
									v243 = and_r(v227, v242);
									v244 = any(&v243);
									if v244 {
										'b75: {
											v247 = (words8(v229)[first(&v243) & 31] as u32);
											if ((v247 >= 8u32)) {
												v251 = bsl_r(v243, splat(4294967295u32 as u32), v230);
												v252 = orr_r(v231, v243);
												(v255, v256, v257, v258) = (v252, v228, v229, v251);
												break 'b75;
											} else {
												if v244 {
													'b87: {
														v262 = bsl_r(v243, add_r(v229, splat(1u32 as u32)), v229);
														v263 = lo::<8, 16>(v228);
														v265 = ceq_r(v263, splat(0u32 as u32));
														v266 = and_r(v243, v265);
														v267 = bic_r(v243, v266);
														v268 = any(&v267);
														if v268 {
															v271 = sub_r(v263, splat(1u32 as u32));
															v272 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v267[0], v267[1], v267[2], v267[3], v267[4], v267[5], v267[6], v267[7], 0u32, v271[0], v271[1], v271[2], v271[3], v271[4], v271[5], v271[6], v271[7]);
															v275 = eq64(and_r(v272, splat64(1u64 as u64)), splat64(0u64 as u64));
															v276 = and_r(v267, v275);
															v278 = bsl_w(v276, cat_w(v271, R([vdupq_n_u32(0); 8])), splat64(v177 as u64));
															v279 = orr_r(v266, v276);
															v280 = bic_r(v267, v279);
															v281 = any(&v280);
															if v281 {
																v288 = lo::<8, 16>(shr64(v272, (2u64 as u32) % 64));
																v291 = cge_r(sub_r(v288, splat(1u32 as u32)), v263);
																v292 = and_r(v280, v291);
																v293 = bsl_w(v292, splat64(v177 as u64), v278);
																v294 = orr_r(v279, v292);
																v295 = bic_r(v280, v294);
																v296 = any(&v295);
																if v296 {
																	v299 = sub_r(v263, v288);
																	v302 = ne64(and_r(v272, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v303 = and_r(v295, v302);
																	v304 = cat_w(v299, R([vdupq_n_u32(0); 8]));
																	v305 = bsl_w(v303, v304, v293);
																	v306 = orr_r(v294, v303);
																	v307 = bic_r(v295, v306);
																	v309 = ceq_r(v299, splat(0u32 as u32));
																	v310 = and_r(v307, v309);
																	v311 = bsl_w(v310, splat64(v177 as u64), v305);
																	v312 = orr_r(v306, v310);
																	v313 = bic_r(v307, v312);
																	v315 = bsl_w(v313, orr_r(splat64(v239 as u64), v304), v311);
																	v284 = v315;
																	break 'b87;
																} else {
																	v284 = v293;
																	break 'b87;
																}
															} else {
																v284 = v278;
																break 'b87;
															}
														} else {
															v284 = splat64(v177 as u64);
															break 'b87;
														}
													}
													v285 = bsl_w(v243, v284, v228);
													(v255, v256, v257, v258) = (v231, v285, v262, v230);
													break 'b75;
												} else {
													(v255, v256, v257, v258) = (v231, v228, v229, v230);
													break 'b75;
												}
											}
										}
										v259 = bic_r(v243, v255);
										(v227, v228, v229, v230, v231) = (v259, v256, v257, v258, v255);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							v234 = bic_r(v163, v231);
							{ let mut b = bits(&v163); if b != 0 { let _ix = words8(v68); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(bsl_r(v234, (lo::<8, 16>(v228)), v230));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v167 = clt_r(v68, splat(v37 as u32));
						v168 = and_r(v10, v167);
						v169 = any(&v168);
						if v169 {
							'b57: {
								v319 = ceq_r(v68, splat(0u32 as u32));
								v320 = and_r(v168, v319);
								v321 = (4294967295u32 as u64);
								v322 = bic_r(v168, v320);
								v323 = any(&v322);
								if v323 {
									v332 = sub_r(v68, splat(1u32 as u32));
									v333 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v322[0], v322[1], v322[2], v322[3], v322[4], v322[5], v322[6], v322[7], 0u32, v332[0], v332[1], v332[2], v332[3], v332[4], v332[5], v332[6], v332[7]);
									v336 = eq64(and_r(v333, splat64(1u64 as u64)), splat64(0u64 as u64));
									v337 = and_r(v322, v336);
									v339 = bsl_w(v337, cat_w(v332, R([vdupq_n_u32(0); 8])), splat64(v321 as u64));
									v340 = orr_r(v320, v337);
									v341 = bic_r(v322, v340);
									v342 = any(&v341);
									if v342 {
										v361 = lo::<8, 16>(shr64(v333, (2u64 as u32) % 64));
										v364 = cge_r(sub_r(v361, splat(1u32 as u32)), v68);
										v365 = and_r(v341, v364);
										v366 = bsl_w(v365, splat64(v321 as u64), v339);
										v367 = orr_r(v340, v365);
										v368 = bic_r(v341, v367);
										v369 = any(&v368);
										if v369 {
											v372 = sub_r(v68, v361);
											v375 = ne64(and_r(v333, splat64(2u64 as u64)), splat64(0u64 as u64));
											v376 = and_r(v368, v375);
											v377 = cat_w(v372, R([vdupq_n_u32(0); 8]));
											v378 = bsl_w(v376, v377, v366);
											v379 = orr_r(v367, v376);
											v380 = bic_r(v368, v379);
											v382 = ceq_r(v372, splat(0u32 as u32));
											v383 = and_r(v380, v382);
											v384 = bsl_w(v383, splat64(v321 as u64), v378);
											v385 = orr_r(v379, v383);
											v386 = bic_r(v380, v385);
											v389 = bsl_w(v386, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v377), v384);
											v345 = v389;
											break 'b57;
										} else {
											v345 = v366;
											break 'b57;
										}
									} else {
										v345 = v339;
										break 'b57;
									}
								} else {
									v345 = splat64(v321 as u64);
									break 'b57;
								}
							}
							v349 = ne64(and_r(v345, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v350 = bic_r(v168, v349);
							v351 = lo::<8, 16>(v345);
							v354 = bsl_r(v168, bsl_r(v350, v351, orr_r(splat(2147483648u32 as u32), v351)), splat(4294967295u32 as u32));
							{ let mut b = bits(&v168); if b != 0 { let _ix = words8(v68); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(v354);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v326 = v354;
							break 'b51;
						} else {
							v326 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v328 = ceq_r(v70, splat(31u32 as u32));
						v329 = and_r(v10, v328);
						v330 = any(&v329);
						if v330 {
							v392 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v68.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
							v395 = add64(splat64(v14 as u64), mul64(cat_w(v392, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let mut b = bits(&v329); if b != 0 { let _ix = words8(v392); let _ab: u64 = 0u64.wrapping_add((v14 as u64)); let xs = words8(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v68.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v403 = cge_r(v68, splat(v37 as u32));
					v404 = and_r(v10, v403);
					v405 = bic_r(v10, v404);
					v406 = any(&v405);
					if v406 {
						(v410, v411, v412) = (v405, 0u32, v326);
						'l74: loop {
							'b84: {
								v413 = any(&v410);
								if v413 {
									'b88: {
										v424 = (v411 < 7u32);
										if v424 {
											v428 = cne_r(and_r(v412, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v431 = bsl_r(v410, and_r(v428, clt_r(v412, splat(4294967294u32 as u32))), splat(if v424 { u32::MAX } else { 0 }));
											v434 = v431;
											break 'b88;
										} else {
											v434 = splat(if v424 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									v435 = v434;
									v436 = and_r(v410, v435);
									v437 = any(&v436);
									if v437 {
										'b103: {
											v440 = and_r(v412, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v441 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v440.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v445 = { let mut b = bits(&v436); let mut o = [0; 32]; if b != 0 { let _ix = words8(v441); let _ab: u64 = 0u64.wrapping_add((v14 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v446 = cge_r(v440, v159);
											v453 = orr_r(v446, cne_r(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v445.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v440.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)));
											v454 = and_r(v436, v453);
											v455 = any(&v454);
											if v455 {
												v461 = { let mut b = bits(&v454); let mut o = [0; 32]; if b != 0 { let _ix = words8(v440); let _ab: u64 = 0u64.wrapping_add((v13 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v462 = bsl_r(v454, v461, splat(4294967294u32 as u32));
												v465 = v462;
												break 'b103;
											} else {
												v465 = splat(4294967294u32 as u32);
												break 'b103;
											}
										}
										'b115: {
											v467 = ceq_r(v465, splat(4294967294u32 as u32));
											v468 = and_r(v436, v467);
											v469 = any(&v468);
											if v469 {
												'b120: {
													v472 = ceq_r(v440, splat(0u32 as u32));
													v473 = and_r(v468, v472);
													v474 = (4294967295u32 as u64);
													v475 = bic_r(v468, v473);
													v476 = any(&v475);
													if v476 {
														v484 = sub_r(v440, splat(1u32 as u32));
														v485 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v475[0], v475[1], v475[2], v475[3], v475[4], v475[5], v475[6], v475[7], 0u32, v484[0], v484[1], v484[2], v484[3], v484[4], v484[5], v484[6], v484[7]);
														v488 = eq64(and_r(v485, splat64(1u64 as u64)), splat64(0u64 as u64));
														v489 = and_r(v475, v488);
														v491 = bsl_w(v489, cat_w(v484, R([vdupq_n_u32(0); 8])), splat64(v474 as u64));
														v492 = orr_r(v473, v489);
														v493 = bic_r(v475, v492);
														v494 = any(&v493);
														if v494 {
															v509 = lo::<8, 16>(shr64(v485, (2u64 as u32) % 64));
															v512 = cge_r(sub_r(v509, splat(1u32 as u32)), v440);
															v513 = and_r(v493, v512);
															v514 = bsl_w(v513, splat64(v474 as u64), v491);
															v515 = orr_r(v492, v513);
															v516 = bic_r(v493, v515);
															v517 = any(&v516);
															if v517 {
																v520 = sub_r(v440, v509);
																v523 = ne64(and_r(v485, splat64(2u64 as u64)), splat64(0u64 as u64));
																v524 = and_r(v516, v523);
																v525 = cat_w(v520, R([vdupq_n_u32(0); 8]));
																v526 = bsl_w(v524, v525, v514);
																v527 = orr_r(v515, v524);
																v528 = bic_r(v516, v527);
																v530 = ceq_r(v520, splat(0u32 as u32));
																v531 = and_r(v528, v530);
																v532 = bsl_w(v531, splat64(v474 as u64), v526);
																v533 = orr_r(v527, v531);
																v534 = bic_r(v528, v533);
																v537 = bsl_w(v534, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v525), v532);
																v497 = v537;
																break 'b120;
															} else {
																v497 = v514;
																break 'b120;
															}
														} else {
															v497 = v491;
															break 'b120;
														}
													} else {
														v497 = splat64(v474 as u64);
														break 'b120;
													}
												}
												v501 = ne64(and_r(v497, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v502 = bic_r(v468, v501);
												v503 = lo::<8, 16>(v497);
												v506 = bsl_r(v468, bsl_r(v502, v503, orr_r(splat(2147483648u32 as u32), v503)), v465);
												v479 = v506;
												break 'b115;
											} else {
												v479 = v465;
												break 'b115;
											}
										}
										v480 = bsl_r(v436, v479, v412);
										v481 = bic_r(v436, v404);
										v482 = any(&v481);
										if v482 {
											v540 = v411.wrapping_add(1u32);
											(v410, v411, v412) = (v481, v540, v480);
											continue 'l74;
										} else {
											v415 = v480;
											break 'b84;
										}
									} else {
										v415 = v412;
										break 'b84;
									}
								} else {
									v415 = v412;
									break 'b84;
								}
							}
							'b97: {
								v417 = cne_r(and_r(v415, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v420 = and_r(v417, clt_r(v415, splat(4294967294u32 as u32)));
								v421 = and_r(v405, v420);
								v422 = any(&v421);
								if v422 {
									'b102: {
										v544 = and_r(v415, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v546 = ceq_r(v544, splat(0u32 as u32));
										v547 = and_r(v421, v546);
										v548 = (4294967295u32 as u64);
										v549 = bic_r(v421, v547);
										v550 = any(&v549);
										if v550 {
											v559 = sub_r(v544, splat(1u32 as u32));
											v560 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v549[0], v549[1], v549[2], v549[3], v549[4], v549[5], v549[6], v549[7], 0u32, v559[0], v559[1], v559[2], v559[3], v559[4], v559[5], v559[6], v559[7]);
											v563 = eq64(and_r(v560, splat64(1u64 as u64)), splat64(0u64 as u64));
											v564 = and_r(v549, v563);
											v566 = bsl_w(v564, cat_w(v559, R([vdupq_n_u32(0); 8])), splat64(v548 as u64));
											v567 = orr_r(v547, v564);
											v568 = bic_r(v549, v567);
											v569 = any(&v568);
											if v569 {
												v573 = lo::<8, 16>(shr64(v560, (2u64 as u32) % 64));
												v576 = cge_r(sub_r(v573, splat(1u32 as u32)), v544);
												v577 = and_r(v568, v576);
												v578 = bsl_w(v577, splat64(v548 as u64), v566);
												v579 = orr_r(v567, v577);
												v580 = bic_r(v568, v579);
												v581 = any(&v580);
												if v581 {
													v584 = sub_r(v544, v573);
													v587 = ne64(and_r(v560, splat64(2u64 as u64)), splat64(0u64 as u64));
													v588 = and_r(v580, v587);
													v589 = cat_w(v584, R([vdupq_n_u32(0); 8]));
													v590 = bsl_w(v588, v589, v578);
													v591 = orr_r(v579, v588);
													v592 = bic_r(v580, v591);
													v594 = ceq_r(v584, splat(0u32 as u32));
													v595 = and_r(v592, v594);
													v596 = bsl_w(v595, splat64(v548 as u64), v590);
													v597 = orr_r(v591, v595);
													v598 = bic_r(v592, v597);
													v601 = bsl_w(v598, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v589), v596);
													(v604, v605, v606, v607, v608) = (v421, v601, splat(0u32 as u32), splat(v28 as u32), v22);
													break 'b102;
												} else {
													(v604, v605, v606, v607, v608) = (v421, v578, splat(0u32 as u32), splat(v28 as u32), v22);
													break 'b102;
												}
											} else {
												(v604, v605, v606, v607, v608) = (v421, v566, splat(0u32 as u32), splat(v28 as u32), v22);
												break 'b102;
											}
										} else {
											(v604, v605, v606, v607, v608) = (v421, splat64(v548 as u64), splat(0u32 as u32), splat(v28 as u32), v22);
											break 'b102;
										}
									}
									'l102: loop {
										'b112: {
											v609 = any(&v604);
											if v609 {
												v616 = 1u64.wrapping_shl(32u64 as u32);
												v619 = ne64(and_r(v605, splat64(v616 as u64)), splat64(0u64 as u64));
												v620 = and_r(v604, v619);
												v621 = any(&v620);
												if v621 {
													'b123: {
														v624 = (words8(v606)[first(&v620) & 31] as u32);
														if ((v624 >= 8u32)) {
															v628 = bsl_r(v620, splat(4294967295u32 as u32), v607);
															v629 = orr_r(v608, v620);
															(v632, v633, v634, v635) = (v629, v605, v606, v628);
															break 'b123;
														} else {
															if v621 {
																'b132: {
																	v639 = bsl_r(v620, add_r(v606, splat(1u32 as u32)), v606);
																	v640 = lo::<8, 16>(v605);
																	v642 = ceq_r(v640, splat(0u32 as u32));
																	v643 = and_r(v620, v642);
																	v644 = bic_r(v620, v643);
																	v645 = any(&v644);
																	if v645 {
																		v648 = sub_r(v640, splat(1u32 as u32));
																		v649 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v644[0], v644[1], v644[2], v644[3], v644[4], v644[5], v644[6], v644[7], 0u32, v648[0], v648[1], v648[2], v648[3], v648[4], v648[5], v648[6], v648[7]);
																		v652 = eq64(and_r(v649, splat64(1u64 as u64)), splat64(0u64 as u64));
																		v653 = and_r(v644, v652);
																		v655 = bsl_w(v653, cat_w(v648, R([vdupq_n_u32(0); 8])), splat64(v548 as u64));
																		v656 = orr_r(v643, v653);
																		v657 = bic_r(v644, v656);
																		v658 = any(&v657);
																		if v658 {
																			v665 = lo::<8, 16>(shr64(v649, (2u64 as u32) % 64));
																			v668 = cge_r(sub_r(v665, splat(1u32 as u32)), v640);
																			v669 = and_r(v657, v668);
																			v670 = bsl_w(v669, splat64(v548 as u64), v655);
																			v671 = orr_r(v656, v669);
																			v672 = bic_r(v657, v671);
																			v673 = any(&v672);
																			if v673 {
																				v676 = sub_r(v640, v665);
																				v679 = ne64(and_r(v649, splat64(2u64 as u64)), splat64(0u64 as u64));
																				v680 = and_r(v672, v679);
																				v681 = cat_w(v676, R([vdupq_n_u32(0); 8]));
																				v682 = bsl_w(v680, v681, v670);
																				v683 = orr_r(v671, v680);
																				v684 = bic_r(v672, v683);
																				v686 = ceq_r(v676, splat(0u32 as u32));
																				v687 = and_r(v684, v686);
																				v688 = bsl_w(v687, splat64(v548 as u64), v682);
																				v689 = orr_r(v683, v687);
																				v690 = bic_r(v684, v689);
																				v692 = bsl_w(v690, orr_r(splat64(v616 as u64), v681), v688);
																				v661 = v692;
																				break 'b132;
																			} else {
																				v661 = v670;
																				break 'b132;
																			}
																		} else {
																			v661 = v655;
																			break 'b132;
																		}
																	} else {
																		v661 = splat64(v548 as u64);
																		break 'b132;
																	}
																}
																v662 = bsl_w(v620, v661, v605);
																(v632, v633, v634, v635) = (v608, v662, v639, v607);
																break 'b123;
															} else {
																(v632, v633, v634, v635) = (v608, v605, v606, v607);
																break 'b123;
															}
														}
													}
													v636 = bic_r(v620, v632);
													(v604, v605, v606, v607, v608) = (v636, v633, v634, v635, v632);
													continue 'l102;
												} else {
													break 'b112;
												}
											} else {
												break 'b112;
											}
										}
										v611 = bic_r(v421, v608);
										v614 = bsl_r(v421, bsl_r(v611, (lo::<8, 16>(v605)), v607), v415);
										v553 = v614;
										break 'b97;
									}
								} else {
									v553 = v415;
									break 'b97;
								}
							}
							{ let mut b = bits(&v405); if b != 0 { let _ix = words8(v68); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(v553);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `parent_back`'s chunk of every lane.
unsafe fn b0_parent_back_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<8>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v22: R<8>;
	let mut v28: u32;
	let mut v30: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v54: u32;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v73: u32;
	let mut v74: u64;
	let mut v77: u32;
	let mut v79: R<8>;
	let mut v80: R<8>;
	let mut v58: u32;
	let mut v63: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v86: R<8>;
	let mut v89: R<8>;
	let mut v91: R<8>;
	let mut v92: R<8>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: bool;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: bool;
	let mut v113: R<8>;
	let mut v114: R<8>;
	let mut v115: bool;
	let mut v129: R<8>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v110: R<8>;
	let mut v133: u32;
	let mut v124: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
	let mut v143: R<8>;
	let mut v144: bool;
	let mut v146: u32;
	let mut v137: bool;
	let mut v155: R<8>;
	let mut v158: R<8>;
	let mut v161: R<8>;
	let mut v162: bool;
	let mut v165: R<8>;
	let mut v166: bool;
	let mut v170: R<16>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v174: u64;
	let mut v175: R<8>;
	let mut v176: bool;
	let mut v316: R<8>;
	let mut v317: R<8>;
	let mut v318: u64;
	let mut v319: R<8>;
	let mut v320: bool;
	let mut v323: R<8>;
	let mut v179: R<8>;
	let mut v180: R<16>;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v186: R<16>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: bool;
	let mut v224: R<8>;
	let mut v225: R<16>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v328: R<8>;
	let mut v329: R<16>;
	let mut v332: R<8>;
	let mut v333: R<8>;
	let mut v335: R<16>;
	let mut v336: R<8>;
	let mut v337: R<8>;
	let mut v338: bool;
	let mut v341: R<16>;
	let mut v325: R<8>;
	let mut v326: bool;
	let mut v193: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: R<16>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: bool;
	let mut v229: bool;
	let mut v357: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v362: R<16>;
	let mut v363: R<8>;
	let mut v364: R<8>;
	let mut v365: bool;
	let mut v345: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v350: R<8>;
	let mut v354: R<8>;
	let mut v388: R<8>;
	let mut v391: R<16>;
	let mut v395: R<8>;
	let mut v204: R<8>;
	let mut v207: R<8>;
	let mut v208: R<8>;
	let mut v209: R<16>;
	let mut v210: R<16>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<16>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v221: R<16>;
	let mut v236: u64;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: bool;
	let mut v368: R<8>;
	let mut v371: R<8>;
	let mut v372: R<8>;
	let mut v373: R<16>;
	let mut v374: R<16>;
	let mut v375: R<8>;
	let mut v376: R<8>;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: R<16>;
	let mut v381: R<8>;
	let mut v382: R<8>;
	let mut v385: R<16>;
	let mut v399: R<8>;
	let mut v400: R<8>;
	let mut v401: bool;
	let mut v244: u32;
	let mut v231: R<8>;
	let mut v234: R<8>;
	let mut v405: R<8>;
	let mut v406: u32;
	let mut v407: R<8>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v252: R<8>;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v408: bool;
	let mut v256: R<8>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v419: bool;
	let mut v410: R<8>;
	let mut v268: R<8>;
	let mut v269: R<16>;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v275: R<16>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: bool;
	let mut v281: R<16>;
	let mut v423: R<8>;
	let mut v426: R<8>;
	let mut v429: R<8>;
	let mut v412: R<8>;
	let mut v415: R<8>;
	let mut v416: R<8>;
	let mut v417: bool;
	let mut v285: R<8>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v290: R<16>;
	let mut v291: R<8>;
	let mut v292: R<8>;
	let mut v293: bool;
	let mut v282: R<16>;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: bool;
	let mut v539: R<8>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: u64;
	let mut v544: R<8>;
	let mut v545: bool;
	let mut v548: R<8>;
	let mut v296: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<16>;
	let mut v302: R<16>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v306: R<8>;
	let mut v307: R<8>;
	let mut v308: R<16>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v312: R<16>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: bool;
	let mut v554: R<8>;
	let mut v555: R<16>;
	let mut v558: R<8>;
	let mut v559: R<8>;
	let mut v561: R<16>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v564: bool;
	let mut v599: R<8>;
	let mut v600: R<16>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v552: R<8>;
	let mut v456: R<8>;
	let mut v457: R<8>;
	let mut v460: R<8>;
	let mut v568: R<8>;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v573: R<16>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: bool;
	let mut v604: bool;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: bool;
	let mut v579: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<16>;
	let mut v585: R<16>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v589: R<8>;
	let mut v590: R<8>;
	let mut v591: R<16>;
	let mut v592: R<8>;
	let mut v593: R<8>;
	let mut v596: R<16>;
	let mut v611: u64;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: bool;
	let mut v467: R<8>;
	let mut v468: R<8>;
	let mut v469: u64;
	let mut v470: R<8>;
	let mut v471: bool;
	let mut v474: R<8>;
	let mut v619: u32;
	let mut v606: R<8>;
	let mut v609: R<8>;
	let mut v479: R<8>;
	let mut v480: R<16>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v486: R<16>;
	let mut v487: R<8>;
	let mut v488: R<8>;
	let mut v489: bool;
	let mut v492: R<16>;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v477: bool;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v627: R<8>;
	let mut v628: R<16>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v504: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v509: R<16>;
	let mut v510: R<8>;
	let mut v511: R<8>;
	let mut v512: bool;
	let mut v496: R<8>;
	let mut v497: R<8>;
	let mut v498: R<8>;
	let mut v501: R<8>;
	let mut v535: u32;
	let mut v631: R<8>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: bool;
	let mut v515: R<8>;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v520: R<16>;
	let mut v521: R<16>;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v525: R<8>;
	let mut v526: R<8>;
	let mut v527: R<16>;
	let mut v528: R<8>;
	let mut v529: R<8>;
	let mut v532: R<16>;
	let mut v643: R<8>;
	let mut v644: R<16>;
	let mut v647: R<8>;
	let mut v648: R<8>;
	let mut v650: R<16>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v653: bool;
	let mut v656: R<16>;
	let mut v660: R<8>;
	let mut v663: R<8>;
	let mut v664: R<8>;
	let mut v665: R<16>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v668: bool;
	let mut v657: R<16>;
	let mut v671: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v676: R<16>;
	let mut v677: R<16>;
	let mut v678: R<8>;
	let mut v679: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: R<16>;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v687: R<16>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 8]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as u64);
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v22 = R([vdupq_n_u32(0); 8]);
		v28 = 0u32;
		v30 = false;
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v17 != 0)) {
			v40 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v44 = (((v17.wrapping_add((((v18 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v40 >= v44)) {
				return;
			} else {
				v49 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v54 = (((v17.wrapping_add((((v18.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v49 >= v54)) {
					return;
				} else {
					v58 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v63 = (((v17.wrapping_add((((v18.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v58 >= v63)) {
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
	v68 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v69 = iota(cx.lid0);
	v70 = and_r(v69, splat(31u32 as u32));
	v73 = v37.wrapping_add(1023u32).checked_div(1024u32).unwrap_or(0).wrapping_add(1u32);
	v74 = v15.wrapping_add(128u64);
	v77 = v73.wrapping_add(256u32).wrapping_sub(1u32).checked_div(256u32).unwrap_or(0);
	(v79, v80) = (v10, v22);
	'l8: loop {
		'b13: {
			v81 = v74.wrapping_add(0u64);
			v82 = (if any(&v79) { AtomicU32::from_ptr((v81 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v82 < v77)) {
				v86 = { let b = bits(&v79); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v81 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
				v89 = v86;
				break 'b13;
			} else {
				v89 = splat(v77 as u32);
				break 'b13;
			}
		}
		'b17: {
			v91 = cge_r(v89, splat(v77 as u32));
			v92 = and_r(v79, v91);
			v93 = orr_r(v80, v92);
			v94 = bic_r(v79, v93);
			v95 = any(&v94);
			if v95 {
				v97 = mul_r(v89, splat(256u32 as u32));
				v98 = add_r(v97, splat(256u32 as u32));
				v100 = clt_r(v98, splat(v73 as u32));
				v101 = bic_r(v94, v100);
				v102 = bsl_r(v101, splat(v73 as u32), v98);
				(v105, v106) = (v94, v97);
				'l16: loop {
					'b24: {
						v107 = any(&v105);
						if v107 {
							v113 = clt_r(v106, v102);
							v114 = and_r(v105, v113);
							v115 = any(&v114);
							if v115 {
								{ let i = words8(v106); stj_u32(v114, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v115 {
									v124 = add_r(v106, splat(1u32 as u32));
									(v105, v106) = (v114, v124);
									continue 'l16;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					{ let b = bits(&v94); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
					break 'b17;
				}
			} else {
				break 'b17;
			}
		}
		if v95 {
			(v79, v80) = (v94, v93);
			continue 'l8;
		} else {
			(v129, v130, v131) = (v22, 0u32, v30);
			'l25: loop {
				'b30: {
					v133 = (if true { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v133 >= v77)) {
						(v141, v142) = (v10, true);
						break 'b30;
					} else {
						(v141, v142) = (v129, v131);
						break 'b30;
					}
				}
				'b35: {
					v143 = bic_r(v10, v141);
					v144 = any(&v143);
					if v144 {
						v146 = v130.wrapping_add(1u32);
						if v144 {
							if ((v146 < 65536u32)) {
								(v129, v130, v131) = (v141, v146, v142);
								continue 'l25;
							} else {
								break 'b35;
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				'b40: {
					v137 = (!(if any(&v143) { false } else { v142 }));
					if v137 {
						{ let b = bits(&v10); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v158 = sub_r(v68, v69);
				if v137 {
					v161 = clt_r(v68, splat(v37 as u32));
					v162 = any(&v161);
					if v162 {
						'b54: {
							v170 = add64(splat64(v13 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v172 = ceq_r(v68, splat(0u32 as u32));
							v173 = and_r(v161, v172);
							v174 = (4294967295u32 as u64);
							v175 = bic_r(v161, v173);
							v176 = any(&v175);
							if v176 {
								v179 = sub_r(v68, splat(1u32 as u32));
								v180 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v175[0], v175[1], v175[2], v175[3], v175[4], v175[5], v175[6], v175[7], 0u32, v179[0], v179[1], v179[2], v179[3], v179[4], v179[5], v179[6], v179[7]);
								v183 = eq64(and_r(v180, splat64(1u64 as u64)), splat64(0u64 as u64));
								v184 = and_r(v175, v183);
								v186 = bsl_w(v184, cat_w(v179, R([vdupq_n_u32(0); 8])), splat64(v174 as u64));
								v187 = orr_r(v173, v184);
								v188 = bic_r(v175, v187);
								v189 = any(&v188);
								if v189 {
									v193 = lo::<8, 16>(shr64(v180, (2u64 as u32) % 64));
									v196 = cge_r(sub_r(v193, splat(1u32 as u32)), v68);
									v197 = and_r(v188, v196);
									v198 = bsl_w(v197, splat64(v174 as u64), v186);
									v199 = orr_r(v187, v197);
									v200 = bic_r(v188, v199);
									v201 = any(&v200);
									if v201 {
										v204 = sub_r(v68, v193);
										v207 = ne64(and_r(v180, splat64(2u64 as u64)), splat64(0u64 as u64));
										v208 = and_r(v200, v207);
										v209 = cat_w(v204, R([vdupq_n_u32(0); 8]));
										v210 = bsl_w(v208, v209, v198);
										v211 = orr_r(v199, v208);
										v212 = bic_r(v200, v211);
										v214 = ceq_r(v204, splat(0u32 as u32));
										v215 = and_r(v212, v214);
										v216 = bsl_w(v215, splat64(v174 as u64), v210);
										v217 = orr_r(v211, v215);
										v218 = bic_r(v212, v217);
										v221 = bsl_w(v218, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v209), v216);
										(v224, v225, v226, v227, v228) = (v161, v221, splat(0u32 as u32), splat(v28 as u32), v22);
										break 'b54;
									} else {
										(v224, v225, v226, v227, v228) = (v161, v198, splat(0u32 as u32), splat(v28 as u32), v22);
										break 'b54;
									}
								} else {
									(v224, v225, v226, v227, v228) = (v161, v186, splat(0u32 as u32), splat(v28 as u32), v22);
									break 'b54;
								}
							} else {
								(v224, v225, v226, v227, v228) = (v161, splat64(v174 as u64), splat(0u32 as u32), splat(v28 as u32), v22);
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v229 = any(&v224);
								if v229 {
									v236 = 1u64.wrapping_shl(32u64 as u32);
									v239 = ne64(and_r(v225, splat64(v236 as u64)), splat64(0u64 as u64));
									v240 = and_r(v224, v239);
									v241 = any(&v240);
									if v241 {
										'b75: {
											v244 = (words8(v226)[first(&v240) & 31] as u32);
											if ((v244 >= 8u32)) {
												v248 = bsl_r(v240, splat(4294967295u32 as u32), v227);
												v249 = orr_r(v228, v240);
												(v252, v253, v254, v255) = (v249, v225, v226, v248);
												break 'b75;
											} else {
												if v241 {
													'b87: {
														v259 = bsl_r(v240, add_r(v226, splat(1u32 as u32)), v226);
														v260 = lo::<8, 16>(v225);
														v262 = ceq_r(v260, splat(0u32 as u32));
														v263 = and_r(v240, v262);
														v264 = bic_r(v240, v263);
														v265 = any(&v264);
														if v265 {
															v268 = sub_r(v260, splat(1u32 as u32));
															v269 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v264[0], v264[1], v264[2], v264[3], v264[4], v264[5], v264[6], v264[7], 0u32, v268[0], v268[1], v268[2], v268[3], v268[4], v268[5], v268[6], v268[7]);
															v272 = eq64(and_r(v269, splat64(1u64 as u64)), splat64(0u64 as u64));
															v273 = and_r(v264, v272);
															v275 = bsl_w(v273, cat_w(v268, R([vdupq_n_u32(0); 8])), splat64(v174 as u64));
															v276 = orr_r(v263, v273);
															v277 = bic_r(v264, v276);
															v278 = any(&v277);
															if v278 {
																v285 = lo::<8, 16>(shr64(v269, (2u64 as u32) % 64));
																v288 = cge_r(sub_r(v285, splat(1u32 as u32)), v260);
																v289 = and_r(v277, v288);
																v290 = bsl_w(v289, splat64(v174 as u64), v275);
																v291 = orr_r(v276, v289);
																v292 = bic_r(v277, v291);
																v293 = any(&v292);
																if v293 {
																	v296 = sub_r(v260, v285);
																	v299 = ne64(and_r(v269, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v300 = and_r(v292, v299);
																	v301 = cat_w(v296, R([vdupq_n_u32(0); 8]));
																	v302 = bsl_w(v300, v301, v290);
																	v303 = orr_r(v291, v300);
																	v304 = bic_r(v292, v303);
																	v306 = ceq_r(v296, splat(0u32 as u32));
																	v307 = and_r(v304, v306);
																	v308 = bsl_w(v307, splat64(v174 as u64), v302);
																	v309 = orr_r(v303, v307);
																	v310 = bic_r(v304, v309);
																	v312 = bsl_w(v310, orr_r(splat64(v236 as u64), v301), v308);
																	v281 = v312;
																	break 'b87;
																} else {
																	v281 = v290;
																	break 'b87;
																}
															} else {
																v281 = v275;
																break 'b87;
															}
														} else {
															v281 = splat64(v174 as u64);
															break 'b87;
														}
													}
													v282 = bsl_w(v240, v281, v225);
													(v252, v253, v254, v255) = (v228, v282, v259, v227);
													break 'b75;
												} else {
													(v252, v253, v254, v255) = (v228, v225, v226, v227);
													break 'b75;
												}
											}
										}
										v256 = bic_r(v240, v252);
										(v224, v225, v226, v227, v228) = (v256, v253, v254, v255, v252);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							v231 = bic_r(v161, v228);
							{ let mut b = bits(&v161); if b != 0 { let _ix = words8(v68); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(bsl_r(v231, (lo::<8, 16>(v225)), v227));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v165 = clt_r(v68, splat(v37 as u32));
						v166 = any(&v165);
						if v166 {
							'b57: {
								v316 = ceq_r(v68, splat(0u32 as u32));
								v317 = and_r(v165, v316);
								v318 = (4294967295u32 as u64);
								v319 = bic_r(v165, v317);
								v320 = any(&v319);
								if v320 {
									v328 = sub_r(v68, splat(1u32 as u32));
									v329 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v319[0], v319[1], v319[2], v319[3], v319[4], v319[5], v319[6], v319[7], 0u32, v328[0], v328[1], v328[2], v328[3], v328[4], v328[5], v328[6], v328[7]);
									v332 = eq64(and_r(v329, splat64(1u64 as u64)), splat64(0u64 as u64));
									v333 = and_r(v319, v332);
									v335 = bsl_w(v333, cat_w(v328, R([vdupq_n_u32(0); 8])), splat64(v318 as u64));
									v336 = orr_r(v317, v333);
									v337 = bic_r(v319, v336);
									v338 = any(&v337);
									if v338 {
										v357 = lo::<8, 16>(shr64(v329, (2u64 as u32) % 64));
										v360 = cge_r(sub_r(v357, splat(1u32 as u32)), v68);
										v361 = and_r(v337, v360);
										v362 = bsl_w(v361, splat64(v318 as u64), v335);
										v363 = orr_r(v336, v361);
										v364 = bic_r(v337, v363);
										v365 = any(&v364);
										if v365 {
											v368 = sub_r(v68, v357);
											v371 = ne64(and_r(v329, splat64(2u64 as u64)), splat64(0u64 as u64));
											v372 = and_r(v364, v371);
											v373 = cat_w(v368, R([vdupq_n_u32(0); 8]));
											v374 = bsl_w(v372, v373, v362);
											v375 = orr_r(v363, v372);
											v376 = bic_r(v364, v375);
											v378 = ceq_r(v368, splat(0u32 as u32));
											v379 = and_r(v376, v378);
											v380 = bsl_w(v379, splat64(v318 as u64), v374);
											v381 = orr_r(v375, v379);
											v382 = bic_r(v376, v381);
											v385 = bsl_w(v382, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v373), v380);
											v341 = v385;
											break 'b57;
										} else {
											v341 = v362;
											break 'b57;
										}
									} else {
										v341 = v335;
										break 'b57;
									}
								} else {
									v341 = splat64(v318 as u64);
									break 'b57;
								}
							}
							v345 = ne64(and_r(v341, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v346 = bic_r(v165, v345);
							v347 = lo::<8, 16>(v341);
							v350 = bsl_r(v165, bsl_r(v346, v347, orr_r(splat(2147483648u32 as u32), v347)), splat(4294967295u32 as u32));
							{ let mut b = bits(&v165); if b != 0 { let _ix = words8(v68); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(v350);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v323 = v350;
							break 'b51;
						} else {
							v323 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v325 = ceq_r(v70, splat(31u32 as u32));
						v326 = any(&v325);
						if v326 {
							v388 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v68.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
							v391 = add64(splat64(v14 as u64), mul64(cat_w(v388, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let mut b = bits(&v325); if b != 0 { let _ix = words8(v388); let _ab: u64 = 0u64.wrapping_add((v14 as u64)); let xs = words8(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v68.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v399 = cge_r(v68, splat(v37 as u32));
					v400 = bic_r(v10, v399);
					v401 = any(&v400);
					if v401 {
						(v405, v406, v407) = (v400, 0u32, v323);
						'l74: loop {
							'b84: {
								v408 = any(&v405);
								if v408 {
									'b88: {
										v419 = (v406 < 7u32);
										if v419 {
											v423 = cne_r(and_r(v407, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v426 = bsl_r(v405, and_r(v423, clt_r(v407, splat(4294967294u32 as u32))), splat(if v419 { u32::MAX } else { 0 }));
											v429 = v426;
											break 'b88;
										} else {
											v429 = splat(if v419 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									v430 = v429;
									v431 = and_r(v405, v430);
									v432 = any(&v431);
									if v432 {
										'b103: {
											v435 = and_r(v407, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v436 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v435.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v440 = { let mut b = bits(&v431); let mut o = [0; 32]; if b != 0 { let _ix = words8(v436); let _ab: u64 = 0u64.wrapping_add((v14 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v441 = cge_r(v435, v158);
											v448 = orr_r(v441, cne_r(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v440.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v435.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)));
											v449 = and_r(v431, v448);
											v450 = any(&v449);
											if v450 {
												v456 = { let mut b = bits(&v449); let mut o = [0; 32]; if b != 0 { let _ix = words8(v435); let _ab: u64 = 0u64.wrapping_add((v13 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v457 = bsl_r(v449, v456, splat(4294967294u32 as u32));
												v460 = v457;
												break 'b103;
											} else {
												v460 = splat(4294967294u32 as u32);
												break 'b103;
											}
										}
										'b115: {
											v462 = ceq_r(v460, splat(4294967294u32 as u32));
											v463 = and_r(v431, v462);
											v464 = any(&v463);
											if v464 {
												'b120: {
													v467 = ceq_r(v435, splat(0u32 as u32));
													v468 = and_r(v463, v467);
													v469 = (4294967295u32 as u64);
													v470 = bic_r(v463, v468);
													v471 = any(&v470);
													if v471 {
														v479 = sub_r(v435, splat(1u32 as u32));
														v480 = b1_clif_f16_get(cx, fp.wrapping_add(14336), v470[0], v470[1], v470[2], v470[3], v470[4], v470[5], v470[6], v470[7], 0u32, v479[0], v479[1], v479[2], v479[3], v479[4], v479[5], v479[6], v479[7]);
														v483 = eq64(and_r(v480, splat64(1u64 as u64)), splat64(0u64 as u64));
														v484 = and_r(v470, v483);
														v486 = bsl_w(v484, cat_w(v479, R([vdupq_n_u32(0); 8])), splat64(v469 as u64));
														v487 = orr_r(v468, v484);
														v488 = bic_r(v470, v487);
														v489 = any(&v488);
														if v489 {
															v504 = lo::<8, 16>(shr64(v480, (2u64 as u32) % 64));
															v507 = cge_r(sub_r(v504, splat(1u32 as u32)), v435);
															v508 = and_r(v488, v507);
															v509 = bsl_w(v508, splat64(v469 as u64), v486);
															v510 = orr_r(v487, v508);
															v511 = bic_r(v488, v510);
															v512 = any(&v511);
															if v512 {
																v515 = sub_r(v435, v504);
																v518 = ne64(and_r(v480, splat64(2u64 as u64)), splat64(0u64 as u64));
																v519 = and_r(v511, v518);
																v520 = cat_w(v515, R([vdupq_n_u32(0); 8]));
																v521 = bsl_w(v519, v520, v509);
																v522 = orr_r(v510, v519);
																v523 = bic_r(v511, v522);
																v525 = ceq_r(v515, splat(0u32 as u32));
																v526 = and_r(v523, v525);
																v527 = bsl_w(v526, splat64(v469 as u64), v521);
																v528 = orr_r(v522, v526);
																v529 = bic_r(v523, v528);
																v532 = bsl_w(v529, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v520), v527);
																v492 = v532;
																break 'b120;
															} else {
																v492 = v509;
																break 'b120;
															}
														} else {
															v492 = v486;
															break 'b120;
														}
													} else {
														v492 = splat64(v469 as u64);
														break 'b120;
													}
												}
												v496 = ne64(and_r(v492, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v497 = bic_r(v463, v496);
												v498 = lo::<8, 16>(v492);
												v501 = bsl_r(v463, bsl_r(v497, v498, orr_r(splat(2147483648u32 as u32), v498)), v460);
												v474 = v501;
												break 'b115;
											} else {
												v474 = v460;
												break 'b115;
											}
										}
										v475 = bsl_r(v431, v474, v407);
										v476 = bic_r(v431, v399);
										v477 = any(&v476);
										if v477 {
											v535 = v406.wrapping_add(1u32);
											(v405, v406, v407) = (v476, v535, v475);
											continue 'l74;
										} else {
											v410 = v475;
											break 'b84;
										}
									} else {
										v410 = v407;
										break 'b84;
									}
								} else {
									v410 = v407;
									break 'b84;
								}
							}
							'b97: {
								v412 = cne_r(and_r(v410, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v415 = and_r(v412, clt_r(v410, splat(4294967294u32 as u32)));
								v416 = and_r(v400, v415);
								v417 = any(&v416);
								if v417 {
									'b102: {
										v539 = and_r(v410, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v541 = ceq_r(v539, splat(0u32 as u32));
										v542 = and_r(v416, v541);
										v543 = (4294967295u32 as u64);
										v544 = bic_r(v416, v542);
										v545 = any(&v544);
										if v545 {
											v554 = sub_r(v539, splat(1u32 as u32));
											v555 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v544[0], v544[1], v544[2], v544[3], v544[4], v544[5], v544[6], v544[7], 0u32, v554[0], v554[1], v554[2], v554[3], v554[4], v554[5], v554[6], v554[7]);
											v558 = eq64(and_r(v555, splat64(1u64 as u64)), splat64(0u64 as u64));
											v559 = and_r(v544, v558);
											v561 = bsl_w(v559, cat_w(v554, R([vdupq_n_u32(0); 8])), splat64(v543 as u64));
											v562 = orr_r(v542, v559);
											v563 = bic_r(v544, v562);
											v564 = any(&v563);
											if v564 {
												v568 = lo::<8, 16>(shr64(v555, (2u64 as u32) % 64));
												v571 = cge_r(sub_r(v568, splat(1u32 as u32)), v539);
												v572 = and_r(v563, v571);
												v573 = bsl_w(v572, splat64(v543 as u64), v561);
												v574 = orr_r(v562, v572);
												v575 = bic_r(v563, v574);
												v576 = any(&v575);
												if v576 {
													v579 = sub_r(v539, v568);
													v582 = ne64(and_r(v555, splat64(2u64 as u64)), splat64(0u64 as u64));
													v583 = and_r(v575, v582);
													v584 = cat_w(v579, R([vdupq_n_u32(0); 8]));
													v585 = bsl_w(v583, v584, v573);
													v586 = orr_r(v574, v583);
													v587 = bic_r(v575, v586);
													v589 = ceq_r(v579, splat(0u32 as u32));
													v590 = and_r(v587, v589);
													v591 = bsl_w(v590, splat64(v543 as u64), v585);
													v592 = orr_r(v586, v590);
													v593 = bic_r(v587, v592);
													v596 = bsl_w(v593, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v584), v591);
													(v599, v600, v601, v602, v603) = (v416, v596, splat(0u32 as u32), splat(v28 as u32), v22);
													break 'b102;
												} else {
													(v599, v600, v601, v602, v603) = (v416, v573, splat(0u32 as u32), splat(v28 as u32), v22);
													break 'b102;
												}
											} else {
												(v599, v600, v601, v602, v603) = (v416, v561, splat(0u32 as u32), splat(v28 as u32), v22);
												break 'b102;
											}
										} else {
											(v599, v600, v601, v602, v603) = (v416, splat64(v543 as u64), splat(0u32 as u32), splat(v28 as u32), v22);
											break 'b102;
										}
									}
									'l102: loop {
										'b112: {
											v604 = any(&v599);
											if v604 {
												v611 = 1u64.wrapping_shl(32u64 as u32);
												v614 = ne64(and_r(v600, splat64(v611 as u64)), splat64(0u64 as u64));
												v615 = and_r(v599, v614);
												v616 = any(&v615);
												if v616 {
													'b123: {
														v619 = (words8(v601)[first(&v615) & 31] as u32);
														if ((v619 >= 8u32)) {
															v623 = bsl_r(v615, splat(4294967295u32 as u32), v602);
															v624 = orr_r(v603, v615);
															(v627, v628, v629, v630) = (v624, v600, v601, v623);
															break 'b123;
														} else {
															if v616 {
																'b132: {
																	v634 = bsl_r(v615, add_r(v601, splat(1u32 as u32)), v601);
																	v635 = lo::<8, 16>(v600);
																	v637 = ceq_r(v635, splat(0u32 as u32));
																	v638 = and_r(v615, v637);
																	v639 = bic_r(v615, v638);
																	v640 = any(&v639);
																	if v640 {
																		v643 = sub_r(v635, splat(1u32 as u32));
																		v644 = b1_clif_f16_get(cx, fp.wrapping_add(16384), v639[0], v639[1], v639[2], v639[3], v639[4], v639[5], v639[6], v639[7], 0u32, v643[0], v643[1], v643[2], v643[3], v643[4], v643[5], v643[6], v643[7]);
																		v647 = eq64(and_r(v644, splat64(1u64 as u64)), splat64(0u64 as u64));
																		v648 = and_r(v639, v647);
																		v650 = bsl_w(v648, cat_w(v643, R([vdupq_n_u32(0); 8])), splat64(v543 as u64));
																		v651 = orr_r(v638, v648);
																		v652 = bic_r(v639, v651);
																		v653 = any(&v652);
																		if v653 {
																			v660 = lo::<8, 16>(shr64(v644, (2u64 as u32) % 64));
																			v663 = cge_r(sub_r(v660, splat(1u32 as u32)), v635);
																			v664 = and_r(v652, v663);
																			v665 = bsl_w(v664, splat64(v543 as u64), v650);
																			v666 = orr_r(v651, v664);
																			v667 = bic_r(v652, v666);
																			v668 = any(&v667);
																			if v668 {
																				v671 = sub_r(v635, v660);
																				v674 = ne64(and_r(v644, splat64(2u64 as u64)), splat64(0u64 as u64));
																				v675 = and_r(v667, v674);
																				v676 = cat_w(v671, R([vdupq_n_u32(0); 8]));
																				v677 = bsl_w(v675, v676, v665);
																				v678 = orr_r(v666, v675);
																				v679 = bic_r(v667, v678);
																				v681 = ceq_r(v671, splat(0u32 as u32));
																				v682 = and_r(v679, v681);
																				v683 = bsl_w(v682, splat64(v543 as u64), v677);
																				v684 = orr_r(v678, v682);
																				v685 = bic_r(v679, v684);
																				v687 = bsl_w(v685, orr_r(splat64(v611 as u64), v676), v683);
																				v656 = v687;
																				break 'b132;
																			} else {
																				v656 = v665;
																				break 'b132;
																			}
																		} else {
																			v656 = v650;
																			break 'b132;
																		}
																	} else {
																		v656 = splat64(v543 as u64);
																		break 'b132;
																	}
																}
																v657 = bsl_w(v615, v656, v600);
																(v627, v628, v629, v630) = (v603, v657, v634, v602);
																break 'b123;
															} else {
																(v627, v628, v629, v630) = (v603, v600, v601, v602);
																break 'b123;
															}
														}
													}
													v631 = bic_r(v615, v627);
													(v599, v600, v601, v602, v603) = (v631, v628, v629, v630, v627);
													continue 'l102;
												} else {
													break 'b112;
												}
											} else {
												break 'b112;
											}
										}
										v606 = bic_r(v416, v603);
										v609 = bsl_r(v416, bsl_r(v606, (lo::<8, 16>(v600)), v602), v410);
										v548 = v609;
										break 'b97;
									}
								} else {
									v548 = v410;
									break 'b97;
								}
							}
							{ let mut b = bits(&v400); if b != 0 { let _ix = words8(v68); let _ab: u64 = 0u64.wrapping_add((v13 as u64)); let xs = words8(v548);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_back_w32(argv: *const *const u8, l: &Launch) {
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
			b0_parent_back_f(cx);
		} else {
			b0_parent_back_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
