//! `parent_group` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `parent_group`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p0(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v14: R<8>;
	let mut v15: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v59: bool;
	let mut v43: u32;
	let mut v48: u32;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: u64;
	let mut v65: R<8>;
	let mut v66: bool;
	let mut v69: R<8>;
	let mut v81: R<8>;
	let mut v82: R<16>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v88: R<16>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: bool;
	let mut v94: R<16>;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: R<8>;
	let mut v79: bool;
	let mut v106: R<8>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v111: R<16>;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: bool;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v103: R<8>;
	let mut v117: R<8>;
	let mut v120: R<8>;
	let mut v121: R<8>;
	let mut v122: R<16>;
	let mut v123: R<16>;
	let mut v124: R<8>;
	let mut v125: R<8>;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v129: R<16>;
	let mut v130: R<8>;
	let mut v131: R<8>;
	let mut v134: R<16>;
	'b5: {
		v4 = k;
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = R([vdupq_n_u32(0); 8]);
		v15 = (cx.tg as u64).wrapping_add(0);
		v19 = 0u32;
		v22 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v25 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v29 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 >= v29)) {
				return 4294967295;
			} else {
				v34 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v39 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v34 >= v39)) {
					return 4294967295;
				} else {
					v43 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v48 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v43 >= v48)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v53 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v54 = iota(cx.lid0);
		v55 = sub_r(v53, v54);
		v57 = clt_r(v53, splat(v22 as u32));
		v58 = and_r(v4, v57);
		v59 = any(&v58);
		if v59 {
			'b17: {
				v62 = ceq_r(v53, splat(0u32 as u32));
				v63 = and_r(v58, v62);
				v64 = (4294967295u32 as u64);
				v65 = bic_r(v58, v63);
				v66 = any(&v65);
				if v66 {
					v81 = sub_r(v53, splat(1u32 as u32));
					v82 = b1_clif_f16_get(cx, fp.wrapping_add(9728), v65[0], v65[1], v65[2], v65[3], v65[4], v65[5], v65[6], v65[7], 0u32, v81[0], v81[1], v81[2], v81[3], v81[4], v81[5], v81[6], v81[7]);
					v85 = eq64(and_r(v82, splat64(1u64 as u64)), splat64(0u64 as u64));
					v86 = and_r(v65, v85);
					v88 = bsl_w(v86, cat_w(v81, R([vdupq_n_u32(0); 8])), splat64(v64 as u64));
					v89 = orr_r(v63, v86);
					v90 = bic_r(v65, v89);
					v91 = any(&v90);
					if v91 {
						v106 = lo::<8, 16>(shr64(v82, (2u64 as u32) % 64));
						v109 = cge_r(sub_r(v106, splat(1u32 as u32)), v53);
						v110 = and_r(v90, v109);
						v111 = bsl_w(v110, splat64(v64 as u64), v88);
						v112 = orr_r(v89, v110);
						v113 = bic_r(v90, v112);
						v114 = any(&v113);
						if v114 {
							v117 = sub_r(v53, v106);
							v120 = ne64(and_r(v82, splat64(2u64 as u64)), splat64(0u64 as u64));
							v121 = and_r(v113, v120);
							v122 = cat_w(v117, R([vdupq_n_u32(0); 8]));
							v123 = bsl_w(v121, v122, v111);
							v124 = orr_r(v112, v121);
							v125 = bic_r(v113, v124);
							v127 = ceq_r(v117, splat(0u32 as u32));
							v128 = and_r(v125, v127);
							v129 = bsl_w(v128, splat64(v64 as u64), v123);
							v130 = orr_r(v124, v128);
							v131 = bic_r(v125, v130);
							v134 = bsl_w(v131, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v122), v129);
							v94 = v134;
							break 'b17;
						} else {
							v94 = v111;
							break 'b17;
						}
					} else {
						v94 = v88;
						break 'b17;
					}
				} else {
					v94 = splat64(v64 as u64);
					break 'b17;
				}
			}
			v98 = ne64(and_r(v94, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
			v99 = bic_r(v58, v98);
			v100 = lo::<8, 16>(v94);
			v103 = bsl_r(v58, bsl_r(v99, v100, orr_r(splat(2147483648u32 as u32), v100)), splat(4294967295u32 as u32));
			v69 = v103;
			break 'b14;
		} else {
			v69 = splat(4294967295u32 as u32);
			break 'b14;
		}
	}
	stj_u32(v4, v69, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(((((cx.lid0 as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
	(st.add(16) as *mut R<8>).write_unaligned(v4);
	(st.add(144) as *mut u32).write_unaligned(v22);
	(st.add(160) as *mut R<8>).write_unaligned(v55);
	(st.add(288) as *mut R<8>).write_unaligned(v69);
	return 1;
}

/// `parent_group`'s region 1 (Split(74, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_p1(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v22: u32;
	let mut v55: R<8>;
	let mut v69: R<8>;
	let mut v53: R<8>;
	let mut v15: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v19: u32;
	let mut v14: R<8>;
	let mut v7: u64;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: R<8>;
	let mut v79: bool;
	let mut v139: R<8>;
	let mut v140: u32;
	let mut v141: R<8>;
	let mut v142: bool;
	let mut v153: bool;
	let mut v144: R<8>;
	let mut v157: R<8>;
	let mut v160: R<8>;
	let mut v145: R<8>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: bool;
	let mut v163: R<8>;
	let mut v165: R<8>;
	let mut v168: R<8>;
	let mut v169: R<8>;
	let mut v170: bool;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: u64;
	let mut v191: R<8>;
	let mut v192: bool;
	let mut v195: R<8>;
	let mut v172: R<8>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: bool;
	let mut v201: R<8>;
	let mut v202: R<16>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v208: R<16>;
	let mut v209: R<8>;
	let mut v210: R<8>;
	let mut v211: bool;
	let mut v246: R<8>;
	let mut v247: R<16>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v250: R<8>;
	let mut v182: u32;
	let mut v215: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v223: bool;
	let mut v251: bool;
	let mut v226: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<16>;
	let mut v232: R<16>;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: R<16>;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v243: R<16>;
	let mut v258: u64;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v266: u32;
	let mut v253: R<8>;
	let mut v256: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v274: R<8>;
	let mut v275: R<16>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v284: R<8>;
	let mut v285: R<8>;
	let mut v286: R<8>;
	let mut v287: bool;
	let mut v290: R<8>;
	let mut v291: R<16>;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v297: R<16>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: bool;
	let mut v303: R<16>;
	let mut v307: R<8>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v315: bool;
	let mut v304: R<16>;
	let mut v318: R<8>;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v323: R<16>;
	let mut v324: R<16>;
	let mut v325: R<8>;
	let mut v326: R<8>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v330: R<16>;
	let mut v331: R<8>;
	let mut v332: R<8>;
	let mut v334: R<16>;
	v53 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (cx.tg as u64).wrapping_add(0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v19 = 0u32;
	v14 = R([vdupq_n_u32(0); 8]);
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v4 = (st.add(16) as *const R<8>).read_unaligned();
	v22 = (st.add(144) as *const u32).read_unaligned();
	v55 = (st.add(160) as *const R<8>).read_unaligned();
	v69 = (st.add(288) as *const R<8>).read_unaligned();
	v76 = cge_r(v53, splat(v22 as u32));
	v77 = and_r(v4, v76);
	v78 = bic_r(v4, v77);
	v79 = any(&v78);
	if v79 {
		(v139, v140, v141) = (v78, 0u32, v69);
		'l3: loop {
			'b8: {
				v142 = any(&v139);
				if v142 {
					'b9: {
						v153 = (v140 < 7u32);
						if v153 {
							v157 = bsl_r(v139, cne_r(v141, splat(4294967295u32 as u32)), splat(if v153 { u32::MAX } else { 0 }));
							v160 = v157;
							break 'b9;
						} else {
							v160 = splat(if v153 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v163 = and_r(v160, cne_r(and_r(v141, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v165 = and_r(v141, splat(2147483648u32.wrapping_sub(1u32) as u32));
					v168 = and_r(v163, cge_r(v165, v55));
					v169 = and_r(v139, v168);
					v170 = any(&v169);
					if v170 {
						v172 = sub_r(v165, v55);
						v176 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v169, v172), 4);
						v177 = bsl_r(v169, v176, v141);
						v178 = bic_r(v169, v77);
						v179 = any(&v178);
						if v179 {
							v182 = v140.wrapping_add(1u32);
							(v139, v140, v141) = (v178, v182, v177);
							continue 'l3;
						} else {
							v144 = v177;
							break 'b8;
						}
					} else {
						v144 = v141;
						break 'b8;
					}
				} else {
					v144 = v141;
					break 'b8;
				}
			}
			'b16: {
				v145 = cne_r(v144, splat(4294967295u32 as u32));
				v149 = and_r(v145, cne_r(and_r(v144, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v150 = and_r(v78, v149);
				v151 = any(&v150);
				if v151 {
					'b21: {
						v186 = and_r(v144, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v188 = ceq_r(v186, splat(0u32 as u32));
						v189 = and_r(v150, v188);
						v190 = (4294967295u32 as u64);
						v191 = bic_r(v150, v189);
						v192 = any(&v191);
						if v192 {
							v201 = sub_r(v186, splat(1u32 as u32));
							v202 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v191[0], v191[1], v191[2], v191[3], v191[4], v191[5], v191[6], v191[7], 0u32, v201[0], v201[1], v201[2], v201[3], v201[4], v201[5], v201[6], v201[7]);
							v205 = eq64(and_r(v202, splat64(1u64 as u64)), splat64(0u64 as u64));
							v206 = and_r(v191, v205);
							v208 = bsl_w(v206, cat_w(v201, R([vdupq_n_u32(0); 8])), splat64(v190 as u64));
							v209 = orr_r(v189, v206);
							v210 = bic_r(v191, v209);
							v211 = any(&v210);
							if v211 {
								v215 = lo::<8, 16>(shr64(v202, (2u64 as u32) % 64));
								v218 = cge_r(sub_r(v215, splat(1u32 as u32)), v186);
								v219 = and_r(v210, v218);
								v220 = bsl_w(v219, splat64(v190 as u64), v208);
								v221 = orr_r(v209, v219);
								v222 = bic_r(v210, v221);
								v223 = any(&v222);
								if v223 {
									v226 = sub_r(v186, v215);
									v229 = ne64(and_r(v202, splat64(2u64 as u64)), splat64(0u64 as u64));
									v230 = and_r(v222, v229);
									v231 = cat_w(v226, R([vdupq_n_u32(0); 8]));
									v232 = bsl_w(v230, v231, v220);
									v233 = orr_r(v221, v230);
									v234 = bic_r(v222, v233);
									v236 = ceq_r(v226, splat(0u32 as u32));
									v237 = and_r(v234, v236);
									v238 = bsl_w(v237, splat64(v190 as u64), v232);
									v239 = orr_r(v233, v237);
									v240 = bic_r(v234, v239);
									v243 = bsl_w(v240, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v231), v238);
									(v246, v247, v248, v249, v250) = (v150, v243, splat(0u32 as u32), splat(v19 as u32), v14);
									break 'b21;
								} else {
									(v246, v247, v248, v249, v250) = (v150, v220, splat(0u32 as u32), splat(v19 as u32), v14);
									break 'b21;
								}
							} else {
								(v246, v247, v248, v249, v250) = (v150, v208, splat(0u32 as u32), splat(v19 as u32), v14);
								break 'b21;
							}
						} else {
							(v246, v247, v248, v249, v250) = (v150, splat64(v190 as u64), splat(0u32 as u32), splat(v19 as u32), v14);
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v251 = any(&v246);
							if v251 {
								v258 = 1u64.wrapping_shl(32u64 as u32);
								v261 = ne64(and_r(v247, splat64(v258 as u64)), splat64(0u64 as u64));
								v262 = and_r(v246, v261);
								v263 = any(&v262);
								if v263 {
									'b31: {
										v266 = (words8(v248)[first(&v262) & 31] as u32);
										if ((v266 >= 8u32)) {
											v270 = bsl_r(v262, splat(4294967295u32 as u32), v249);
											v271 = orr_r(v250, v262);
											(v274, v275, v276, v277) = (v271, v247, v248, v270);
											break 'b31;
										} else {
											if v263 {
												'b38: {
													v281 = bsl_r(v262, add_r(v248, splat(1u32 as u32)), v248);
													v282 = lo::<8, 16>(v247);
													v284 = ceq_r(v282, splat(0u32 as u32));
													v285 = and_r(v262, v284);
													v286 = bic_r(v262, v285);
													v287 = any(&v286);
													if v287 {
														v290 = sub_r(v282, splat(1u32 as u32));
														v291 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v286[0], v286[1], v286[2], v286[3], v286[4], v286[5], v286[6], v286[7], 0u32, v290[0], v290[1], v290[2], v290[3], v290[4], v290[5], v290[6], v290[7]);
														v294 = eq64(and_r(v291, splat64(1u64 as u64)), splat64(0u64 as u64));
														v295 = and_r(v286, v294);
														v297 = bsl_w(v295, cat_w(v290, R([vdupq_n_u32(0); 8])), splat64(v190 as u64));
														v298 = orr_r(v285, v295);
														v299 = bic_r(v286, v298);
														v300 = any(&v299);
														if v300 {
															v307 = lo::<8, 16>(shr64(v291, (2u64 as u32) % 64));
															v310 = cge_r(sub_r(v307, splat(1u32 as u32)), v282);
															v311 = and_r(v299, v310);
															v312 = bsl_w(v311, splat64(v190 as u64), v297);
															v313 = orr_r(v298, v311);
															v314 = bic_r(v299, v313);
															v315 = any(&v314);
															if v315 {
																v318 = sub_r(v282, v307);
																v321 = ne64(and_r(v291, splat64(2u64 as u64)), splat64(0u64 as u64));
																v322 = and_r(v314, v321);
																v323 = cat_w(v318, R([vdupq_n_u32(0); 8]));
																v324 = bsl_w(v322, v323, v312);
																v325 = orr_r(v313, v322);
																v326 = bic_r(v314, v325);
																v328 = ceq_r(v318, splat(0u32 as u32));
																v329 = and_r(v326, v328);
																v330 = bsl_w(v329, splat64(v190 as u64), v324);
																v331 = orr_r(v325, v329);
																v332 = bic_r(v326, v331);
																v334 = bsl_w(v332, orr_r(splat64(v258 as u64), v323), v330);
																v303 = v334;
																break 'b38;
															} else {
																v303 = v312;
																break 'b38;
															}
														} else {
															v303 = v297;
															break 'b38;
														}
													} else {
														v303 = splat64(v190 as u64);
														break 'b38;
													}
												}
												v304 = bsl_w(v262, v303, v247);
												(v274, v275, v276, v277) = (v250, v304, v281, v249);
												break 'b31;
											} else {
												(v274, v275, v276, v277) = (v250, v247, v248, v249);
												break 'b31;
											}
										}
									}
									v278 = bic_r(v262, v274);
									(v246, v247, v248, v249, v250) = (v278, v275, v276, v277, v274);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v253 = bic_r(v150, v250);
						v256 = bsl_r(v150, bsl_r(v253, (lo::<8, 16>(v247)), v249), v144);
						v195 = v256;
						break 'b16;
					}
				} else {
					v195 = v144;
					break 'b16;
				}
			}
			stj_u32(v78, v195, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `parent_group`'s chunk of some lanes: its next region.
unsafe fn b0_parent_group_p(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_parent_group_p0(cx, k, st),
		1 => b0_parent_group_p1(cx, k, st),
		_ => 4294967295,
	}
}

/// `parent_group`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f0(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v4: R<8>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v14: R<8>;
	let mut v15: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v57: R<8>;
	let mut v58: bool;
	let mut v43: u32;
	let mut v48: u32;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: u64;
	let mut v64: R<8>;
	let mut v65: bool;
	let mut v68: R<8>;
	let mut v79: R<8>;
	let mut v80: R<16>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v86: R<16>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v92: R<16>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: bool;
	let mut v104: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v109: R<16>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: bool;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v101: R<8>;
	let mut v115: R<8>;
	let mut v118: R<8>;
	let mut v119: R<8>;
	let mut v120: R<16>;
	let mut v121: R<16>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v125: R<8>;
	let mut v126: R<8>;
	let mut v127: R<16>;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v132: R<16>;
	'b5: {
		v4 = R([vdupq_n_u32(u32::MAX); 8]);
		v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(3) as u64);
		v9 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = R([vdupq_n_u32(0); 8]);
		v15 = (cx.tg as u64).wrapping_add(0);
		v19 = 0u32;
		v22 = (((v8 as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v25 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v29 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 >= v29)) {
				return 4294967295;
			} else {
				v34 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v39 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v34 >= v39)) {
					return 4294967295;
				} else {
					v43 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v48 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v43 >= v48)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v53 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v54 = iota(cx.lid0);
		v55 = sub_r(v53, v54);
		v57 = clt_r(v53, splat(v22 as u32));
		v58 = any(&v57);
		if v58 {
			'b17: {
				v61 = ceq_r(v53, splat(0u32 as u32));
				v62 = and_r(v57, v61);
				v63 = (4294967295u32 as u64);
				v64 = bic_r(v57, v62);
				v65 = any(&v64);
				if v65 {
					v79 = sub_r(v53, splat(1u32 as u32));
					v80 = b1_clif_f16_get(cx, fp.wrapping_add(9728), v64[0], v64[1], v64[2], v64[3], v64[4], v64[5], v64[6], v64[7], 0u32, v79[0], v79[1], v79[2], v79[3], v79[4], v79[5], v79[6], v79[7]);
					v83 = eq64(and_r(v80, splat64(1u64 as u64)), splat64(0u64 as u64));
					v84 = and_r(v64, v83);
					v86 = bsl_w(v84, cat_w(v79, R([vdupq_n_u32(0); 8])), splat64(v63 as u64));
					v87 = orr_r(v62, v84);
					v88 = bic_r(v64, v87);
					v89 = any(&v88);
					if v89 {
						v104 = lo::<8, 16>(shr64(v80, (2u64 as u32) % 64));
						v107 = cge_r(sub_r(v104, splat(1u32 as u32)), v53);
						v108 = and_r(v88, v107);
						v109 = bsl_w(v108, splat64(v63 as u64), v86);
						v110 = orr_r(v87, v108);
						v111 = bic_r(v88, v110);
						v112 = any(&v111);
						if v112 {
							v115 = sub_r(v53, v104);
							v118 = ne64(and_r(v80, splat64(2u64 as u64)), splat64(0u64 as u64));
							v119 = and_r(v111, v118);
							v120 = cat_w(v115, R([vdupq_n_u32(0); 8]));
							v121 = bsl_w(v119, v120, v109);
							v122 = orr_r(v110, v119);
							v123 = bic_r(v111, v122);
							v125 = ceq_r(v115, splat(0u32 as u32));
							v126 = and_r(v123, v125);
							v127 = bsl_w(v126, splat64(v63 as u64), v121);
							v128 = orr_r(v122, v126);
							v129 = bic_r(v123, v128);
							v132 = bsl_w(v129, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v120), v127);
							v92 = v132;
							break 'b17;
						} else {
							v92 = v109;
							break 'b17;
						}
					} else {
						v92 = v86;
						break 'b17;
					}
				} else {
					v92 = splat64(v63 as u64);
					break 'b17;
				}
			}
			v96 = ne64(and_r(v92, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
			v97 = bic_r(v57, v96);
			v98 = lo::<8, 16>(v92);
			v101 = bsl_r(v57, bsl_r(v97, v98, orr_r(splat(2147483648u32 as u32), v98)), splat(4294967295u32 as u32));
			v68 = v101;
			break 'b14;
		} else {
			v68 = splat(4294967295u32 as u32);
			break 'b14;
		}
	}
	{ let v: R<8> = v68; for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v15 as u64)).wrapping_add((cx.lid0 as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
	(st.add(416) as *mut u32).write_unaligned(v22);
	(st.add(432) as *mut R<8>).write_unaligned(v55);
	(st.add(560) as *mut R<8>).write_unaligned(v68);
	return 1;
}

/// `parent_group`'s region 1 (Split(73, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_parent_group_f1(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v22: u32;
	let mut v55: R<8>;
	let mut v68: R<8>;
	let mut v53: R<8>;
	let mut v4: R<8>;
	let mut v15: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v19: u32;
	let mut v14: R<8>;
	let mut v7: u64;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: bool;
	let mut v137: R<8>;
	let mut v138: u32;
	let mut v139: R<8>;
	let mut v140: bool;
	let mut v151: bool;
	let mut v142: R<8>;
	let mut v155: R<8>;
	let mut v158: R<8>;
	let mut v143: R<8>;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v149: bool;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v166: R<8>;
	let mut v167: R<8>;
	let mut v168: bool;
	let mut v184: R<8>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: u64;
	let mut v189: R<8>;
	let mut v190: bool;
	let mut v193: R<8>;
	let mut v170: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: bool;
	let mut v199: R<8>;
	let mut v200: R<16>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v206: R<16>;
	let mut v207: R<8>;
	let mut v208: R<8>;
	let mut v209: bool;
	let mut v244: R<8>;
	let mut v245: R<16>;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v180: u32;
	let mut v213: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<16>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: bool;
	let mut v249: bool;
	let mut v224: R<8>;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<16>;
	let mut v230: R<16>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v236: R<16>;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v241: R<16>;
	let mut v256: u64;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: bool;
	let mut v264: u32;
	let mut v251: R<8>;
	let mut v254: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v272: R<8>;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v285: bool;
	let mut v288: R<8>;
	let mut v289: R<16>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v295: R<16>;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: bool;
	let mut v301: R<16>;
	let mut v305: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v313: bool;
	let mut v302: R<16>;
	let mut v316: R<8>;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: R<16>;
	let mut v322: R<16>;
	let mut v323: R<8>;
	let mut v324: R<8>;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v328: R<16>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v332: R<16>;
	v53 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v4 = R([vdupq_n_u32(u32::MAX); 8]);
	v15 = (cx.tg as u64).wrapping_add(0);
	v5 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v6 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v19 = 0u32;
	v14 = R([vdupq_n_u32(0); 8]);
	v7 = (*cx.argv.add(2) as *const u64).read_unaligned();
	v22 = (st.add(416) as *const u32).read_unaligned();
	v55 = (st.add(432) as *const R<8>).read_unaligned();
	v68 = (st.add(560) as *const R<8>).read_unaligned();
	v75 = cge_r(v53, splat(v22 as u32));
	v76 = bic_r(v4, v75);
	v77 = any(&v76);
	if v77 {
		(v137, v138, v139) = (v76, 0u32, v68);
		'l3: loop {
			'b8: {
				v140 = any(&v137);
				if v140 {
					'b9: {
						v151 = (v138 < 7u32);
						if v151 {
							v155 = bsl_r(v137, cne_r(v139, splat(4294967295u32 as u32)), splat(if v151 { u32::MAX } else { 0 }));
							v158 = v155;
							break 'b9;
						} else {
							v158 = splat(if v151 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v161 = and_r(v158, cne_r(and_r(v139, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v163 = and_r(v139, splat(2147483648u32.wrapping_sub(1u32) as u32));
					v166 = and_r(v161, cge_r(v163, v55));
					v167 = and_r(v137, v166);
					v168 = any(&v167);
					if v168 {
						v170 = sub_r(v163, v55);
						v174 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v167, v170), 4);
						v175 = bsl_r(v167, v174, v139);
						v176 = bic_r(v167, v75);
						v177 = any(&v176);
						if v177 {
							v180 = v138.wrapping_add(1u32);
							(v137, v138, v139) = (v176, v180, v175);
							continue 'l3;
						} else {
							v142 = v175;
							break 'b8;
						}
					} else {
						v142 = v139;
						break 'b8;
					}
				} else {
					v142 = v139;
					break 'b8;
				}
			}
			'b16: {
				v143 = cne_r(v142, splat(4294967295u32 as u32));
				v147 = and_r(v143, cne_r(and_r(v142, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v148 = and_r(v76, v147);
				v149 = any(&v148);
				if v149 {
					'b21: {
						v184 = and_r(v142, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v186 = ceq_r(v184, splat(0u32 as u32));
						v187 = and_r(v148, v186);
						v188 = (4294967295u32 as u64);
						v189 = bic_r(v148, v187);
						v190 = any(&v189);
						if v190 {
							v199 = sub_r(v184, splat(1u32 as u32));
							v200 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v189[0], v189[1], v189[2], v189[3], v189[4], v189[5], v189[6], v189[7], 0u32, v199[0], v199[1], v199[2], v199[3], v199[4], v199[5], v199[6], v199[7]);
							v203 = eq64(and_r(v200, splat64(1u64 as u64)), splat64(0u64 as u64));
							v204 = and_r(v189, v203);
							v206 = bsl_w(v204, cat_w(v199, R([vdupq_n_u32(0); 8])), splat64(v188 as u64));
							v207 = orr_r(v187, v204);
							v208 = bic_r(v189, v207);
							v209 = any(&v208);
							if v209 {
								v213 = lo::<8, 16>(shr64(v200, (2u64 as u32) % 64));
								v216 = cge_r(sub_r(v213, splat(1u32 as u32)), v184);
								v217 = and_r(v208, v216);
								v218 = bsl_w(v217, splat64(v188 as u64), v206);
								v219 = orr_r(v207, v217);
								v220 = bic_r(v208, v219);
								v221 = any(&v220);
								if v221 {
									v224 = sub_r(v184, v213);
									v227 = ne64(and_r(v200, splat64(2u64 as u64)), splat64(0u64 as u64));
									v228 = and_r(v220, v227);
									v229 = cat_w(v224, R([vdupq_n_u32(0); 8]));
									v230 = bsl_w(v228, v229, v218);
									v231 = orr_r(v219, v228);
									v232 = bic_r(v220, v231);
									v234 = ceq_r(v224, splat(0u32 as u32));
									v235 = and_r(v232, v234);
									v236 = bsl_w(v235, splat64(v188 as u64), v230);
									v237 = orr_r(v231, v235);
									v238 = bic_r(v232, v237);
									v241 = bsl_w(v238, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v229), v236);
									(v244, v245, v246, v247, v248) = (v148, v241, splat(0u32 as u32), splat(v19 as u32), v14);
									break 'b21;
								} else {
									(v244, v245, v246, v247, v248) = (v148, v218, splat(0u32 as u32), splat(v19 as u32), v14);
									break 'b21;
								}
							} else {
								(v244, v245, v246, v247, v248) = (v148, v206, splat(0u32 as u32), splat(v19 as u32), v14);
								break 'b21;
							}
						} else {
							(v244, v245, v246, v247, v248) = (v148, splat64(v188 as u64), splat(0u32 as u32), splat(v19 as u32), v14);
							break 'b21;
						}
					}
					'l21: loop {
						'b28: {
							v249 = any(&v244);
							if v249 {
								v256 = 1u64.wrapping_shl(32u64 as u32);
								v259 = ne64(and_r(v245, splat64(v256 as u64)), splat64(0u64 as u64));
								v260 = and_r(v244, v259);
								v261 = any(&v260);
								if v261 {
									'b31: {
										v264 = (words8(v246)[first(&v260) & 31] as u32);
										if ((v264 >= 8u32)) {
											v268 = bsl_r(v260, splat(4294967295u32 as u32), v247);
											v269 = orr_r(v248, v260);
											(v272, v273, v274, v275) = (v269, v245, v246, v268);
											break 'b31;
										} else {
											if v261 {
												'b38: {
													v279 = bsl_r(v260, add_r(v246, splat(1u32 as u32)), v246);
													v280 = lo::<8, 16>(v245);
													v282 = ceq_r(v280, splat(0u32 as u32));
													v283 = and_r(v260, v282);
													v284 = bic_r(v260, v283);
													v285 = any(&v284);
													if v285 {
														v288 = sub_r(v280, splat(1u32 as u32));
														v289 = b1_clif_f16_get(cx, fp.wrapping_add(11776), v284[0], v284[1], v284[2], v284[3], v284[4], v284[5], v284[6], v284[7], 0u32, v288[0], v288[1], v288[2], v288[3], v288[4], v288[5], v288[6], v288[7]);
														v292 = eq64(and_r(v289, splat64(1u64 as u64)), splat64(0u64 as u64));
														v293 = and_r(v284, v292);
														v295 = bsl_w(v293, cat_w(v288, R([vdupq_n_u32(0); 8])), splat64(v188 as u64));
														v296 = orr_r(v283, v293);
														v297 = bic_r(v284, v296);
														v298 = any(&v297);
														if v298 {
															v305 = lo::<8, 16>(shr64(v289, (2u64 as u32) % 64));
															v308 = cge_r(sub_r(v305, splat(1u32 as u32)), v280);
															v309 = and_r(v297, v308);
															v310 = bsl_w(v309, splat64(v188 as u64), v295);
															v311 = orr_r(v296, v309);
															v312 = bic_r(v297, v311);
															v313 = any(&v312);
															if v313 {
																v316 = sub_r(v280, v305);
																v319 = ne64(and_r(v289, splat64(2u64 as u64)), splat64(0u64 as u64));
																v320 = and_r(v312, v319);
																v321 = cat_w(v316, R([vdupq_n_u32(0); 8]));
																v322 = bsl_w(v320, v321, v310);
																v323 = orr_r(v311, v320);
																v324 = bic_r(v312, v323);
																v326 = ceq_r(v316, splat(0u32 as u32));
																v327 = and_r(v324, v326);
																v328 = bsl_w(v327, splat64(v188 as u64), v322);
																v329 = orr_r(v323, v327);
																v330 = bic_r(v324, v329);
																v332 = bsl_w(v330, orr_r(splat64(v256 as u64), v321), v328);
																v301 = v332;
																break 'b38;
															} else {
																v301 = v310;
																break 'b38;
															}
														} else {
															v301 = v295;
															break 'b38;
														}
													} else {
														v301 = splat64(v188 as u64);
														break 'b38;
													}
												}
												v302 = bsl_w(v260, v301, v245);
												(v272, v273, v274, v275) = (v248, v302, v279, v247);
												break 'b31;
											} else {
												(v272, v273, v274, v275) = (v248, v245, v246, v247);
												break 'b31;
											}
										}
									}
									v276 = bic_r(v260, v272);
									(v244, v245, v246, v247, v248) = (v276, v273, v274, v275, v272);
									continue 'l21;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v251 = bic_r(v148, v248);
						v254 = bsl_r(v148, bsl_r(v251, (lo::<8, 16>(v245)), v247), v142);
						v193 = v254;
						break 'b16;
					}
				} else {
					v193 = v142;
					break 'b16;
				}
			}
			stj_u32(v76, v193, |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `parent_group`'s chunk of every lane: its next region.
unsafe fn b0_parent_group_f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_parent_group_f0(cx, st),
		1 => b0_parent_group_f1(cx, st),
		_ => 4294967295,
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn parent_group_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 128]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 29872 + 29184);
	let states = frames.add(n.div_ceil(32) as usize * 29184 + 29184);
	for c in 0..n.div_ceil(32) as usize {
		let fp = frames.add(c * 29184);
		
		(states.add(c * 688) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(32) as usize {
			let lid0 = (c * 32) as u32;
			let st = states.add(c * 688);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 29184), tg, argv };
			let next = if lid0 + 32 <= n { b0_parent_group_f(cx, st) } else { b0_parent_group_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}
