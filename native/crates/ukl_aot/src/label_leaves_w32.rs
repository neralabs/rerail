//! `label_leaves` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `tape_number`, called.
#[inline(never)]
unsafe extern "C" fn b1_tape_number(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v11: R<8>;
	let mut v24: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: R<8>;
	let mut v41: u32;
	let mut v42: R<8>;
	let mut v47: u32;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: R<16>;
	let mut v55: R<8>;
	let mut v58: R<8>;
	let mut v63: u32;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: bool;
	let mut v72: i32;
	let mut v73: bool;
	let mut v76: R<8>;
	let mut v85: u32;
	let mut v83: u32;
	let mut v94: u32;
	let mut v92: u32;
	let mut v95: R<8>;
	let mut v96: u64;
	let mut v98: R<16>;
	let mut v102: R<8>;
	let mut v103: R<16>;
	let mut v106: R<16>;
	let mut v108: u64;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v113: R<16>;
	let mut v117: R<8>;
	let mut v118: R<16>;
	let mut v121: R<16>;
	let mut v123: R<8>;
	let mut v132: u32;
	let mut v130: u32;
	let mut v135: R<8>;
	let mut v137: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v141: R<8>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: bool;
	let mut v149: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: u64;
	let mut v156: R<16>;
	let mut v159: R<8>;
	let mut v172: R<16>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v166: u64;
	let mut v168: R<16>;
	let mut v179: R<8>;
	let mut v180: R<16>;
	let mut v175: R<8>;
	let mut v185: R<16>;
	let mut v196: R<8>;
	let mut v197: R<16>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v192: R<16>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v203: bool;
	let mut v208: R<8>;
	let mut v209: R<8>;
	let mut v210: bool;
	let mut v205: R<8>;
	let mut v213: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v222: R<16>;
	let mut v223: R<16>;
	let mut v226: R<16>;
	let mut v228: R<16>;
	let mut v230: R<16>;
	let mut v234: R<16>;
	let mut v235: R<8>;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v248: R<8>;
	let mut v251: R<8>;
	let mut v261: u32;
	let mut v259: u32;
	let mut v263: u32;
	let mut v266: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v272: R<16>;
	let mut v276: R<16>;
	let mut v295: R<8>;
	let mut v296: R<16>;
	let mut v279: R<8>;
	let mut v281: R<8>;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v285: R<8>;
	let mut v290: R<16>;
	let mut v299: u64;
	let mut v306: u64;
	let mut v304: u64;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v318: u32;
	let mut v316: u32;
	let mut v322: R<8>;
	'b5: {
		v11 = k;
		v24 = 0u64;
		v32 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v32 as u64) as *mut u8, 152);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v35 = v32.wrapping_add(16u64);
		v36 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v41 = (((v35.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = mul_r(v36, splat(v41 as u32));
		v47 = (((v35.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = add_r(v42, splat(v47 as u32));
		v49 = and_r(a1, splat(1023u32 as u32));
		v50 = cat_w(v48, R([vdupq_n_u32(0); 8]));
		v55 = lda_u8(add64(splat64(v34 as u64), add64(v50, cat_w(v49, R([vdupq_n_u32(0); 8])))), v11);
		v58 = lo::<8, 16>(and_r(cat_w(v55, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v63 = (((v35.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v65 = clt_r(v58, splat(v63 as u32));
		v66 = and_r(v11, v65);
		v67 = bic_r(v11, v66);
		v68 = any(&v67);
		if v68 {
			'b6: {
				v72 = (words8(and_r(bsl_r(v67, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v67) & 31] as i32);
				v73 = (v72 != 0);
				if v73 {
					v85 = 16u32;
					break 'b6;
				} else {
					v83 = (((v35.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v85 = v83;
					break 'b6;
				}
			}
			'b9: {
				if v73 {
					v94 = 16u32;
					break 'b9;
				} else {
					v92 = (((v35.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = v92;
					break 'b9;
				}
			}
			'b12: {
				v95 = mul_r(v36, splat(4u32 as u32));
				v96 = (v94 as u64);
				v98 = add64(splat64(v96 as u64), cat_w(v95, R([vdupq_n_u32(0); 8])));
				if v68 {
					v102 = ld_u32((0u64.wrapping_add((v96 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v67, v95), 1);
					v103 = cat_w(v102, R([vdupq_n_u32(0); 8]));
					v106 = v103;
					break 'b12;
				} else {
					v106 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v108 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v110 = lo::<8, 16>(and_r(v106, splat64(v108 as u64)));
				v111 = add_r(v95, splat(4u32 as u32));
				v113 = add64(splat64(v96 as u64), cat_w(v111, R([vdupq_n_u32(0); 8])));
				if v68 {
					v117 = ld_u32((0u64.wrapping_add((v96 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v67, v111), 1);
					v118 = cat_w(v117, R([vdupq_n_u32(0); 8]));
					v121 = v118;
					break 'b15;
				} else {
					v121 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b18: {
				v123 = lo::<8, 16>(and_r(v121, splat64(v108 as u64)));
				if v73 {
					v132 = 16u32;
					break 'b18;
				} else {
					v130 = (((v35.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b18;
				}
			}
			'b23: {
				v135 = sub_r(splat(v132.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v95);
				v137 = clt_r(splat(4u32 as u32), v135);
				v138 = bic_r(v67, v137);
				v139 = bsl_r(v138, v135, splat(4u32 as u32));
				v141 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v143 = ceq_r(v141, splat(0u32 as u32));
				v144 = bic_r(v67, v143);
				v145 = any(&v144);
				if v145 {
					'b26: {
						v149 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v141, splat(1u32 as u32))));
						v151 = clt_r(v149, v123);
						v152 = bic_r(v144, v151);
						v153 = bsl_r(v152, v123, v149);
						v154 = (v85 as u64);
						v156 = add64(splat64(v154 as u64), cat_w(v153, R([vdupq_n_u32(0); 8])));
						if v145 {
							if v145 {
								v179 = ld_u16((0u64.wrapping_add((v154 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v144, v153), 1);
								v180 = cat_w(v179, R([vdupq_n_u32(0); 8]));
								v172 = v180;
								break 'b26;
							} else {
								v172 = splat64(v24 as u64);
								break 'b26;
							}
						} else {
							v172 = splat64(v24 as u64);
							break 'b26;
						}
					}
					v175 = bsl_r(v144, (lo::<8, 16>(and_r(v172, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v159 = v175;
					break 'b23;
				} else {
					v159 = splat(0u32 as u32);
					break 'b23;
				}
			}
			'b31: {
				v161 = add_r(v110, mul_r(splat(2u32 as u32), v141));
				v163 = clt_r(v161, v123);
				v164 = bic_r(v67, v163);
				v165 = bsl_r(v164, v123, v161);
				v166 = (v85 as u64);
				v168 = add64(splat64(v166 as u64), cat_w(v165, R([vdupq_n_u32(0); 8])));
				if v68 {
					if v68 {
						v196 = ld_u16((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v67, v165), 1);
						v197 = cat_w(v196, R([vdupq_n_u32(0); 8]));
						v185 = v197;
						break 'b31;
					} else {
						v185 = splat64(v24 as u64);
						break 'b31;
					}
				} else {
					v185 = splat64(v24 as u64);
					break 'b31;
				}
			}
			v187 = lo::<8, 16>(and_r(v185, splat64(65535u64 as u64)));
			v189 = add_r(v110, mul_r(splat(2u32 as u32), v139));
			v192 = mul64(cat_w(and_r(a1, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v200, v201, v202) = (v67, v159, v159);
			'l32: loop {
				'b37: {
					v203 = any(&v200);
					if v203 {
						v208 = clt_r(v201, v187);
						v209 = and_r(v200, v208);
						v210 = any(&v209);
						if v210 {
							v213 = add_r(v189, v201);
							v215 = clt_r(v213, v123);
							v216 = bic_r(v209, v215);
							v217 = bsl_r(v216, v123, v213);
							v222 = ld_u64((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v209, v217), 1);
							v223 = orr_r(v222, splat64(9259542123273814144u64 as u64));
							v226 = sub64(v223, and_r(v192, splat64(((!9259542123273814144u64)) as u64)));
							v228 = and_r(mvn_r(v222), v192);
							v230 = mvn_r(eor_r(v222, v192));
							v234 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v228, and_r(v230, mvn_r(v226))));
							v235 = sub_r(v187, v201);
							v237 = cge_r(v235, splat(8u32 as u32));
							v238 = bic_r(v209, v237);
							v244 = bsl_w(v238, and_r(v234, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v235), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v234);
							v245 = { let w0 = l64(v244); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
							v248 = bsl_r(v209, add_r(v202, (lo::<8, 16>(v245))), v202);
							if v210 {
								v251 = add_r(v201, splat(8u32 as u32));
								(v200, v201, v202) = (v209, v251, v248);
								continue 'l32;
							} else {
								v205 = v248;
								break 'b37;
							}
						} else {
							v205 = v202;
							break 'b37;
						}
					} else {
						v205 = v202;
						break 'b37;
					}
				}
				'b42: {
					if v73 {
						v261 = 16u32;
						break 'b42;
					} else {
						v259 = (((v35.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v261 = v259;
						break 'b42;
					}
				}
				'b47: {
					v263 = (v261.wrapping_shr(16u32 as u32) & 15u32);
					v266 = add_r(v110, mul_r(splat(2u32 as u32), sub_r(v139, splat(1u32 as u32))));
					v268 = clt_r(v266, v123);
					v269 = bic_r(v67, v268);
					v270 = bsl_r(v269, v123, v266);
					v272 = add64(splat64(v166 as u64), cat_w(v270, R([vdupq_n_u32(0); 8])));
					if v68 {
						if v68 {
							v295 = ld_u16((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v67, v270), 1);
							v296 = cat_w(v295, R([vdupq_n_u32(0); 8]));
							v276 = v296;
							break 'b47;
						} else {
							v276 = splat64(v24 as u64);
							break 'b47;
						}
					} else {
						v276 = splat64(v24 as u64);
						break 'b47;
					}
				}
				'b50: {
					v279 = add_r(v189, (lo::<8, 16>(and_r(v276, splat64(65535u64 as u64)))));
					v281 = add_r(v279, mul_r(v205, splat(v263 as u32)));
					v283 = clt_r(v281, v123);
					v284 = bic_r(v67, v283);
					v285 = bsl_r(v284, v123, v281);
					v290 = ld_u64((0u64.wrapping_add((v166 as u64)).wrapping_add((v34 as u64))) as *const u8, ix_on(v67, v285), 1);
					if ((v263 >= 8u32)) {
						v299 = (!0u64);
						v306 = v299;
						break 'b50;
					} else {
						v304 = 1u64.wrapping_shl(((v263.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v306 = v304;
						break 'b50;
					}
				}
				'b53: {
					v308 = lo::<8, 16>(and_r(v290, splat64(v306 as u64)));
					v309 = sub_r(v58, splat(v63 as u32));
					if v73 {
						v318 = 16u32;
						break 'b53;
					} else {
						v316 = (((v35.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v318 = v316;
						break 'b53;
					}
				}
				v322 = bsl_r(v67, add_r(add_r(splat(v63 as u32), mul_r(v309, splat(v318 as u32))), v308), v58);
				v76 = v322;
				break 'b5;
			}
		} else {
			v76 = v58;
			break 'b5;
		}
	}
	return v76;
}

/// `tape_next`, called.
#[inline(never)]
unsafe extern "C" fn b2_tape_next(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v6: R<8>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: R<8>;
	let mut v24: R<8>;
	let mut v25: u64;
	let mut v26: R<8>;
	let mut v27: bool;
	let mut v29: R<8>;
	let mut v30: R<16>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v36: R<16>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v39: bool;
	let mut v74: R<8>;
	let mut v75: R<16>;
	let mut v43: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<16>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: bool;
	let mut v76: bool;
	let mut v54: R<8>;
	let mut v57: R<8>;
	let mut v58: R<8>;
	let mut v59: R<16>;
	let mut v60: R<16>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<16>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v71: R<16>;
	let mut v84: u64;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v92: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: bool;
	let mut v78: R<8>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: bool;
	let mut v100: R<8>;
	let mut v101: R<16>;
	let mut v104: R<8>;
	let mut v105: R<8>;
	let mut v107: R<16>;
	let mut v108: R<8>;
	let mut v109: R<8>;
	let mut v110: bool;
	let mut v113: R<16>;
	let mut v147: R<16>;
	let mut v150: R<8>;
	let mut v151: R<8>;
	let mut v152: bool;
	let mut v155: R<8>;
	let mut v117: R<8>;
	let mut v120: R<8>;
	let mut v121: R<8>;
	let mut v122: R<16>;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: bool;
	let mut v114: R<16>;
	let mut v158: R<8>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v166: R<8>;
	let mut v128: R<8>;
	let mut v131: R<8>;
	let mut v132: R<8>;
	let mut v133: R<16>;
	let mut v134: R<16>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<16>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v144: R<16>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: R<8>;
	let mut v175: i32;
	let mut v176: bool;
	let mut v185: u32;
	let mut v183: u32;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<16>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v202: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v207: R<8>;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v225: u32;
	let mut v223: u32;
	let mut v227: R<8>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v238: R<8>;
	'b5: {
		v6 = k;
		v16 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v16 as u64) as *mut u8, 152);
		v18 = (((v16 as u64)) as *const u64).read_unaligned();
		v19 = v16.wrapping_add(16u64);
		v20 = (fp as u64).wrapping_add(8);
		v21 = (((v20 as u64)) as *const u64).read_unaligned();
		v23 = ceq_r(a1, splat(0u32 as u32));
		v24 = and_r(v6, v23);
		v25 = (4294967295u32 as u64);
		v26 = bic_r(v6, v24);
		v27 = any(&v26);
		if v27 {
			v29 = sub_r(a1, splat(1u32 as u32));
			v30 = b11_clif_f16_get(cx, fp.wrapping_add(15360), v26[0], v26[1], v26[2], v26[3], v26[4], v26[5], v26[6], v26[7], v18, v19, v21, 0u32, v29[0], v29[1], v29[2], v29[3], v29[4], v29[5], v29[6], v29[7]);
			v33 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v34 = and_r(v26, v33);
			v36 = bsl_w(v34, cat_w(v29, R([vdupq_n_u32(0); 8])), splat64(v25 as u64));
			v37 = orr_r(v24, v34);
			v38 = bic_r(v26, v37);
			v39 = any(&v38);
			if v39 {
				v43 = lo::<8, 16>(shr64(v30, (2u64 as u32) % 64));
				v46 = cge_r(sub_r(v43, splat(1u32 as u32)), a1);
				v47 = and_r(v38, v46);
				v48 = bsl_w(v47, splat64(v25 as u64), v36);
				v49 = orr_r(v37, v47);
				v50 = bic_r(v38, v49);
				v51 = any(&v50);
				if v51 {
					v54 = sub_r(a1, v43);
					v57 = ne64(and_r(v30, splat64(2u64 as u64)), splat64(0u64 as u64));
					v58 = and_r(v50, v57);
					v59 = cat_w(v54, R([vdupq_n_u32(0); 8]));
					v60 = bsl_w(v58, v59, v48);
					v61 = orr_r(v49, v58);
					v62 = bic_r(v50, v61);
					v64 = ceq_r(v54, splat(0u32 as u32));
					v65 = and_r(v62, v64);
					v66 = bsl_w(v65, splat64(v25 as u64), v60);
					v67 = orr_r(v61, v65);
					v68 = bic_r(v62, v67);
					v71 = bsl_w(v68, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v59), v66);
					(v74, v75) = (v6, v71);
					break 'b5;
				} else {
					(v74, v75) = (v6, v48);
					break 'b5;
				}
			} else {
				(v74, v75) = (v6, v36);
				break 'b5;
			}
		} else {
			(v74, v75) = (v6, splat64(v25 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v76 = any(&v74);
			if v76 {
				v84 = 1u64.wrapping_shl(32u64 as u32);
				v87 = ne64(and_r(v75, splat64(v84 as u64)), splat64(0u64 as u64));
				v88 = and_r(v74, v87);
				v89 = any(&v88);
				if v89 {
					'b19: {
						v92 = lo::<8, 16>(v75);
						v94 = ceq_r(v92, splat(0u32 as u32));
						v95 = and_r(v88, v94);
						v96 = bic_r(v88, v95);
						v97 = any(&v96);
						if v97 {
							v100 = sub_r(v92, splat(1u32 as u32));
							v101 = b11_clif_f16_get(cx, fp.wrapping_add(15360), v96[0], v96[1], v96[2], v96[3], v96[4], v96[5], v96[6], v96[7], v18, v19, v21, 0u32, v100[0], v100[1], v100[2], v100[3], v100[4], v100[5], v100[6], v100[7]);
							v104 = eq64(and_r(v101, splat64(1u64 as u64)), splat64(0u64 as u64));
							v105 = and_r(v96, v104);
							v107 = bsl_w(v105, cat_w(v100, R([vdupq_n_u32(0); 8])), splat64(v25 as u64));
							v108 = orr_r(v95, v105);
							v109 = bic_r(v96, v108);
							v110 = any(&v109);
							if v110 {
								v117 = lo::<8, 16>(shr64(v101, (2u64 as u32) % 64));
								v120 = cge_r(sub_r(v117, splat(1u32 as u32)), v92);
								v121 = and_r(v109, v120);
								v122 = bsl_w(v121, splat64(v25 as u64), v107);
								v123 = orr_r(v108, v121);
								v124 = bic_r(v109, v123);
								v125 = any(&v124);
								if v125 {
									v128 = sub_r(v92, v117);
									v131 = ne64(and_r(v101, splat64(2u64 as u64)), splat64(0u64 as u64));
									v132 = and_r(v124, v131);
									v133 = cat_w(v128, R([vdupq_n_u32(0); 8]));
									v134 = bsl_w(v132, v133, v122);
									v135 = orr_r(v123, v132);
									v136 = bic_r(v124, v135);
									v138 = ceq_r(v128, splat(0u32 as u32));
									v139 = and_r(v136, v138);
									v140 = bsl_w(v139, splat64(v25 as u64), v134);
									v141 = orr_r(v135, v139);
									v142 = bic_r(v136, v141);
									v144 = bsl_w(v142, orr_r(splat64(v84 as u64), v133), v140);
									v113 = v144;
									break 'b19;
								} else {
									v113 = v122;
									break 'b19;
								}
							} else {
								v113 = v107;
								break 'b19;
							}
						} else {
							v113 = splat64(v25 as u64);
							break 'b19;
						}
					}
					v114 = bsl_w(v88, v113, v75);
					(v74, v75) = (v88, v114);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v78 = lo::<8, 16>(v75);
			v80 = ceq_r(v78, splat(4294967295u32 as u32));
			v81 = bic_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b25: {
					v147 = b11_clif_f16_get(cx, fp.wrapping_add(14336), v81[0], v81[1], v81[2], v81[3], v81[4], v81[5], v81[6], v81[7], v18, v19, v21, 0u32, v78[0], v78[1], v78[2], v78[3], v78[4], v78[5], v78[6], v78[7]);
					v150 = ne64(and_r(v147, splat64(1u64 as u64)), splat64(0u64 as u64));
					v151 = bic_r(v81, v150);
					v152 = any(&v151);
					if v152 {
						v158 = lo::<8, 16>(shr64(v147, (1u64 as u32) % 64));
						v160 = clt_r(v158, splat(1u32 as u32));
						v161 = bic_r(v151, v160);
						v163 = bsl_r(v151, bsl_r(v161, v158, splat(1u32 as u32)), splat(1u32 as u32));
						v166 = v163;
						break 'b25;
					} else {
						v166 = splat(1u32 as u32);
						break 'b25;
					}
				}
				'b28: {
					v167 = add_r(v78, v166);
					v168 = add_r(v78, splat(1u32 as u32));
					v170 = clt_r(v167, v168);
					v171 = bic_r(v81, v170);
					v172 = bsl_r(v171, v167, v168);
					v175 = (words8(and_r(bsl_r(v81, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v81) & 31] as i32);
					v176 = (v175 != 0);
					if v176 {
						v185 = 16u32;
						break 'b28;
					} else {
						v183 = (((v19.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v185 = v183;
						break 'b28;
					}
				}
				'b31: {
					v187 = clt_r(v172, splat(v185 as u32));
					v188 = bic_r(v81, v187);
					v189 = bsl_r(v188, splat(v185 as u32), v172);
					v191 = clt_r(v189, v168);
					v192 = bic_r(v81, v191);
					v193 = bsl_r(v192, v189, v168);
					v194 = b11_clif_f16_get(cx, fp.wrapping_add(16384), v81[0], v81[1], v81[2], v81[3], v81[4], v81[5], v81[6], v81[7], v18, v19, v21, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
					v197 = ne64(and_r(v194, splat64(1u64 as u64)), splat64(0u64 as u64));
					v198 = bic_r(v81, v197);
					v199 = any(&v198);
					if v199 {
						v202 = lo::<8, 16>(shr64(v194, (1u64 as u32) % 64));
						v204 = clt_r(v202, splat(1u32 as u32));
						v205 = bic_r(v198, v204);
						v207 = bsl_r(v198, bsl_r(v205, v202, splat(1u32 as u32)), splat(1u32 as u32));
						v210 = v207;
						break 'b31;
					} else {
						v210 = splat(1u32 as u32);
						break 'b31;
					}
				}
				'b34: {
					v211 = add_r(a1, v210);
					v212 = add_r(a1, splat(1u32 as u32));
					v214 = clt_r(v211, v212);
					v215 = bic_r(v81, v214);
					v216 = bsl_r(v215, v211, v212);
					if v176 {
						v225 = 16u32;
						break 'b34;
					} else {
						v223 = (((v19.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v225 = v223;
						break 'b34;
					}
				}
				v227 = clt_r(v216, splat(v225 as u32));
				v228 = bic_r(v81, v227);
				v229 = bsl_r(v228, splat(v225 as u32), v216);
				v231 = clt_r(v229, v212);
				v232 = bic_r(v81, v231);
				v233 = bsl_r(v232, v229, v212);
				v235 = clt_r(v233, v193);
				v236 = bic_r(v81, v235);
				v238 = bsl_r(v81, bsl_r(v236, splat(4294967295u32 as u32), v233), splat(4294967295u32 as u32));
				v155 = v238;
				break 'b22;
			} else {
				v155 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v155;
	}
}

/// `tape_size`, called.
#[inline(never)]
unsafe extern "C" fn b3_tape_size(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v4: u32;
	let mut v5: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: bool;
	let mut v17: R<8>;
	let mut v18: u32;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<8>;
	let mut v25: R<8>;
	v0 = k;
	v4 = 0u32;
	v5 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v5 as u64) as *mut u8, 152);
	v7 = (((v5 as u64)) as *const u64).read_unaligned();
	v8 = v5.wrapping_add(16u64);
	v9 = (fp as u64).wrapping_add(8);
	v10 = (((v9 as u64)) as *const u64).read_unaligned();
	(v12, v13, v14) = (v0, v0, splat(v4 as u32));
	'l1: loop {
		v15 = any(&v12);
		if v15 {
			v17 = iota(cx.lid0 % 32);
			v18 = (words8(v17)[first(&v12) & 31] as u32);
			v20 = ceq_r(v17, splat(v18 as u32));
			v21 = and_r(v12, v20);
			v22 = (words8(a1)[first(&v21) & 31] as u32);
			v23 = b16_clif_tape_size(cx, fp.wrapping_add(5632), v21[0], v21[1], v21[2], v21[3], v21[4], v21[5], v21[6], v21[7], v7, v8, v10, v22);
			v24 = bsl_r(v21, splat(v23 as u32), v14);
			v25 = bic_r(v12, v21);
			(v12, v13, v14) = (v25, v21, v24);
			continue 'l1;
		} else {
			return v14;
		}
	}
}

/// `tape_end_of`, called.
#[inline(never)]
unsafe extern "C" fn b4_tape_end_of(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v2: R<8>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<16>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: bool;
	let mut v24: R<8>;
	let mut v26: R<8>;
	let mut v27: R<8>;
	let mut v29: R<8>;
	let mut v32: R<8>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	let mut v36: R<8>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v43: u32;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 152);
		v12 = (((v10 as u64)) as *const u64).read_unaligned();
		v13 = v10.wrapping_add(16u64);
		v14 = (fp as u64).wrapping_add(8);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = b11_clif_f16_get(cx, fp.wrapping_add(12288), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v12, v13, v15, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v19 = ne64(and_r(v16, splat64(1u64 as u64)), splat64(0u64 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lo::<8, 16>(shr64(v16, (1u64 as u32) % 64));
			v26 = clt_r(v24, splat(1u32 as u32));
			v27 = bic_r(v20, v26);
			v29 = bsl_r(v20, bsl_r(v27, v24, splat(1u32 as u32)), splat(1u32 as u32));
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v33 = add_r(a1, v32);
	v34 = add_r(a1, splat(1u32 as u32));
	v36 = clt_r(v33, v34);
	v37 = bic_r(v2, v36);
	v38 = bsl_r(v37, v33, v34);
	v43 = (((v13.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v45 = clt_r(v38, splat(v43 as u32));
	v46 = bic_r(v2, v45);
	v47 = bsl_r(v46, splat(v43 as u32), v38);
	v49 = clt_r(v47, v34);
	v50 = bic_r(v2, v49);
	return bsl_r(v50, v47, v34);
}

/// `tape_first_child`, called.
#[inline(never)]
unsafe extern "C" fn b5_tape_first_child(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<16>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: bool;
	let mut v23: R<8>;
	let mut v25: R<8>;
	let mut v26: R<8>;
	let mut v28: R<8>;
	let mut v31: R<8>;
	let mut v33: R<8>;
	let mut v34: R<8>;
	'b3: {
		v2 = k;
		v9 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 152);
		v11 = (((v9 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(16u64);
		v13 = (fp as u64).wrapping_add(8);
		v14 = (((v13 as u64)) as *const u64).read_unaligned();
		v15 = b11_clif_f16_get(cx, fp.wrapping_add(12288), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v11, v12, v14, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v18 = ne64(and_r(v15, splat64(1u64 as u64)), splat64(0u64 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lo::<8, 16>(shr64(v15, (1u64 as u32) % 64));
			v25 = clt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v19, v25);
			v28 = bsl_r(v19, bsl_r(v26, v23, splat(1u32 as u32)), splat(1u32 as u32));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v33 = cgt_r(v31, splat(1u32 as u32));
	v34 = bic_r(v2, v33);
	return bsl_r(v34, splat(4294967295u32 as u32), add_r(a1, splat(1u32 as u32)));
}

/// `tape_flags`, called.
#[inline(never)]
unsafe extern "C" fn b6_tape_flags(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v4: R<16>;
	let mut v6: R<8>;
	v0 = k;
	v4 = b9_tape_code(cx, fp.wrapping_add(5632), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
}

/// `tape_next_in`, called.
#[inline(never)]
unsafe extern "C" fn b7_tape_next_in(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a2_4: uint32x4_t, a2_5: uint32x4_t, a2_6: uint32x4_t, a2_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3, a2_4, a2_5, a2_6, a2_7]);
	let mut v2: R<8>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<16>;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: bool;
	let mut v26: R<8>;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v31: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v38: R<8>;
	let mut v39: R<8>;
	let mut v40: R<8>;
	let mut v45: u32;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v12 as u64) as *mut u8, 152);
		v14 = (((v12 as u64)) as *const u64).read_unaligned();
		v15 = v12.wrapping_add(16u64);
		v16 = (fp as u64).wrapping_add(8);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		v18 = b11_clif_f16_get(cx, fp.wrapping_add(15360), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v14, v15, v17, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v21 = ne64(and_r(v18, splat64(1u64 as u64)), splat64(0u64 as u64));
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			v26 = lo::<8, 16>(shr64(v18, (1u64 as u32) % 64));
			v28 = clt_r(v26, splat(1u32 as u32));
			v29 = bic_r(v22, v28);
			v31 = bsl_r(v22, bsl_r(v29, v26, splat(1u32 as u32)), splat(1u32 as u32));
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v35 = add_r(a1, v34);
	v36 = add_r(a1, splat(1u32 as u32));
	v38 = clt_r(v35, v36);
	v39 = bic_r(v2, v38);
	v40 = bsl_r(v39, v35, v36);
	v45 = (((v15.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v47 = clt_r(v40, splat(v45 as u32));
	v48 = bic_r(v2, v47);
	v49 = bsl_r(v48, splat(v45 as u32), v40);
	v51 = clt_r(v49, v36);
	v52 = bic_r(v2, v51);
	v53 = bsl_r(v52, v49, v36);
	v55 = clt_r(v53, a2);
	v56 = bic_r(v2, v55);
	return bsl_r(v56, splat(4294967295u32 as u32), v53);
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe extern "C" fn b8_tape_siblings_end(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v5: R<8>;
	let mut v7: R<8>;
	let mut v8: R<8>;
	let mut v9: bool;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v15: R<8>;
	'b3: {
		v0 = k;
		v5 = b10_tape_parent(cx, fp.wrapping_add(6144), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v7 = ceq_r(v5, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b4_tape_end_of(cx, fp.wrapping_add(6144), v8[0], v8[1], v8[2], v8[3], v8[4], v8[5], v8[6], v8[7], a0, v5[0], v5[1], v5[2], v5[3], v5[4], v5[5], v5[6], v5[7]);
			v12 = bsl_r(v8, v11, splat(0u32 as u32));
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v15;
}

/// `tape_code`, called.
#[inline(never)]
unsafe extern "C" fn b9_tape_code(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v5: u64;
	let mut v7: u32;
	let mut v10: u64;
	let mut v11: R<8>;
	v0 = k;
	v5 = (((a0 as u64)) as *const u64).read_unaligned();
	v7 = (((a0.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
	v10 = v5.wrapping_add(((((v7 as i32)) as u64)));
	v11 = b1_tape_number(cx, fp.wrapping_add(5632), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
	return add64(splat64(v10 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
}

/// `tape_parent`, called.
#[inline(never)]
unsafe extern "C" fn b10_tape_parent(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v4: R<8>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: u64;
	let mut v21: R<8>;
	let mut v22: bool;
	let mut v24: R<8>;
	let mut v25: R<16>;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v31: R<16>;
	let mut v32: R<8>;
	let mut v33: R<8>;
	let mut v34: bool;
	let mut v69: R<8>;
	let mut v70: R<16>;
	let mut v38: R<8>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v43: R<16>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v46: bool;
	let mut v71: bool;
	let mut v49: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: R<16>;
	let mut v55: R<16>;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<16>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v66: R<16>;
	let mut v75: u64;
	let mut v78: R<8>;
	let mut v79: R<8>;
	let mut v80: bool;
	let mut v83: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v91: R<8>;
	let mut v92: R<16>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v98: R<16>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v104: R<16>;
	let mut v108: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: R<16>;
	let mut v114: R<8>;
	let mut v115: R<8>;
	let mut v116: bool;
	let mut v105: R<16>;
	let mut v119: R<8>;
	let mut v122: R<8>;
	let mut v123: R<8>;
	let mut v124: R<16>;
	let mut v125: R<16>;
	let mut v126: R<8>;
	let mut v127: R<8>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v131: R<16>;
	let mut v132: R<8>;
	let mut v133: R<8>;
	let mut v135: R<16>;
	'b5: {
		v4 = k;
		v11 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v11 as u64) as *mut u8, 152);
		v13 = (((v11 as u64)) as *const u64).read_unaligned();
		v14 = v11.wrapping_add(16u64);
		v15 = (fp as u64).wrapping_add(8);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v18 = ceq_r(a1, splat(0u32 as u32));
		v19 = and_r(v4, v18);
		v20 = (4294967295u32 as u64);
		v21 = bic_r(v4, v19);
		v22 = any(&v21);
		if v22 {
			v24 = sub_r(a1, splat(1u32 as u32));
			v25 = b11_clif_f16_get(cx, fp.wrapping_add(13312), v21[0], v21[1], v21[2], v21[3], v21[4], v21[5], v21[6], v21[7], v13, v14, v16, 0u32, v24[0], v24[1], v24[2], v24[3], v24[4], v24[5], v24[6], v24[7]);
			v28 = eq64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = and_r(v21, v28);
			v31 = bsl_w(v29, cat_w(v24, R([vdupq_n_u32(0); 8])), splat64(v20 as u64));
			v32 = orr_r(v19, v29);
			v33 = bic_r(v21, v32);
			v34 = any(&v33);
			if v34 {
				v38 = lo::<8, 16>(shr64(v25, (2u64 as u32) % 64));
				v41 = cge_r(sub_r(v38, splat(1u32 as u32)), a1);
				v42 = and_r(v33, v41);
				v43 = bsl_w(v42, splat64(v20 as u64), v31);
				v44 = orr_r(v32, v42);
				v45 = bic_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v49 = sub_r(a1, v38);
					v52 = ne64(and_r(v25, splat64(2u64 as u64)), splat64(0u64 as u64));
					v53 = and_r(v45, v52);
					v54 = cat_w(v49, R([vdupq_n_u32(0); 8]));
					v55 = bsl_w(v53, v54, v43);
					v56 = orr_r(v44, v53);
					v57 = bic_r(v45, v56);
					v59 = ceq_r(v49, splat(0u32 as u32));
					v60 = and_r(v57, v59);
					v61 = bsl_w(v60, splat64(v20 as u64), v55);
					v62 = orr_r(v56, v60);
					v63 = bic_r(v57, v62);
					v66 = bsl_w(v63, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v54), v61);
					(v69, v70) = (v4, v66);
					break 'b5;
				} else {
					(v69, v70) = (v4, v43);
					break 'b5;
				}
			} else {
				(v69, v70) = (v4, v31);
				break 'b5;
			}
		} else {
			(v69, v70) = (v4, splat64(v20 as u64));
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v71 = any(&v69);
			if v71 {
				v75 = 1u64.wrapping_shl(32u64 as u32);
				v78 = ne64(and_r(v70, splat64(v75 as u64)), splat64(0u64 as u64));
				v79 = and_r(v69, v78);
				v80 = any(&v79);
				if v80 {
					'b17: {
						v83 = lo::<8, 16>(v70);
						v85 = ceq_r(v83, splat(0u32 as u32));
						v86 = and_r(v79, v85);
						v87 = bic_r(v79, v86);
						v88 = any(&v87);
						if v88 {
							v91 = sub_r(v83, splat(1u32 as u32));
							v92 = b11_clif_f16_get(cx, fp.wrapping_add(13312), v87[0], v87[1], v87[2], v87[3], v87[4], v87[5], v87[6], v87[7], v13, v14, v16, 0u32, v91[0], v91[1], v91[2], v91[3], v91[4], v91[5], v91[6], v91[7]);
							v95 = eq64(and_r(v92, splat64(1u64 as u64)), splat64(0u64 as u64));
							v96 = and_r(v87, v95);
							v98 = bsl_w(v96, cat_w(v91, R([vdupq_n_u32(0); 8])), splat64(v20 as u64));
							v99 = orr_r(v86, v96);
							v100 = bic_r(v87, v99);
							v101 = any(&v100);
							if v101 {
								v108 = lo::<8, 16>(shr64(v92, (2u64 as u32) % 64));
								v111 = cge_r(sub_r(v108, splat(1u32 as u32)), v83);
								v112 = and_r(v100, v111);
								v113 = bsl_w(v112, splat64(v20 as u64), v98);
								v114 = orr_r(v99, v112);
								v115 = bic_r(v100, v114);
								v116 = any(&v115);
								if v116 {
									v119 = sub_r(v83, v108);
									v122 = ne64(and_r(v92, splat64(2u64 as u64)), splat64(0u64 as u64));
									v123 = and_r(v115, v122);
									v124 = cat_w(v119, R([vdupq_n_u32(0); 8]));
									v125 = bsl_w(v123, v124, v113);
									v126 = orr_r(v114, v123);
									v127 = bic_r(v115, v126);
									v129 = ceq_r(v119, splat(0u32 as u32));
									v130 = and_r(v127, v129);
									v131 = bsl_w(v130, splat64(v20 as u64), v125);
									v132 = orr_r(v126, v130);
									v133 = bic_r(v127, v132);
									v135 = bsl_w(v133, orr_r(splat64(v75 as u64), v124), v131);
									v104 = v135;
									break 'b17;
								} else {
									v104 = v113;
									break 'b17;
								}
							} else {
								v104 = v98;
								break 'b17;
							}
						} else {
							v104 = splat64(v20 as u64);
							break 'b17;
						}
					}
					v105 = bsl_w(v79, v104, v70);
					(v69, v70) = (v79, v105);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		return (lo::<8, 16>(v70));
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b11_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let mut v10: R<8>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: R<8>;
	let mut v47: u32;
	let mut v48: R<8>;
	let mut v53: u32;
	let mut v54: R<8>;
	let mut v73: R<8>;
	let mut v62: u32;
	let mut v64: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v70: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v87: u64;
	let mut v94: u64;
	let mut v92: u64;
	let mut v85: R<8>;
	let mut v96: R<8>;
	let mut v97: R<16>;
	let mut v102: R<16>;
	let mut v103: R<16>;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: u32;
	let mut v116: i32;
	let mut v120: R<16>;
	let mut v130: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v135: i32;
	let mut v145: u32;
	let mut v143: u32;
	let mut v146: R<8>;
	let mut v147: u64;
	let mut v149: R<16>;
	let mut v153: R<8>;
	let mut v154: R<16>;
	let mut v157: R<16>;
	let mut v159: u64;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v164: R<16>;
	let mut v168: R<8>;
	let mut v169: R<16>;
	let mut v172: R<16>;
	let mut v174: R<8>;
	let mut v177: i32;
	let mut v178: bool;
	let mut v187: u32;
	let mut v185: u32;
	let mut v190: R<8>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: R<8>;
	let mut v196: R<8>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v200: bool;
	let mut v204: R<8>;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: R<8>;
	let mut v209: u64;
	let mut v211: R<16>;
	let mut v214: R<8>;
	let mut v227: R<16>;
	let mut v216: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: u64;
	let mut v223: R<16>;
	let mut v234: R<8>;
	let mut v235: R<16>;
	let mut v230: R<8>;
	let mut v240: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v242: R<8>;
	let mut v244: R<8>;
	let mut v247: R<16>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v260: R<8>;
	let mut v268: R<8>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v277: R<16>;
	let mut v278: R<16>;
	let mut v281: R<16>;
	let mut v283: R<16>;
	let mut v285: R<16>;
	let mut v289: R<16>;
	let mut v290: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v299: R<16>;
	let mut v300: R<16>;
	let mut v303: R<8>;
	let mut v306: R<8>;
	let mut v316: u32;
	let mut v314: u32;
	let mut v320: u32;
	let mut v323: R<8>;
	let mut v325: R<8>;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v329: R<16>;
	let mut v333: R<16>;
	let mut v352: R<8>;
	let mut v353: R<16>;
	let mut v336: R<8>;
	let mut v338: R<8>;
	let mut v340: R<8>;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v347: R<16>;
	let mut v356: u64;
	let mut v363: u64;
	let mut v361: u64;
	let mut v364: R<16>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v47 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = mul_r(v42, splat(v47 as u32));
		v53 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = add_r(v48, splat(v53 as u32));
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v64 = sub_r(splat(v62 as u32), ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v83 = 16u32;
					break 'b8;
				} else {
					v81 = (((a1.wrapping_add((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v83 = v81;
					break 'b8;
				}
			}
			v85 = add_r(v54, mul_r(v68, splat(v83 as u32)));
			v73 = v85;
			break 'b3;
		}
	}
	'b9: {
		if ((v40 >= 8u32)) {
			v87 = (!0u64);
			v94 = v87;
			break 'b9;
		} else {
			v92 = 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v94 = v92;
			break 'b9;
		}
	}
	'b14: {
		v96 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v40 as u32));
		v97 = cat_w(v73, R([vdupq_n_u32(0); 8]));
		v102 = lda_u64(add64(splat64(a0 as u64), add64(v97, cat_w(v96, R([vdupq_n_u32(0); 8])))), v10);
		v103 = and_r(v102, splat64(v94 as u64));
		v105 = eq64(v103, splat64(v94 as u64));
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v105);
		v108 = any(&v106);
		if v108 {
			'b15: {
				v111 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v112 = 44u32.wrapping_add(v111);
				v116 = (words8(and_r(bsl_r(v106, splat(if ((v112 == 12u32)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v106) & 31] as i32);
				if ((v116 != 0)) {
					v130 = 16u32;
					break 'b15;
				} else {
					v128 = (((a1.wrapping_add((((v112.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = v128;
					break 'b15;
				}
			}
			'b18: {
				v131 = 60u32.wrapping_add(v111);
				v135 = (words8(and_r(bsl_r(v106, splat(if ((v131 == 12u32)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v106) & 31] as i32);
				if ((v135 != 0)) {
					v145 = 16u32;
					break 'b18;
				} else {
					v143 = (((a1.wrapping_add((((v131.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b18;
				}
			}
			'b21: {
				v146 = mul_r(v42, splat(4u32 as u32));
				v147 = (v145 as u64);
				v149 = add64(splat64(v147 as u64), cat_w(v146, R([vdupq_n_u32(0); 8])));
				if v108 {
					v153 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v106, v146), 1);
					v154 = cat_w(v153, R([vdupq_n_u32(0); 8]));
					v157 = v154;
					break 'b21;
				} else {
					v157 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v159 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v161 = lo::<8, 16>(and_r(v157, splat64(v159 as u64)));
				v162 = add_r(v146, splat(4u32 as u32));
				v164 = add64(splat64(v147 as u64), cat_w(v162, R([vdupq_n_u32(0); 8])));
				if v108 {
					v168 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v106, v162), 1);
					v169 = cat_w(v168, R([vdupq_n_u32(0); 8]));
					v172 = v169;
					break 'b24;
				} else {
					v172 = splat64(v26 as u64);
					break 'b24;
				}
			}
			'b27: {
				v174 = lo::<8, 16>(and_r(v172, splat64(v159 as u64)));
				v177 = (words8(and_r(bsl_r(v106, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v106) & 31] as i32);
				v178 = (v177 != 0);
				if v178 {
					v187 = 16u32;
					break 'b27;
				} else {
					v185 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v187 = v185;
					break 'b27;
				}
			}
			'b32: {
				v190 = sub_r(splat(v187.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v146);
				v192 = clt_r(splat(4u32 as u32), v190);
				v193 = bic_r(v106, v192);
				v194 = bsl_r(v193, v190, splat(4u32 as u32));
				v196 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v198 = ceq_r(v196, splat(0u32 as u32));
				v199 = bic_r(v106, v198);
				v200 = any(&v199);
				if v200 {
					'b35: {
						v204 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v196, splat(1u32 as u32))));
						v206 = clt_r(v204, v174);
						v207 = bic_r(v199, v206);
						v208 = bsl_r(v207, v174, v204);
						v209 = (v130 as u64);
						v211 = add64(splat64(v209 as u64), cat_w(v208, R([vdupq_n_u32(0); 8])));
						if v200 {
							if v200 {
								v234 = ld_u16((0u64.wrapping_add((v209 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v208), 1);
								v235 = cat_w(v234, R([vdupq_n_u32(0); 8]));
								v227 = v235;
								break 'b35;
							} else {
								v227 = splat64(v26 as u64);
								break 'b35;
							}
						} else {
							v227 = splat64(v26 as u64);
							break 'b35;
						}
					}
					v230 = bsl_r(v199, (lo::<8, 16>(and_r(v227, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v214 = v230;
					break 'b32;
				} else {
					v214 = splat(0u32 as u32);
					break 'b32;
				}
			}
			'b40: {
				v216 = add_r(v161, mul_r(splat(2u32 as u32), v196));
				v218 = clt_r(v216, v174);
				v219 = bic_r(v106, v218);
				v220 = bsl_r(v219, v174, v216);
				v221 = (v130 as u64);
				v223 = add64(splat64(v221 as u64), cat_w(v220, R([vdupq_n_u32(0); 8])));
				if v108 {
					if v108 {
						v251 = ld_u16((0u64.wrapping_add((v221 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v106, v220), 1);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v240 = v252;
						break 'b40;
					} else {
						v240 = splat64(v26 as u64);
						break 'b40;
					}
				} else {
					v240 = splat64(v26 as u64);
					break 'b40;
				}
			}
			v242 = lo::<8, 16>(and_r(v240, splat64(65535u64 as u64)));
			v244 = add_r(v161, mul_r(splat(2u32 as u32), v194));
			v247 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257) = (v106, v214, v214);
			'l41: loop {
				'b46: {
					v258 = any(&v255);
					if v258 {
						v263 = clt_r(v256, v242);
						v264 = and_r(v255, v263);
						v265 = any(&v264);
						if v265 {
							v268 = add_r(v244, v256);
							v270 = clt_r(v268, v174);
							v271 = bic_r(v264, v270);
							v272 = bsl_r(v271, v174, v268);
							v277 = ld_u64((0u64.wrapping_add((v221 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v264, v272), 1);
							v278 = orr_r(v277, splat64(9259542123273814144u64 as u64));
							v281 = sub64(v278, and_r(v247, splat64(((!9259542123273814144u64)) as u64)));
							v283 = and_r(mvn_r(v277), v247);
							v285 = mvn_r(eor_r(v277, v247));
							v289 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v283, and_r(v285, mvn_r(v281))));
							v290 = sub_r(v242, v256);
							v292 = cge_r(v290, splat(8u32 as u32));
							v293 = bic_r(v264, v292);
							v299 = bsl_w(v293, and_r(v289, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v290), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v289);
							v300 = { let w0 = l64(v299); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
							v303 = bsl_r(v264, add_r(v257, (lo::<8, 16>(v300))), v257);
							if v265 {
								v306 = add_r(v256, splat(8u32 as u32));
								(v255, v256, v257) = (v264, v306, v303);
								continue 'l41;
							} else {
								v260 = v303;
								break 'b46;
							}
						} else {
							v260 = v257;
							break 'b46;
						}
					} else {
						v260 = v257;
						break 'b46;
					}
				}
				'b51: {
					if v178 {
						v316 = 16u32;
						break 'b51;
					} else {
						v314 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v316 = v314;
						break 'b51;
					}
				}
				'b56: {
					v320 = (v316.wrapping_shr(((v111.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v323 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
					v325 = clt_r(v323, v174);
					v326 = bic_r(v106, v325);
					v327 = bsl_r(v326, v174, v323);
					v329 = add64(splat64(v221 as u64), cat_w(v327, R([vdupq_n_u32(0); 8])));
					if v108 {
						if v108 {
							v352 = ld_u16((0u64.wrapping_add((v221 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v106, v327), 1);
							v353 = cat_w(v352, R([vdupq_n_u32(0); 8]));
							v333 = v353;
							break 'b56;
						} else {
							v333 = splat64(v26 as u64);
							break 'b56;
						}
					} else {
						v333 = splat64(v26 as u64);
						break 'b56;
					}
				}
				'b59: {
					v336 = add_r(v244, (lo::<8, 16>(and_r(v333, splat64(65535u64 as u64)))));
					v338 = add_r(v336, mul_r(v260, splat(v320 as u32)));
					v340 = clt_r(v338, v174);
					v341 = bic_r(v106, v340);
					v342 = bsl_r(v341, v174, v338);
					v347 = ld_u64((0u64.wrapping_add((v221 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v106, v342), 1);
					if ((v320 >= 8u32)) {
						v356 = (!0u64);
						v363 = v356;
						break 'b59;
					} else {
						v361 = 1u64.wrapping_shl(((v320.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v363 = v361;
						break 'b59;
					}
				}
				v364 = and_r(v347, splat64(v363 as u64));
				v120 = v364;
				break 'b14;
			}
		} else {
			v120 = splat64(v26 as u64);
			break 'b14;
		}
	}
	return bsl_w(v107, v103, v120);
}

/// `label_leaves_mixed`, called.
#[inline(never)]
unsafe extern "C" fn b12_label_leaves_mixed(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a4: u64, a5: u32, a6: u32) {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v9: R<8>;
	let mut v17: R<8>;
	let mut v23: u64;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: bool;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v45: bool;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u32;
	let mut v71: u64;
	let mut v75: R<8>;
	let mut v76: u64;
	let mut v77: bool;
	let mut v81: u64;
	let mut v108: u64;
	let mut v110: u32;
	let mut v82: u32;
	let mut v85: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u32;
	let mut v121: u64;
	let mut v125: R<8>;
	let mut v126: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u32;
	let mut v127: bool;
	let mut v129: u64;
	let mut v283: u64;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v294: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u64;
	let mut v149: R<8>;
	let mut v150: u64;
	let mut v151: bool;
	let mut v153: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v163: u64;
	let mut v164: u64;
	let mut v166: u32;
	let mut v169: u64;
	let mut v173: R<8>;
	let mut v174: u64;
	let mut v175: bool;
	let mut v177: u64;
	let mut v180: u64;
	let mut v182: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u32;
	let mut v193: u64;
	let mut v197: R<8>;
	let mut v198: u64;
	let mut v199: bool;
	let mut v201: u64;
	let mut v204: u64;
	let mut v206: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u32;
	let mut v217: u64;
	let mut v221: R<8>;
	let mut v222: u64;
	let mut v223: bool;
	let mut v225: u64;
	let mut v228: u64;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u64;
	let mut v238: u32;
	let mut v241: u64;
	let mut v245: R<8>;
	let mut v246: u64;
	let mut v247: bool;
	let mut v249: u64;
	let mut v252: u64;
	let mut v254: u32;
	let mut v259: u64;
	let mut v260: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v269: R<8>;
	let mut v270: u64;
	let mut v271: u64;
	let mut v273: u64;
	v9 = k;
	v17 = R([vdupq_n_u32(0); 8]);
	v23 = 0u64;
	(v35, v36, v37, v38, v39) = (v9, false, v23, v23, v23);
	'l1: loop {
		v40 = any(&v35);
		if v40 {
			v43 = splat(if ((!v36)) { u32::MAX } else { 0 });
			v44 = and_r(v35, v43);
			v45 = any(&v44);
			if v45 {
				'b13: {
					'b8: {
						v48 = (fp as u64).wrapping_add(4352);
						v51 = a0.wrapping_add((((a5 as u64)).wrapping_mul(136u64)));
						core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 136);
						v53 = (fp as u64).wrapping_add(20224);
						core::ptr::copy((v51 as u64) as *const u8, (v53 as u64) as *mut u8, 136);
						v55 = (fp as u64).wrapping_add(35072);
						core::ptr::copy((v51 as u64) as *const u8, (v55 as u64) as *mut u8, 136);
						v57 = (fp as u64).wrapping_add(35196);
						v58 = (((v57 as u64)) as *const u32).read_unaligned();
						v59 = a4.wrapping_add(64u64);
						v60 = (((v59 as u64)) as *const u64).read_unaligned();
						v62 = (((v60.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v62 == v58)) {
							v66 = (((a4 as u64)) as *const u64).read_unaligned();
							v67 = (((v59 as u64)) as *const u64).read_unaligned();
							v69 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v71 = v66.wrapping_sub(((v69 as u64)));
							(v75, v76) = (v17, v71);
							break 'b8;
						} else {
							if ((v62 == 0u32)) {
								v81 = 0u64;
								break 'b13;
							} else {
								(v75, v76) = (v44, v23);
								break 'b8;
							}
						}
					}
					v77 = any(&v75);
					if v77 {
						'b18: {
							v108 = (((v59 as u64)) as *const u64).read_unaligned();
							v110 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v110 == v58)) {
								v115 = (((a4.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v116 = (((v59 as u64)) as *const u64).read_unaligned();
								v118 = (((v116.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v121 = if any(&v75) { v115.wrapping_sub(((v118 as u64))) } else { v76 };
								(v125, v126) = (v17, v121);
								break 'b18;
							} else {
								if ((v110 == 0u32)) {
									v129 = if any(&v75) { 0u64 } else { v76 };
									v81 = v129;
									break 'b13;
								} else {
									(v125, v126) = (v75, v76);
									break 'b18;
								}
							}
						}
						v127 = any(&v125);
						if v127 {
							'b30: {
								v132 = (((v59 as u64)) as *const u64).read_unaligned();
								v134 = (((v132.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v134 == v58)) {
									v139 = (((a4.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v140 = (((v59 as u64)) as *const u64).read_unaligned();
									v142 = (((v140.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v145 = if any(&v125) { v139.wrapping_sub(((v142 as u64))) } else { v126 };
									(v149, v150) = (v17, v145);
									break 'b30;
								} else {
									if ((v134 == 0u32)) {
										v153 = if any(&v125) { 0u64 } else { v126 };
										v81 = v153;
										break 'b13;
									} else {
										(v149, v150) = (v125, v126);
										break 'b30;
									}
								}
							}
							v151 = any(&v149);
							if v151 {
								'b37: {
									v156 = (((v59 as u64)) as *const u64).read_unaligned();
									v158 = (((v156.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v158 == v58)) {
										v163 = (((a4.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v164 = (((v59 as u64)) as *const u64).read_unaligned();
										v166 = (((v164.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v169 = if any(&v149) { v163.wrapping_sub(((v166 as u64))) } else { v150 };
										(v173, v174) = (v17, v169);
										break 'b37;
									} else {
										if ((v158 == 0u32)) {
											v177 = if any(&v149) { 0u64 } else { v150 };
											v81 = v177;
											break 'b13;
										} else {
											(v173, v174) = (v149, v150);
											break 'b37;
										}
									}
								}
								v175 = any(&v173);
								if v175 {
									'b44: {
										v180 = (((v59 as u64)) as *const u64).read_unaligned();
										v182 = (((v180.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v182 == v58)) {
											v187 = (((a4.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v188 = (((v59 as u64)) as *const u64).read_unaligned();
											v190 = (((v188.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v193 = if any(&v173) { v187.wrapping_sub(((v190 as u64))) } else { v174 };
											(v197, v198) = (v17, v193);
											break 'b44;
										} else {
											if ((v182 == 0u32)) {
												v201 = if any(&v173) { 0u64 } else { v174 };
												v81 = v201;
												break 'b13;
											} else {
												(v197, v198) = (v173, v174);
												break 'b44;
											}
										}
									}
									v199 = any(&v197);
									if v199 {
										'b51: {
											v204 = (((v59 as u64)) as *const u64).read_unaligned();
											v206 = (((v204.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v206 == v58)) {
												v211 = (((a4.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v212 = (((v59 as u64)) as *const u64).read_unaligned();
												v214 = (((v212.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v217 = if any(&v197) { v211.wrapping_sub(((v214 as u64))) } else { v198 };
												(v221, v222) = (v17, v217);
												break 'b51;
											} else {
												if ((v206 == 0u32)) {
													v225 = if any(&v197) { 0u64 } else { v198 };
													v81 = v225;
													break 'b13;
												} else {
													(v221, v222) = (v197, v198);
													break 'b51;
												}
											}
										}
										v223 = any(&v221);
										if v223 {
											'b58: {
												v228 = (((v59 as u64)) as *const u64).read_unaligned();
												v230 = (((v228.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v230 == v58)) {
													v235 = (((a4.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v236 = (((v59 as u64)) as *const u64).read_unaligned();
													v238 = (((v236.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v241 = if any(&v221) { v235.wrapping_sub(((v238 as u64))) } else { v222 };
													(v245, v246) = (v17, v241);
													break 'b58;
												} else {
													if ((v230 == 0u32)) {
														v249 = if any(&v221) { 0u64 } else { v222 };
														v81 = v249;
														break 'b13;
													} else {
														(v245, v246) = (v221, v222);
														break 'b58;
													}
												}
											}
											v247 = any(&v245);
											if v247 {
												'b65: {
													v252 = (((v59 as u64)) as *const u64).read_unaligned();
													v254 = (((v252.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v254 == v58)) {
														v259 = (((a4.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v260 = (((v59 as u64)) as *const u64).read_unaligned();
														v262 = (((v260.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v265 = if any(&v245) { v259.wrapping_sub(((v262 as u64))) } else { v246 };
														(v269, v270) = (v17, v265);
														break 'b65;
													} else {
														if ((v254 == 0u32)) {
															v273 = if any(&v245) { 0u64 } else { v246 };
															v81 = v273;
															break 'b13;
														} else {
															(v269, v270) = (v245, v246);
															break 'b65;
														}
													}
												}
												v271 = if any(&v269) { 0u64 } else { v270 };
												v81 = v271;
												break 'b13;
											} else {
												v81 = v246;
												break 'b13;
											}
										} else {
											v81 = v222;
											break 'b13;
										}
									} else {
										v81 = v198;
										break 'b13;
									}
								} else {
									v81 = v174;
									break 'b13;
								}
							} else {
								v81 = v150;
								break 'b13;
							}
						} else {
							v81 = v126;
							break 'b13;
						}
					} else {
						v81 = v76;
						break 'b13;
					}
				}
				v82 = (((v55 as u64)) as *const u32).read_unaligned();
				v85 = if any(&v44) { v81.wrapping_add(((v82 as u64))) } else { v37 };
				v87 = (((a4.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v88 = if any(&v44) { v87 } else { v38 };
				v89 = (fp as u64).wrapping_add(24576);
				v90 = v89.wrapping_add(16u64);
				core::ptr::copy((v53 as u64) as *const u8, (v90 as u64) as *mut u8, 136);
				v92 = (fp as u64).wrapping_add(8704);
				v93 = v92.wrapping_add(16u64);
				core::ptr::copy((v53 as u64) as *const u8, (v93 as u64) as *mut u8, 136);
				v95 = v92.wrapping_add(0u64);
				(((v95 as u64)) as *mut u64).write_unaligned(v85);
				(((v92.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v88);
				v99 = (((v95 as u64)) as *const u64).read_unaligned();
				v100 = if any(&v44) { v99 } else { v39 };
				v101 = (fp as u64).wrapping_add(4360);
				v102 = (((v101 as u64)) as *const u32).read_unaligned();
				v103 = v102.checked_div(32u32).unwrap_or(0);
				v105 = v103.wrapping_add(2u32.wrapping_mul(a5));
				if ((a6 >= v105)) {
					v276 = a6.wrapping_sub(v105);
					v277 = (fp as u64).wrapping_add(4356);
					v278 = (((v277 as u64)) as *const u32).read_unaligned();
					v279 = v276.wrapping_mul(32u32);
					if ((v279 < v278)) {
						'b29: {
							v283 = (fp as u64).wrapping_add(4436);
							v284 = (((v283 as u64)) as *const u32).read_unaligned();
							v287 = v100.wrapping_add(((((v284 as i32)) as u64)));
							v288 = v278.wrapping_sub(v279);
							if ((32u32 < v288)) {
								v294 = 32u32;
								break 'b29;
							} else {
								v294 = v288;
								break 'b29;
							}
						}
						b13_label_leaves_tail(cx, fp.wrapping_add(19968), v44[0], v44[1], v44[2], v44[3], v44[4], v44[5], v44[6], v44[7], v92, v287, v105, v276, v279, v294);
						(v35, v36, v37, v38, v39) = (v44, true, v85, v88, v100);
						continue 'l1;
					} else {
						(v35, v36, v37, v38, v39) = (v44, true, v85, v88, v100);
						continue 'l1;
					}
				} else {
					(v35, v36, v37, v38, v39) = (v44, true, v85, v88, v100);
					continue 'l1;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `label_leaves_tail`, called.
#[inline(never)]
unsafe extern "C" fn b13_label_leaves_tail(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a5: u32, a6: u32, a7: u32, a8: u32) {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a2: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<8>;
	let mut v14: R<8>;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v48: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v49: bool;
	let mut v53: bool;
	let mut v79: R<8>;
	let mut v80: u32;
	let mut v66: u32;
	let mut v81: bool;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: bool;
	let mut v90: u32;
	let mut v91: u64;
	let mut v93: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v115: u32;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v134: R<8>;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: bool;
	let mut v164: R<8>;
	let mut v165: u32;
	let mut v166: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
	let mut v132: R<8>;
	let mut v167: bool;
	let mut v191: u32;
	let mut v192: u32;
	let mut v196: R<8>;
	let mut v197: u32;
	let mut v198: u32;
	let mut v145: u64;
	let mut v149: u32;
	let mut v155: u32;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: bool;
	let mut v199: bool;
	let mut v230: R<8>;
	let mut v231: u32;
	let mut v232: R<8>;
	let mut v158: u32;
	let mut v175: u64;
	let mut v179: u32;
	let mut v185: u32;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: bool;
	let mut v233: bool;
	let mut v256: R<8>;
	let mut v257: u32;
	let mut v258: R<8>;
	let mut v188: u32;
	let mut v207: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v214: bool;
	let mut v221: u32;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: bool;
	let mut v259: bool;
	let mut v282: R<8>;
	let mut v283: u32;
	let mut v284: R<8>;
	let mut v473: u32;
	let mut v224: u32;
	let mut v242: R<8>;
	let mut v247: R<8>;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v285: bool;
	let mut v335: R<8>;
	let mut v336: u32;
	let mut v337: R<8>;
	let mut v386: R<8>;
	let mut v387: u32;
	let mut v388: u32;
	let mut v250: u32;
	let mut v268: R<8>;
	let mut v273: R<8>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v290: bool;
	let mut v338: bool;
	let mut v389: bool;
	let mut v276: u32;
	let mut v293: u32;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<8>;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v343: bool;
	let mut v392: R<8>;
	let mut v393: R<8>;
	let mut v394: bool;
	let mut v302: bool;
	let mut v346: u32;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v351: R<8>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u32;
	let mut v403: u32;
	let mut v405: R<8>;
	let mut v406: R<8>;
	let mut v407: bool;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v313: bool;
	let mut v304: R<8>;
	let mut v355: bool;
	let mut v410: u64;
	let mut v412: u32;
	let mut v415: u64;
	let mut v420: R<8>;
	let mut v421: u32;
	let mut v422: bool;
	let mut v423: R<8>;
	let mut v418: u32;
	let mut v316: R<8>;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v324: bool;
	let mut v308: R<8>;
	let mut v364: R<8>;
	let mut v365: R<8>;
	let mut v366: bool;
	let mut v357: R<8>;
	let mut v424: bool;
	let mut v327: R<8>;
	let mut v330: u32;
	let mut v369: R<8>;
	let mut v372: R<8>;
	let mut v373: R<8>;
	let mut v374: R<8>;
	let mut v375: R<8>;
	let mut v376: R<8>;
	let mut v377: bool;
	let mut v361: R<8>;
	let mut v433: R<8>;
	let mut v434: R<8>;
	let mut v435: bool;
	let mut v426: bool;
	let mut v461: u32;
	let mut v380: R<8>;
	let mut v383: u32;
	let mut v438: u64;
	let mut v442: u16;
	let mut v443: u32;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v447: bool;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v451: R<8>;
	let mut v452: R<8>;
	let mut v453: R<8>;
	let mut v454: R<8>;
	let mut v455: bool;
	let mut v430: u32;
	let mut v458: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 8]);
		v35 = (((a4.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a4.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v38 = (0u32 < v35);
		if v38 {
			v40 = 0u32;
			'l3: loop {
				'b11: {
					v44 = (((a2.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v45 = (v44 & 255u32);
					if ((v45 != 18u32)) {
						if ((v45 != 19u32)) {
							if ((v45 != 21u32)) {
								if ((v45 != 22u32)) {
									v48 = true;
									break 'b4;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v53 = any(&v3);
				if v53 {
					v66 = v40.wrapping_add(1u32);
					if v53 {
						if ((v66 < v35)) {
							v40 = v66;
							continue 'l3;
						} else {
							v48 = false;
							break 'b4;
						}
					} else {
						v48 = false;
						break 'b4;
					}
				} else {
					v48 = false;
					break 'b4;
				}
			}
		} else {
			v48 = false;
			break 'b4;
		}
	}
	v49 = any(&v3);
	if v49 {
		'b19: {
			if v48 {
				(v79, v80) = (v3, 0u32);
				'l18: loop {
					v81 = any(&v79);
					if v81 {
						v84 = splat(if ((v80 < a8)) { u32::MAX } else { 0 });
						v85 = and_r(v79, v84);
						v86 = any(&v85);
						if v86 {
							v90 = b15_tape_number(cx, fp.wrapping_add(25088), v85[0], v85[1], v85[2], v85[3], v85[4], v85[5], v85[6], v85[7], a0, a7.wrapping_add(v80));
							v91 = (fp as u64).wrapping_add(8960);
							v93 = ((v80 as u64)).wrapping_mul(4u64);
							(((v91.wrapping_add(v93) as u64)) as *mut u32).write_unaligned(v90);
							v100 = (((a1.wrapping_add((((((v90 as u64)).wrapping_mul(24u64)) as u64))) as u64)) as *const u64).read_unaligned();
							v101 = (fp as u64).wrapping_add(13056);
							v102 = v101.wrapping_add(v93);
							(((v102 as u64)) as *mut u32).write_unaligned(((v100 as u32)));
							v105 = (fp as u64).wrapping_add(17152);
							v106 = v105.wrapping_add(v93);
							(((v106 as u64)) as *mut u32).write_unaligned(((v100.wrapping_shr(32u64 as u32) as u32)));
							if v86 {
								v112 = v80.wrapping_add(1u32);
								(v79, v80) = (v85, v112);
								continue 'l18;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
			} else {
				break 'b19;
			}
		}
		if v49 {
			if v38 {
				v115 = 0u32;
				'l36: loop {
					'b49: {
						v119 = (((a2.wrapping_add((((v115 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v120 = (v119 & 255u32);
						v121 = v119.wrapping_shr(8u32 as u32);
						if ((v120 == 1u32)) {
							(v134, v135, v136) = (v3, 0u32, 0u32);
							'l39: loop {
								v137 = any(&v134);
								if v137 {
									v140 = splat(if ((v135 < a8)) { u32::MAX } else { 0 });
									v141 = and_r(v134, v140);
									v142 = any(&v141);
									if v142 {
										v145 = (fp as u64).wrapping_add(13056);
										v149 = (((v145.wrapping_add((((v135 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										v155 = if any(&v141) { ((v136 | (((((((v149 & 65535u32)) == v121)) as u32)).wrapping_shl(v135 as u32)))) } else { v136 };
										if v142 {
											v158 = v135.wrapping_add(1u32);
											(v134, v135, v136) = (v141, v158, v155);
											continue 'l39;
										} else {
											v132 = splat(v155 as u32);
											break 'b49;
										}
									} else {
										v132 = splat(v136 as u32);
										break 'b49;
									}
								} else {
									v132 = splat(v136 as u32);
									break 'b49;
								}
							}
						} else {
							if ((v120 == 2u32)) {
								(v164, v165, v166) = (v3, 0u32, 0u32);
								'l44: loop {
									v167 = any(&v164);
									if v167 {
										v170 = splat(if ((v165 < a8)) { u32::MAX } else { 0 });
										v171 = and_r(v164, v170);
										v172 = any(&v171);
										if v172 {
											v175 = (fp as u64).wrapping_add(13056);
											v179 = (((v175.wrapping_add((((v165 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v185 = if any(&v171) { ((v166 | (((((v179.wrapping_shr(16u32 as u32) == v121)) as u32)).wrapping_shl(v165 as u32)))) } else { v166 };
											if v172 {
												v188 = v165.wrapping_add(1u32);
												(v164, v165, v166) = (v171, v188, v185);
												continue 'l44;
											} else {
												v132 = splat(v185 as u32);
												break 'b49;
											}
										} else {
											v132 = splat(v166 as u32);
											break 'b49;
										}
									} else {
										v132 = splat(v166 as u32);
										break 'b49;
									}
								}
							} else {
								if ((v120 == 3u32)) {
									v191 = (v121 & 255u32);
									v192 = v121.wrapping_shr(8u32 as u32);
									(v196, v197, v198) = (v3, 0u32, 0u32);
									'l52: loop {
										v199 = any(&v196);
										if v199 {
											v202 = splat(if ((v197 < a8)) { u32::MAX } else { 0 });
											v203 = and_r(v196, v202);
											v204 = any(&v203);
											if v204 {
												v207 = (fp as u64).wrapping_add(17152);
												v211 = (((v207.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v212 = (v211 & 255u32);
												v214 = (((v212 & v191)) == v191);
												v221 = if any(&v203) { ((v198 | (((((v214 & ((((v212 & v192)) == 0u32)))) as u32)).wrapping_shl(v197 as u32)))) } else { v198 };
												if v204 {
													v224 = v197.wrapping_add(1u32);
													(v196, v197, v198) = (v203, v224, v221);
													continue 'l52;
												} else {
													v132 = splat(v221 as u32);
													break 'b49;
												}
											} else {
												v132 = splat(v198 as u32);
												break 'b49;
											}
										} else {
											v132 = splat(v198 as u32);
											break 'b49;
										}
									}
								} else {
									if ((v120 == 18u32)) {
										(v230, v231, v232) = (v3, 0u32, splat(0u32 as u32));
										'l63: loop {
											v233 = any(&v230);
											if v233 {
												v236 = splat(if ((v231 < a8)) { u32::MAX } else { 0 });
												v237 = and_r(v230, v236);
												v238 = any(&v237);
												if v238 {
													v242 = { let c0: R<8> = splat(a7.wrapping_add(v231) as u32); b2_tape_next(cx, fp.wrapping_add(25088), v237[0], v237[1], v237[2], v237[3], v237[4], v237[5], v237[6], v237[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
													v247 = bsl_r(v237, orr_r(v232, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cne_r(v242, splat(4294967295u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v231 as u32) % 32) as i32))); r += 1; } R(_o) })), v232);
													if v238 {
														v250 = v231.wrapping_add(1u32);
														(v230, v231, v232) = (v237, v250, v247);
														continue 'l63;
													} else {
														v132 = v247;
														break 'b49;
													}
												} else {
													v132 = v232;
													break 'b49;
												}
											} else {
												v132 = v232;
												break 'b49;
											}
										}
									} else {
										if ((v120 == 19u32)) {
											(v256, v257, v258) = (v3, 0u32, splat(0u32 as u32));
											'l73: loop {
												v259 = any(&v256);
												if v259 {
													v262 = splat(if ((v257 < a8)) { u32::MAX } else { 0 });
													v263 = and_r(v256, v262);
													v264 = any(&v263);
													if v264 {
														v268 = { let c0: R<8> = splat(a7.wrapping_add(v257) as u32); b3_tape_size(cx, fp.wrapping_add(25088), v263[0], v263[1], v263[2], v263[3], v263[4], v263[5], v263[6], v263[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
														v273 = bsl_r(v263, orr_r(v258, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cgt_r(v268, splat(1u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v257 as u32) % 32) as i32))); r += 1; } R(_o) })), v258);
														if v264 {
															v276 = v257.wrapping_add(1u32);
															(v256, v257, v258) = (v263, v276, v273);
															continue 'l73;
														} else {
															v132 = v273;
															break 'b49;
														}
													} else {
														v132 = v258;
														break 'b49;
													}
												} else {
													v132 = v258;
													break 'b49;
												}
											}
										} else {
											if ((v120 == 21u32)) {
												(v282, v283, v284) = (v3, 0u32, splat(0u32 as u32));
												'l84: loop {
													v285 = any(&v282);
													if v285 {
														v288 = splat(if ((v283 < a8)) { u32::MAX } else { 0 });
														v289 = and_r(v282, v288);
														v290 = any(&v289);
														if v290 {
															v293 = a7.wrapping_add(v283);
															v294 = { let c0: R<8> = splat(v293 as u32); b4_tape_end_of(cx, fp.wrapping_add(25088), v289[0], v289[1], v289[2], v289[3], v289[4], v289[5], v289[6], v289[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
															v295 = { let c0: R<8> = splat(v293 as u32); b5_tape_first_child(cx, fp.wrapping_add(25088), v289[0], v289[1], v289[2], v289[3], v289[4], v289[5], v289[6], v289[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
															(v298, v299, v300, v301) = (v289, v295, splat(if false { u32::MAX } else { 0 }), v14);
															'l107: loop {
																'b119: {
																	v302 = any(&v298);
																	if v302 {
																		v311 = cne_r(v299, splat(4294967295u32 as u32));
																		v312 = and_r(v298, v311);
																		v313 = any(&v312);
																		if v313 {
																			v316 = b6_tape_flags(cx, fp.wrapping_add(25088), v312[0], v312[1], v312[2], v312[3], v312[4], v312[5], v312[6], v312[7], a0, v299[0], v299[1], v299[2], v299[3], v299[4], v299[5], v299[6], v299[7]);
																			v319 = cne_r(and_r(v316, splat(1u32 as u32)), splat(0u32 as u32));
																			v320 = and_r(v312, v319);
																			v321 = bsl_r(v320, splat(if true { u32::MAX } else { 0 }), v300);
																			v322 = orr_r(v301, v320);
																			v323 = bic_r(v312, v322);
																			v324 = any(&v323);
																			if v324 {
																				v327 = b7_tape_next_in(cx, fp.wrapping_add(25088), v323[0], v323[1], v323[2], v323[3], v323[4], v323[5], v323[6], v323[7], a0, v299[0], v299[1], v299[2], v299[3], v299[4], v299[5], v299[6], v299[7], v294[0], v294[1], v294[2], v294[3], v294[4], v294[5], v294[6], v294[7]);
																				(v298, v299, v300, v301) = (v323, v327, v321, v322);
																				continue 'l107;
																			} else {
																				v304 = v321;
																				break 'b119;
																			}
																		} else {
																			v304 = v300;
																			break 'b119;
																		}
																	} else {
																		v304 = v300;
																		break 'b119;
																	}
																}
																v308 = bsl_r(v289, orr_r(v284, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v304, splat(1)).0[r], vdupq_n_s32((((v283 as u32) % 32) as i32))); r += 1; } R(_o) })), v284);
																if v290 {
																	v330 = v283.wrapping_add(1u32);
																	(v282, v283, v284) = (v289, v330, v308);
																	continue 'l84;
																} else {
																	v132 = v308;
																	break 'b49;
																}
															}
														} else {
															v132 = v284;
															break 'b49;
														}
													} else {
														v132 = v284;
														break 'b49;
													}
												}
											} else {
												if ((v120 == 22u32)) {
													(v335, v336, v337) = (v3, 0u32, splat(0u32 as u32));
													'l95: loop {
														v338 = any(&v335);
														if v338 {
															v341 = splat(if ((v336 < a8)) { u32::MAX } else { 0 });
															v342 = and_r(v335, v341);
															v343 = any(&v342);
															if v343 {
																v346 = a7.wrapping_add(v336);
																v347 = { let c0: R<8> = splat(v346 as u32); b8_tape_siblings_end(cx, fp.wrapping_add(25088), v342[0], v342[1], v342[2], v342[3], v342[4], v342[5], v342[6], v342[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																v348 = { let c0: R<8> = splat(v346 as u32); b7_tape_next_in(cx, fp.wrapping_add(25088), v342[0], v342[1], v342[2], v342[3], v342[4], v342[5], v342[6], v342[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7], v347[0], v347[1], v347[2], v347[3], v347[4], v347[5], v347[6], v347[7]) };
																(v351, v352, v353, v354) = (v342, v348, splat(if false { u32::MAX } else { 0 }), v14);
																'l114: loop {
																	'b130: {
																		v355 = any(&v351);
																		if v355 {
																			v364 = cne_r(v352, splat(4294967295u32 as u32));
																			v365 = and_r(v351, v364);
																			v366 = any(&v365);
																			if v366 {
																				v369 = b6_tape_flags(cx, fp.wrapping_add(25088), v365[0], v365[1], v365[2], v365[3], v365[4], v365[5], v365[6], v365[7], a0, v352[0], v352[1], v352[2], v352[3], v352[4], v352[5], v352[6], v352[7]);
																				v372 = cne_r(and_r(v369, splat(1u32 as u32)), splat(0u32 as u32));
																				v373 = and_r(v365, v372);
																				v374 = bsl_r(v373, splat(if true { u32::MAX } else { 0 }), v353);
																				v375 = orr_r(v354, v373);
																				v376 = bic_r(v365, v375);
																				v377 = any(&v376);
																				if v377 {
																					v380 = b7_tape_next_in(cx, fp.wrapping_add(25088), v376[0], v376[1], v376[2], v376[3], v376[4], v376[5], v376[6], v376[7], a0, v352[0], v352[1], v352[2], v352[3], v352[4], v352[5], v352[6], v352[7], v347[0], v347[1], v347[2], v347[3], v347[4], v347[5], v347[6], v347[7]);
																					(v351, v352, v353, v354) = (v376, v380, v374, v375);
																					continue 'l114;
																				} else {
																					v357 = v374;
																					break 'b130;
																				}
																			} else {
																				v357 = v353;
																				break 'b130;
																			}
																		} else {
																			v357 = v353;
																			break 'b130;
																		}
																	}
																	v361 = bsl_r(v342, orr_r(v337, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v357, splat(1)).0[r], vdupq_n_s32((((v336 as u32) % 32) as i32))); r += 1; } R(_o) })), v337);
																	if v343 {
																		v383 = v336.wrapping_add(1u32);
																		(v335, v336, v337) = (v342, v383, v361);
																		continue 'l95;
																	} else {
																		v132 = v361;
																		break 'b49;
																	}
																}
															} else {
																v132 = v337;
																break 'b49;
															}
														} else {
															v132 = v337;
															break 'b49;
														}
													}
												} else {
													(v386, v387, v388) = (v3, 0u32, 0u32);
													'l96: loop {
														v389 = any(&v386);
														if v389 {
															v392 = splat(if ((v387 < a8)) { u32::MAX } else { 0 });
															v393 = and_r(v386, v392);
															v394 = any(&v393);
															if v394 {
																'b123: {
																	v397 = (fp as u64).wrapping_add(17152);
																	v399 = ((v387 as u64)).wrapping_mul(4u64);
																	v401 = (((v397.wrapping_add(v399) as u64)) as *const u32).read_unaligned();
																	v403 = (v401.wrapping_shr(8u32 as u32) & 255u32);
																	v405 = splat(if ((v403 != 0u32)) { u32::MAX } else { 0 });
																	v406 = and_r(v393, v405);
																	v407 = any(&v406);
																	if v407 {
																		v410 = (fp as u64).wrapping_add(8960);
																		v412 = (((v410.wrapping_add(v399) as u64)) as *const u32).read_unaligned();
																		v415 = a1.wrapping_add((((v412 as u64)).wrapping_mul(24u64)));
																		(v420, v421, v422, v423) = (v406, 0u32, false, v14);
																		'l122: loop {
																			'b141: {
																				v424 = any(&v420);
																				if v424 {
																					v433 = splat(if ((v421 < v403)) { u32::MAX } else { 0 });
																					v434 = and_r(v420, v433);
																					v435 = any(&v434);
																					if v435 {
																						v438 = v415.wrapping_add(8u64);
																						v442 = (((v438.wrapping_add((((v421 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
																						v443 = (v442 as u32);
																						v445 = splat(if ((v443 == v121)) { u32::MAX } else { 0 });
																						v446 = and_r(v434, v445);
																						v447 = if any(&v446) { true } else { v422 };
																						v448 = orr_r(v423, v446);
																						v449 = bic_r(v434, v448);
																						v451 = splat(if ((v443 > v121)) { u32::MAX } else { 0 });
																						v452 = and_r(v449, v451);
																						v453 = orr_r(v448, v452);
																						v454 = bic_r(v434, v453);
																						v455 = any(&v454);
																						if v455 {
																							v458 = v421.wrapping_add(1u32);
																							(v420, v421, v422, v423) = (v454, v458, v447, v453);
																							continue 'l122;
																						} else {
																							v426 = v447;
																							break 'b141;
																						}
																					} else {
																						v426 = v422;
																						break 'b141;
																					}
																				} else {
																					v426 = v422;
																					break 'b141;
																				}
																			}
																			v430 = if any(&v406) { ((v388 | (((v426 as u32)).wrapping_shl(v387 as u32)))) } else { v388 };
																			v418 = v430;
																			break 'b123;
																		}
																	} else {
																		v418 = v388;
																		break 'b123;
																	}
																}
																if v394 {
																	v461 = v387.wrapping_add(1u32);
																	(v386, v387, v388) = (v393, v461, v418);
																	continue 'l96;
																} else {
																	v132 = splat(v418 as u32);
																	break 'b49;
																}
															} else {
																v132 = splat(v388 as u32);
																break 'b49;
															}
														} else {
															v132 = splat(v388 as u32);
															break 'b49;
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
					'b66: {
						if v49 {
							(((a3.wrapping_add((((v115.wrapping_mul(v37).wrapping_add(a5).wrapping_add(a6) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words8(v132)[last(&v3)] as u32));
							break 'b66;
						} else {
							break 'b66;
						}
					}
					if v49 {
						v473 = v115.wrapping_add(1u32);
						if v49 {
							if ((v473 < v35)) {
								v115 = v473;
								continue 'l36;
							} else {
								return ;
							}
						} else {
							return ;
						}
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b14_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v10: R<8>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v73: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: u32;
	let mut v70: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v87: u64;
	let mut v94: u64;
	let mut v92: u64;
	let mut v85: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: u32;
	let mut v117: u64;
	let mut v127: u32;
	let mut v125: u32;
	let mut v128: u32;
	let mut v139: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v158: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: bool;
	let mut v178: u32;
	let mut v176: u32;
	let mut v181: u32;
	let mut v183: R<8>;
	let mut v184: R<8>;
	let mut v185: u32;
	let mut v187: u32;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: bool;
	let mut v195: u32;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u64;
	let mut v205: u32;
	let mut v218: u64;
	let mut v207: u32;
	let mut v209: R<8>;
	let mut v210: R<8>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u64;
	let mut v225: u16;
	let mut v226: u64;
	let mut v221: u32;
	let mut v231: u64;
	let mut v242: u16;
	let mut v243: u64;
	let mut v233: u32;
	let mut v235: u32;
	let mut v238: u64;
	let mut v246: R<8>;
	let mut v247: u32;
	let mut v248: u32;
	let mut v249: bool;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: bool;
	let mut v251: u32;
	let mut v259: u32;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v268: u64;
	let mut v269: u64;
	let mut v272: u64;
	let mut v274: u64;
	let mut v276: u64;
	let mut v280: u64;
	let mut v281: u32;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v291: u64;
	let mut v294: u32;
	let mut v297: u32;
	let mut v307: u32;
	let mut v305: u32;
	let mut v311: u32;
	let mut v314: u32;
	let mut v316: R<8>;
	let mut v317: R<8>;
	let mut v320: u64;
	let mut v324: u64;
	let mut v343: u16;
	let mut v344: u64;
	let mut v327: u32;
	let mut v329: u32;
	let mut v331: R<8>;
	let mut v332: R<8>;
	let mut v338: u64;
	let mut v347: u64;
	let mut v354: u64;
	let mut v352: u64;
	let mut v355: u64;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = a4.wrapping_shr(10u32 as u32);
		v47 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = v42.wrapping_mul(v47);
		v53 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = v48.wrapping_add(v53);
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v64 = v62.wrapping_sub(v42.wrapping_shl(10u32 as u32));
				v66 = splat(if ((v64 < 1024u32)) { u32::MAX } else { 0 });
				v67 = bic_r(v10, v66);
				v68 = if any(&v67) { 1024u32 } else { v64 };
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v83 = 16u32;
					break 'b8;
				} else {
					v81 = (((a1.wrapping_add((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v83 = v81;
					break 'b8;
				}
			}
			v85 = v54.wrapping_add(v68.wrapping_mul(v83));
			v73 = v85;
			break 'b3;
		}
	}
	'b9: {
		if ((v40 >= 8u32)) {
			v87 = (!0u64);
			v94 = v87;
			break 'b9;
		} else {
			v92 = 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v94 = v92;
			break 'b9;
		}
	}
	'b14: {
		v96 = ((a4 & 1023u32)).wrapping_mul(v40);
		v97 = (v73 as u64);
		v102 = (((a0.wrapping_add(((v97.wrapping_add(((v96 as u64))) as u64))) as u64)) as *const u64).read_unaligned();
		v103 = (v102 & v94);
		v105 = splat(if ((v103 == v94)) { u32::MAX } else { 0 });
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v105);
		v108 = any(&v106);
		if v108 {
			'b15: {
				v111 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v112 = 44u32.wrapping_add(v111);
				if (if any(&v106) { ((v112 == 12u32)) } else { true }) {
					v127 = 16u32;
					break 'b15;
				} else {
					v125 = (((a1.wrapping_add((((v112.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = v125;
					break 'b15;
				}
			}
			'b18: {
				v128 = 60u32.wrapping_add(v111);
				if (if any(&v106) { ((v128 == 12u32)) } else { true }) {
					v139 = 16u32;
					break 'b18;
				} else {
					v137 = (((a1.wrapping_add((((v128.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v139 = v137;
					break 'b18;
				}
			}
			'b21: {
				v140 = v42.wrapping_mul(4u32);
				v141 = (v139 as u64);
				v143 = v141.wrapping_add(((v140 as u64)));
				if v108 {
					v147 = (((a0.wrapping_add(((v143 as u64))) as u64)) as *const u32).read_unaligned();
					v148 = (v147 as u64);
					v151 = v148;
					break 'b21;
				} else {
					v151 = v26;
					break 'b21;
				}
			}
			'b24: {
				v153 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v155 = (((v151 & v153)) as u32);
				v158 = v141.wrapping_add(((v140.wrapping_add(4u32) as u64)));
				if v108 {
					v162 = (((a0.wrapping_add(((v158 as u64))) as u64)) as *const u32).read_unaligned();
					v163 = (v162 as u64);
					v166 = v163;
					break 'b24;
				} else {
					v166 = v26;
					break 'b24;
				}
			}
			'b27: {
				v168 = (((v166 & v153)) as u32);
				v169 = if any(&v106) { false } else { true };
				if v169 {
					v178 = 16u32;
					break 'b27;
				} else {
					v176 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v178 = v176;
					break 'b27;
				}
			}
			'b32: {
				v181 = v178.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v140);
				v183 = splat(if ((4u32 < v181)) { u32::MAX } else { 0 });
				v184 = bic_r(v106, v183);
				v185 = if any(&v184) { v181 } else { 4u32 };
				v187 = (a4.wrapping_shr(8u32 as u32) & 3u32);
				v189 = splat(if ((v187 == 0u32)) { u32::MAX } else { 0 });
				v190 = bic_r(v106, v189);
				v191 = any(&v190);
				if v191 {
					'b35: {
						v195 = v155.wrapping_add(2u32.wrapping_mul(v187.wrapping_sub(1u32)));
						v197 = splat(if ((v195 < v168)) { u32::MAX } else { 0 });
						v198 = bic_r(v190, v197);
						v199 = if any(&v198) { v168 } else { v195 };
						v200 = (v127 as u64);
						v202 = v200.wrapping_add(((v199 as u64)));
						if v191 {
							if v191 {
								v225 = (((a0.wrapping_add(((v202 as u64))) as u64)) as *const u16).read_unaligned();
								v226 = (v225 as u64);
								v218 = v226;
								break 'b35;
							} else {
								v218 = v26;
								break 'b35;
							}
						} else {
							v218 = v26;
							break 'b35;
						}
					}
					v221 = if any(&v190) { ((((v218 & 65535u64)) as u32)) } else { 0u32 };
					v205 = v221;
					break 'b32;
				} else {
					v205 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v207 = v155.wrapping_add(2u32.wrapping_mul(v187));
				v209 = splat(if ((v207 < v168)) { u32::MAX } else { 0 });
				v210 = bic_r(v106, v209);
				v211 = if any(&v210) { v168 } else { v207 };
				v212 = (v127 as u64);
				v214 = v212.wrapping_add(((v211 as u64)));
				if v108 {
					if v108 {
						v242 = (((a0.wrapping_add(((v214 as u64))) as u64)) as *const u16).read_unaligned();
						v243 = (v242 as u64);
						v231 = v243;
						break 'b40;
					} else {
						v231 = v26;
						break 'b40;
					}
				} else {
					v231 = v26;
					break 'b40;
				}
			}
			v233 = (((v231 & 65535u64)) as u32);
			v235 = v155.wrapping_add(2u32.wrapping_mul(v185));
			v238 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
			(v246, v247, v248) = (v106, v205, v205);
			'l41: loop {
				'b46: {
					v249 = any(&v246);
					if v249 {
						v254 = splat(if ((v247 < v233)) { u32::MAX } else { 0 });
						v255 = and_r(v246, v254);
						v256 = any(&v255);
						if v256 {
							v259 = v235.wrapping_add(v247);
							v261 = splat(if ((v259 < v168)) { u32::MAX } else { 0 });
							v262 = bic_r(v255, v261);
							v268 = (((a0.wrapping_add(((v212.wrapping_add((((if any(&v262) { v168 } else { v259 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
							v269 = (v268 | 9259542123273814144u64);
							v272 = v269.wrapping_sub(((v238 & ((!9259542123273814144u64)))));
							v274 = (((!v268)) & v238);
							v276 = (!((v268 ^ v238)));
							v280 = (9259542123273814144u64 & ((v274 | ((v276 & ((!v272)))))));
							v281 = v233.wrapping_sub(v247);
							v283 = splat(if ((v281 >= 8u32)) { u32::MAX } else { 0 });
							v284 = bic_r(v255, v283);
							v291 = ((if any(&v284) { ((v280 & 1u64.wrapping_shl(((8u32.wrapping_mul(v281) as u64)) as u32).wrapping_sub(1u64))) } else { v280 }).count_ones() as u64);
							v294 = if any(&v255) { v248.wrapping_add(((v291 as u32))) } else { v248 };
							if v256 {
								v297 = v247.wrapping_add(8u32);
								(v246, v247, v248) = (v255, v297, v294);
								continue 'l41;
							} else {
								v251 = v294;
								break 'b46;
							}
						} else {
							v251 = v248;
							break 'b46;
						}
					} else {
						v251 = v248;
						break 'b46;
					}
				}
				'b51: {
					if v169 {
						v307 = 16u32;
						break 'b51;
					} else {
						v305 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v307 = v305;
						break 'b51;
					}
				}
				'b56: {
					v311 = (v307.wrapping_shr(((v111.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v314 = v155.wrapping_add(2u32.wrapping_mul(v185.wrapping_sub(1u32)));
					v316 = splat(if ((v314 < v168)) { u32::MAX } else { 0 });
					v317 = bic_r(v106, v316);
					v320 = v212.wrapping_add((((if any(&v317) { v168 } else { v314 }) as u64)));
					if v108 {
						if v108 {
							v343 = (((a0.wrapping_add(((v320 as u64))) as u64)) as *const u16).read_unaligned();
							v344 = (v343 as u64);
							v324 = v344;
							break 'b56;
						} else {
							v324 = v26;
							break 'b56;
						}
					} else {
						v324 = v26;
						break 'b56;
					}
				}
				'b59: {
					v327 = v235.wrapping_add(((((v324 & 65535u64)) as u32)));
					v329 = v327.wrapping_add(v251.wrapping_mul(v311));
					v331 = splat(if ((v329 < v168)) { u32::MAX } else { 0 });
					v332 = bic_r(v106, v331);
					v338 = (((a0.wrapping_add(((v212.wrapping_add((((if any(&v332) { v168 } else { v329 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
					if ((v311 >= 8u32)) {
						v347 = (!0u64);
						v354 = v347;
						break 'b59;
					} else {
						v352 = 1u64.wrapping_shl(((v311.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v354 = v352;
						break 'b59;
					}
				}
				v355 = (v338 & v354);
				v117 = v355;
				break 'b14;
			}
		} else {
			v117 = v26;
			break 'b14;
		}
	}
	return (if any(&v107) { v103 } else { v117 });
}

/// `tape_number`, called.
#[inline(never)]
unsafe extern "C" fn b15_tape_number(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v11: R<8>;
	let mut v24: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v55: u8;
	let mut v58: u32;
	let mut v63: u32;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: bool;
	let mut v70: bool;
	let mut v73: u32;
	let mut v82: u32;
	let mut v80: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v95: u64;
	let mut v99: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u32;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v129: u32;
	let mut v127: u32;
	let mut v132: u32;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: u32;
	let mut v138: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
	let mut v146: u32;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v156: u32;
	let mut v169: u64;
	let mut v158: u32;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u64;
	let mut v176: u16;
	let mut v177: u64;
	let mut v172: u32;
	let mut v182: u64;
	let mut v193: u16;
	let mut v194: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v189: u64;
	let mut v197: R<8>;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: bool;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: bool;
	let mut v202: u32;
	let mut v210: u32;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v219: u64;
	let mut v220: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v231: u64;
	let mut v232: u32;
	let mut v234: R<8>;
	let mut v235: R<8>;
	let mut v242: u64;
	let mut v245: u32;
	let mut v248: u32;
	let mut v258: u32;
	let mut v256: u32;
	let mut v260: u32;
	let mut v263: u32;
	let mut v265: R<8>;
	let mut v266: R<8>;
	let mut v269: u64;
	let mut v273: u64;
	let mut v292: u16;
	let mut v293: u64;
	let mut v276: u32;
	let mut v278: u32;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v287: u64;
	let mut v296: u64;
	let mut v303: u64;
	let mut v301: u64;
	let mut v305: u32;
	let mut v306: u32;
	let mut v315: u32;
	let mut v313: u32;
	let mut v319: u32;
	'b5: {
		v11 = k;
		v24 = 0u64;
		v32 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v32 as u64) as *mut u8, 152);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v35 = v32.wrapping_add(16u64);
		v36 = a1.wrapping_shr(10u32 as u32);
		v41 = (((v35.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = v36.wrapping_mul(v41);
		v47 = (((v35.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = v42.wrapping_add(v47);
		v49 = (a1 & 1023u32);
		v50 = (v48 as u64);
		v55 = (((v34.wrapping_add(((v50.wrapping_add(((v49 as u64))) as u64))) as u64)) as *const u8).read_unaligned();
		v58 = (((((v55 as u64)) & 255u64)) as u32);
		v63 = (((v35.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v65 = splat(if ((v58 < v63)) { u32::MAX } else { 0 });
		v66 = and_r(v11, v65);
		v67 = bic_r(v11, v66);
		v68 = any(&v67);
		if v68 {
			'b6: {
				v70 = if any(&v67) { false } else { true };
				if v70 {
					v82 = 16u32;
					break 'b6;
				} else {
					v80 = (((v35.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v82 = v80;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v91 = 16u32;
					break 'b9;
				} else {
					v89 = (((v35.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = v89;
					break 'b9;
				}
			}
			'b12: {
				v92 = v36.wrapping_mul(4u32);
				v93 = (v91 as u64);
				v95 = v93.wrapping_add(((v92 as u64)));
				if v68 {
					v99 = (((v34.wrapping_add(((v95 as u64))) as u64)) as *const u32).read_unaligned();
					v100 = (v99 as u64);
					v103 = v100;
					break 'b12;
				} else {
					v103 = v24;
					break 'b12;
				}
			}
			'b15: {
				v105 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v107 = (((v103 & v105)) as u32);
				v110 = v93.wrapping_add(((v92.wrapping_add(4u32) as u64)));
				if v68 {
					v114 = (((v34.wrapping_add(((v110 as u64))) as u64)) as *const u32).read_unaligned();
					v115 = (v114 as u64);
					v118 = v115;
					break 'b15;
				} else {
					v118 = v24;
					break 'b15;
				}
			}
			'b18: {
				v120 = (((v118 & v105)) as u32);
				if v70 {
					v129 = 16u32;
					break 'b18;
				} else {
					v127 = (((v35.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = v127;
					break 'b18;
				}
			}
			'b23: {
				v132 = v129.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v92);
				v134 = splat(if ((4u32 < v132)) { u32::MAX } else { 0 });
				v135 = bic_r(v67, v134);
				v136 = if any(&v135) { v132 } else { 4u32 };
				v138 = (a1.wrapping_shr(8u32 as u32) & 3u32);
				v140 = splat(if ((v138 == 0u32)) { u32::MAX } else { 0 });
				v141 = bic_r(v67, v140);
				v142 = any(&v141);
				if v142 {
					'b26: {
						v146 = v107.wrapping_add(2u32.wrapping_mul(v138.wrapping_sub(1u32)));
						v148 = splat(if ((v146 < v120)) { u32::MAX } else { 0 });
						v149 = bic_r(v141, v148);
						v150 = if any(&v149) { v120 } else { v146 };
						v151 = (v82 as u64);
						v153 = v151.wrapping_add(((v150 as u64)));
						if v142 {
							if v142 {
								v176 = (((v34.wrapping_add(((v153 as u64))) as u64)) as *const u16).read_unaligned();
								v177 = (v176 as u64);
								v169 = v177;
								break 'b26;
							} else {
								v169 = v24;
								break 'b26;
							}
						} else {
							v169 = v24;
							break 'b26;
						}
					}
					v172 = if any(&v141) { ((((v169 & 65535u64)) as u32)) } else { 0u32 };
					v156 = v172;
					break 'b23;
				} else {
					v156 = 0u32;
					break 'b23;
				}
			}
			'b31: {
				v158 = v107.wrapping_add(2u32.wrapping_mul(v138));
				v160 = splat(if ((v158 < v120)) { u32::MAX } else { 0 });
				v161 = bic_r(v67, v160);
				v162 = if any(&v161) { v120 } else { v158 };
				v163 = (v82 as u64);
				v165 = v163.wrapping_add(((v162 as u64)));
				if v68 {
					if v68 {
						v193 = (((v34.wrapping_add(((v165 as u64))) as u64)) as *const u16).read_unaligned();
						v194 = (v193 as u64);
						v182 = v194;
						break 'b31;
					} else {
						v182 = v24;
						break 'b31;
					}
				} else {
					v182 = v24;
					break 'b31;
				}
			}
			v184 = (((v182 & 65535u64)) as u32);
			v186 = v107.wrapping_add(2u32.wrapping_mul(v136));
			v189 = ((((a1 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
			(v197, v198, v199) = (v67, v156, v156);
			'l32: loop {
				'b37: {
					v200 = any(&v197);
					if v200 {
						v205 = splat(if ((v198 < v184)) { u32::MAX } else { 0 });
						v206 = and_r(v197, v205);
						v207 = any(&v206);
						if v207 {
							v210 = v186.wrapping_add(v198);
							v212 = splat(if ((v210 < v120)) { u32::MAX } else { 0 });
							v213 = bic_r(v206, v212);
							v219 = (((v34.wrapping_add(((v163.wrapping_add((((if any(&v213) { v120 } else { v210 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
							v220 = (v219 | 9259542123273814144u64);
							v223 = v220.wrapping_sub(((v189 & ((!9259542123273814144u64)))));
							v225 = (((!v219)) & v189);
							v227 = (!((v219 ^ v189)));
							v231 = (9259542123273814144u64 & ((v225 | ((v227 & ((!v223)))))));
							v232 = v184.wrapping_sub(v198);
							v234 = splat(if ((v232 >= 8u32)) { u32::MAX } else { 0 });
							v235 = bic_r(v206, v234);
							v242 = ((if any(&v235) { ((v231 & 1u64.wrapping_shl(((8u32.wrapping_mul(v232) as u64)) as u32).wrapping_sub(1u64))) } else { v231 }).count_ones() as u64);
							v245 = if any(&v206) { v199.wrapping_add(((v242 as u32))) } else { v199 };
							if v207 {
								v248 = v198.wrapping_add(8u32);
								(v197, v198, v199) = (v206, v248, v245);
								continue 'l32;
							} else {
								v202 = v245;
								break 'b37;
							}
						} else {
							v202 = v199;
							break 'b37;
						}
					} else {
						v202 = v199;
						break 'b37;
					}
				}
				'b42: {
					if v70 {
						v258 = 16u32;
						break 'b42;
					} else {
						v256 = (((v35.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v258 = v256;
						break 'b42;
					}
				}
				'b47: {
					v260 = (v258.wrapping_shr(16u32 as u32) & 15u32);
					v263 = v107.wrapping_add(2u32.wrapping_mul(v136.wrapping_sub(1u32)));
					v265 = splat(if ((v263 < v120)) { u32::MAX } else { 0 });
					v266 = bic_r(v67, v265);
					v269 = v163.wrapping_add((((if any(&v266) { v120 } else { v263 }) as u64)));
					if v68 {
						if v68 {
							v292 = (((v34.wrapping_add(((v269 as u64))) as u64)) as *const u16).read_unaligned();
							v293 = (v292 as u64);
							v273 = v293;
							break 'b47;
						} else {
							v273 = v24;
							break 'b47;
						}
					} else {
						v273 = v24;
						break 'b47;
					}
				}
				'b50: {
					v276 = v186.wrapping_add(((((v273 & 65535u64)) as u32)));
					v278 = v276.wrapping_add(v202.wrapping_mul(v260));
					v280 = splat(if ((v278 < v120)) { u32::MAX } else { 0 });
					v281 = bic_r(v67, v280);
					v287 = (((v34.wrapping_add(((v163.wrapping_add((((if any(&v281) { v120 } else { v278 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
					if ((v260 >= 8u32)) {
						v296 = (!0u64);
						v303 = v296;
						break 'b50;
					} else {
						v301 = 1u64.wrapping_shl(((v260.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v303 = v301;
						break 'b50;
					}
				}
				'b53: {
					v305 = (((v287 & v303)) as u32);
					v306 = v58.wrapping_sub(v63);
					if v70 {
						v315 = 16u32;
						break 'b53;
					} else {
						v313 = (((v35.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v315 = v313;
						break 'b53;
					}
				}
				v319 = if any(&v67) { v63.wrapping_add(v306.wrapping_mul(v315)).wrapping_add(v305) } else { v58 };
				v73 = v319;
				break 'b5;
			}
		} else {
			v73 = v58;
			break 'b5;
		}
	}
	return v73;
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe extern "C" fn b16_clif_tape_size(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = b14_clif_f16_get(cx, fp.wrapping_add(5120), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `label_f16_escape`, called.
#[inline(never)]
unsafe extern "C" fn b17_label_f16_escape(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v7: R<8>;
	let mut v21: u64;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: bool;
	let mut v87: u32;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v121: u64;
	let mut v99: u32;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: u32;
	let mut v104: u64;
	let mut v109: u16;
	let mut v112: u32;
	let mut v114: u32;
	let mut v117: u64;
	let mut v132: R<8>;
	let mut v133: u32;
	let mut v134: u32;
	let mut v128: u16;
	let mut v129: u64;
	let mut v124: u32;
	let mut v135: bool;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v137: u32;
	let mut v162: u32;
	let mut v164: R<8>;
	let mut v165: R<8>;
	let mut v171: u64;
	let mut v172: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v194: u64;
	let mut v197: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v153: u64;
	let mut v154: bool;
	let mut v200: u32;
	let mut v205: u64;
	let mut v224: u16;
	let mut v225: u64;
	let mut v208: u32;
	let mut v210: u32;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v219: u64;
	let mut v228: u64;
	let mut v235: u64;
	let mut v233: u64;
	'b5: {
		v7 = k;
		v21 = 0u64;
		v27 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v27 as u64) as *mut u8, 152);
		v31 = a3.wrapping_add(a2.wrapping_sub(a3).wrapping_mul(a4));
		v32 = (((v27 as u64)) as *const u64).read_unaligned();
		v33 = v27.wrapping_add(16u64);
		v38 = (((v33.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((v33.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v45 = a1.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v46 = (v43 as u64);
		v51 = (((v32.wrapping_add(((v46.wrapping_add(((v45 as u64))) as u64))) as u64)) as *const u32).read_unaligned();
		v52 = (v51 as u64);
		v54 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
		v56 = (((v52 & v54)) as u32);
		v62 = (((v32.wrapping_add(((v46.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
		v65 = (((((v62 as u64)) & v54)) as u32);
		v70 = (((v33.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v73 = v70.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v45);
		v75 = splat(if ((4u32 < v73)) { u32::MAX } else { 0 });
		v76 = bic_r(v7, v75);
		v77 = if any(&v76) { v73 } else { 4u32 };
		v79 = (a1.wrapping_shr(8u32 as u32) & 3u32);
		v81 = splat(if ((v79 == 0u32)) { u32::MAX } else { 0 });
		v82 = bic_r(v7, v81);
		v83 = any(&v82);
		if v83 {
			'b8: {
				v87 = v56.wrapping_add(2u32.wrapping_mul(v79.wrapping_sub(1u32)));
				v89 = splat(if ((v87 < v65)) { u32::MAX } else { 0 });
				v90 = bic_r(v82, v89);
				v91 = if any(&v90) { v65 } else { v87 };
				v92 = (v38 as u64);
				v94 = v92.wrapping_add(((v91 as u64)));
				if v83 {
					if v83 {
						v128 = (((v32.wrapping_add(((v94 as u64))) as u64)) as *const u16).read_unaligned();
						v129 = (v128 as u64);
						v121 = v129;
						break 'b8;
					} else {
						v121 = v21;
						break 'b8;
					}
				} else {
					v121 = v21;
					break 'b8;
				}
			}
			v124 = if any(&v82) { ((((v121 & 65535u64)) as u32)) } else { 0u32 };
			v97 = v124;
			break 'b5;
		} else {
			v97 = 0u32;
			break 'b5;
		}
	}
	v99 = v56.wrapping_add(2u32.wrapping_mul(v79));
	v101 = splat(if ((v99 < v65)) { u32::MAX } else { 0 });
	v102 = bic_r(v7, v101);
	v103 = if any(&v102) { v65 } else { v99 };
	v104 = (v38 as u64);
	v109 = (((v32.wrapping_add(((v104.wrapping_add(((v103 as u64))) as u64))) as u64)) as *const u16).read_unaligned();
	v112 = (((((v109 as u64)) & 65535u64)) as u32);
	v114 = v56.wrapping_add(2u32.wrapping_mul(v77));
	v117 = ((((a1 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
	(v132, v133, v134) = (v7, v97, v97);
	'l9: loop {
		'b14: {
			v135 = any(&v132);
			if v135 {
				v157 = splat(if ((v133 < v112)) { u32::MAX } else { 0 });
				v158 = and_r(v132, v157);
				v159 = any(&v158);
				if v159 {
					v162 = v114.wrapping_add(v133);
					v164 = splat(if ((v162 < v65)) { u32::MAX } else { 0 });
					v165 = bic_r(v158, v164);
					v171 = (((v32.wrapping_add(((v104.wrapping_add((((if any(&v165) { v65 } else { v162 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
					v172 = (v171 | 9259542123273814144u64);
					v175 = v172.wrapping_sub(((v117 & ((!9259542123273814144u64)))));
					v177 = (((!v171)) & v117);
					v179 = (!((v171 ^ v117)));
					v183 = (9259542123273814144u64 & ((v177 | ((v179 & ((!v175)))))));
					v184 = v112.wrapping_sub(v133);
					v186 = splat(if ((v184 >= 8u32)) { u32::MAX } else { 0 });
					v187 = bic_r(v158, v186);
					v194 = ((if any(&v187) { ((v183 & 1u64.wrapping_shl(((8u32.wrapping_mul(v184) as u64)) as u32).wrapping_sub(1u64))) } else { v183 }).count_ones() as u64);
					v197 = if any(&v158) { v134.wrapping_add(((v194 as u32))) } else { v134 };
					if v159 {
						v200 = v133.wrapping_add(8u32);
						(v132, v133, v134) = (v158, v200, v197);
						continue 'l9;
					} else {
						v137 = v197;
						break 'b14;
					}
				} else {
					v137 = v134;
					break 'b14;
				}
			} else {
				v137 = v134;
				break 'b14;
			}
		}
		'b21: {
			v142 = (((v33.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v144 = (v142.wrapping_shr(16u32 as u32) & 15u32);
			v147 = v56.wrapping_add(2u32.wrapping_mul(v77.wrapping_sub(1u32)));
			v149 = splat(if ((v147 < v65)) { u32::MAX } else { 0 });
			v150 = bic_r(v7, v149);
			v153 = v104.wrapping_add((((if any(&v150) { v65 } else { v147 }) as u64)));
			v154 = any(&v7);
			if v154 {
				if v154 {
					v224 = (((v32.wrapping_add(((v153 as u64))) as u64)) as *const u16).read_unaligned();
					v225 = (v224 as u64);
					v205 = v225;
					break 'b21;
				} else {
					v205 = v21;
					break 'b21;
				}
			} else {
				v205 = v21;
				break 'b21;
			}
		}
		'b24: {
			v208 = v114.wrapping_add(((((v205 & 65535u64)) as u32)));
			v210 = v208.wrapping_add(v137.wrapping_mul(v144));
			v212 = splat(if ((v210 < v65)) { u32::MAX } else { 0 });
			v213 = bic_r(v7, v212);
			v219 = (((v32.wrapping_add(((v104.wrapping_add((((if any(&v213) { v65 } else { v210 }) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
			if ((v144 >= 8u32)) {
				v228 = (!0u64);
				v235 = v228;
				break 'b24;
			} else {
				v233 = 1u64.wrapping_shl(((v144.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v235 = v233;
				break 'b24;
			}
		}
		return v31.wrapping_add(((((v219 & v235)) as u32)));
	}
}

/// `label_leaves`'s chunk of some lanes.
unsafe fn b0_label_leaves_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v11: R<8>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: R<8>;
	let mut v46: u64;
	let mut v49: u32;
	let mut v62: u64;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: R<8>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: u64;
	let mut v94: u32;
	let mut v99: u32;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: bool;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: bool;
	let mut v167: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v156: bool;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v200: u32;
	let mut v205: bool;
	let mut v218: u64;
	let mut v219: u64;
	let mut v221: u32;
	let mut v223: u64;
	let mut v227: R<8>;
	let mut v228: u64;
	let mut v207: R<8>;
	let mut v208: u32;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v215: R<8>;
	let mut v229: bool;
	let mut v233: u64;
	let mut v260: u64;
	let mut v262: u32;
	let mut v234: u32;
	let mut v236: u64;
	let mut v238: u64;
	let mut v239: u64;
	let mut v240: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v267: u64;
	let mut v268: u64;
	let mut v270: u32;
	let mut v273: u64;
	let mut v277: R<8>;
	let mut v278: u64;
	let mut v428: R<8>;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: R<8>;
	let mut v433: R<8>;
	let mut v434: R<8>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v437: bool;
	let mut v279: bool;
	let mut v281: u64;
	let mut v440: u64;
	let mut v441: u64;
	let mut v442: u32;
	let mut v445: u64;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: bool;
	let mut v284: u64;
	let mut v286: u32;
	let mut v454: u32;
	let mut v456: R<8>;
	let mut v459: R<8>;
	let mut v291: u64;
	let mut v292: u64;
	let mut v294: u32;
	let mut v297: u64;
	let mut v301: R<8>;
	let mut v302: u64;
	let mut v461: i32;
	let mut v303: bool;
	let mut v305: u64;
	let mut v465: R<8>;
	let mut v467: R<8>;
	let mut v468: R<8>;
	let mut v469: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v308: u64;
	let mut v310: u32;
	let mut v474: bool;
	let mut v315: u64;
	let mut v316: u64;
	let mut v318: u32;
	let mut v321: u64;
	let mut v325: R<8>;
	let mut v326: u64;
	let mut v476: R<8>;
	let mut v477: u32;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v481: u32;
	let mut v482: u32;
	let mut v483: u32;
	let mut v485: R<8>;
	let mut v499: R<8>;
	let mut v327: bool;
	let mut v329: u64;
	let mut v490: R<8>;
	let mut v491: u32;
	let mut v500: R<8>;
	let mut v501: bool;
	let mut v332: u64;
	let mut v334: u32;
	let mut v495: u32;
	let mut v496: u32;
	let mut v531: bool;
	let mut v339: u64;
	let mut v340: u64;
	let mut v342: u32;
	let mut v345: u64;
	let mut v349: R<8>;
	let mut v350: u64;
	let mut v534: R<8>;
	let mut v536: i32;
	let mut v537: bool;
	let mut v540: R<8>;
	let mut v351: bool;
	let mut v353: u64;
	let mut v508: R<8>;
	let mut v509: bool;
	let mut v550: u32;
	let mut v548: u32;
	let mut v541: bool;
	let mut v356: u64;
	let mut v358: u32;
	let mut v523: u32;
	let mut v363: u64;
	let mut v364: u64;
	let mut v366: u32;
	let mut v369: u64;
	let mut v373: R<8>;
	let mut v374: u64;
	let mut v520: R<8>;
	let mut v559: u32;
	let mut v557: u32;
	let mut v1494: R<8>;
	let mut v1495: u32;
	let mut v375: bool;
	let mut v377: u64;
	let mut v560: R<8>;
	let mut v561: bool;
	let mut v1499: u32;
	let mut v1500: u32;
	let mut v1501: u32;
	let mut v380: u64;
	let mut v382: u32;
	let mut v570: u32;
	let mut v568: u32;
	let mut v1512: bool;
	let mut v387: u64;
	let mut v388: u64;
	let mut v390: u32;
	let mut v393: u64;
	let mut v397: R<8>;
	let mut v398: u64;
	let mut v571: R<8>;
	let mut v1520: R<8>;
	let mut v1521: u32;
	let mut v1522: R<8>;
	let mut v1537: R<8>;
	let mut v1604: bool;
	let mut v399: bool;
	let mut v401: u64;
	let mut v580: u32;
	let mut v578: u32;
	let mut v1523: R<16>;
	let mut v1525: u64;
	let mut v2134: u64;
	let mut v1527: R<8>;
	let mut v1533: R<8>;
	let mut v1534: R<8>;
	let mut v1535: bool;
	let mut v1538: R<8>;
	let mut v1516: R<8>;
	let mut v1517: R<8>;
	let mut v1608: R<8>;
	let mut v1609: u32;
	let mut v1610: R<8>;
	let mut v1625: R<8>;
	let mut v1692: u32;
	let mut v1693: u32;
	let mut v1694: bool;
	let mut v404: u64;
	let mut v406: u32;
	let mut v581: R<8>;
	let mut v583: R<8>;
	let mut v1542: u32;
	let mut v1518: bool;
	let mut v1611: R<16>;
	let mut v1613: u64;
	let mut v2142: u64;
	let mut v1615: R<8>;
	let mut v1621: R<8>;
	let mut v1622: R<8>;
	let mut v1623: bool;
	let mut v1626: R<8>;
	let mut v1698: R<8>;
	let mut v1699: u32;
	let mut v1700: R<8>;
	let mut v1719: R<8>;
	let mut v1798: bool;
	let mut v411: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v417: u64;
	let mut v421: R<8>;
	let mut v422: u64;
	let mut v585: R<8>;
	let mut v586: u32;
	let mut v2061: u32;
	let mut v1630: u32;
	let mut v1701: R<16>;
	let mut v1703: u64;
	let mut v2150: u64;
	let mut v1705: R<8>;
	let mut v1706: R<8>;
	let mut v1708: R<8>;
	let mut v1715: R<8>;
	let mut v1716: R<8>;
	let mut v1717: bool;
	let mut v1720: R<8>;
	let mut v1802: R<8>;
	let mut v1803: u32;
	let mut v1804: R<8>;
	let mut v1815: R<8>;
	let mut v1828: bool;
	let mut v423: u64;
	let mut v425: u64;
	let mut v587: u64;
	let mut v588: R<16>;
	let mut v589: u32;
	let mut v590: u64;
	let mut v591: R<16>;
	let mut v592: bool;
	let mut v594: R<8>;
	let mut v595: bool;
	let mut v1549: u64;
	let mut v2136: u64;
	let mut v1551: R<8>;
	let mut v1557: R<8>;
	let mut v1509: R<8>;
	let mut v1510: bool;
	let mut v1724: u32;
	let mut v1806: R<8>;
	let mut v1811: R<8>;
	let mut v1812: R<8>;
	let mut v1813: bool;
	let mut v1816: R<8>;
	let mut v1832: R<8>;
	let mut v1833: u32;
	let mut v1834: R<8>;
	let mut v1845: R<8>;
	let mut v1858: bool;
	let mut v601: R<8>;
	let mut v602: R<16>;
	let mut v605: R<16>;
	let mut v1380: R<8>;
	let mut v1381: u32;
	let mut v1560: u32;
	let mut v2069: u32;
	let mut v1637: u64;
	let mut v2144: u64;
	let mut v1639: R<8>;
	let mut v1645: R<8>;
	let mut v1820: u32;
	let mut v1836: R<8>;
	let mut v1841: R<8>;
	let mut v1842: R<8>;
	let mut v1843: bool;
	let mut v1846: R<8>;
	let mut v1862: R<8>;
	let mut v1863: u32;
	let mut v1864: R<8>;
	let mut v1869: R<8>;
	let mut v1917: bool;
	let mut v1919: bool;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v609: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: R<8>;
	let mut v618: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: bool;
	let mut v1382: R<16>;
	let mut v1384: u64;
	let mut v2110: u64;
	let mut v1386: R<8>;
	let mut v1391: R<16>;
	let mut v1392: R<16>;
	let mut v2112: u64;
	let mut v1393: R<16>;
	let mut v1396: R<16>;
	let mut v2114: u64;
	let mut v1397: R<16>;
	let mut v1401: R<8>;
	let mut v1402: bool;
	let mut v1404: R<8>;
	let mut v1648: u32;
	let mut v1731: u64;
	let mut v2152: u64;
	let mut v1733: R<8>;
	let mut v1734: R<8>;
	let mut v1736: R<8>;
	let mut v1743: R<8>;
	let mut v1850: u32;
	let mut v1865: R<8>;
	let mut v1866: R<8>;
	let mut v1867: R<8>;
	let mut v1874: R<8>;
	let mut v1875: R<8>;
	let mut v1876: R<8>;
	let mut v1877: R<8>;
	let mut v1870: R<8>;
	let mut v1921: R<8>;
	let mut v1922: u32;
	let mut v1923: R<8>;
	let mut v1928: R<8>;
	let mut v1976: R<8>;
	let mut v1977: u32;
	let mut v1978: R<8>;
	let mut v1991: R<8>;
	let mut v631: R<8>;
	let mut v632: R<8>;
	let mut v633: bool;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v1408: u32;
	let mut v1567: u64;
	let mut v2138: u64;
	let mut v1569: R<8>;
	let mut v1575: R<8>;
	let mut v1746: u32;
	let mut v1878: bool;
	let mut v1924: R<8>;
	let mut v1925: R<8>;
	let mut v1926: R<8>;
	let mut v1933: R<8>;
	let mut v1934: R<8>;
	let mut v1935: R<8>;
	let mut v1936: R<8>;
	let mut v1929: R<8>;
	let mut v1979: R<16>;
	let mut v1981: u64;
	let mut v2158: u64;
	let mut v1983: R<8>;
	let mut v1985: R<8>;
	let mut v1987: R<8>;
	let mut v1988: R<8>;
	let mut v1989: bool;
	let mut v1992: R<8>;
	let mut v679: R<8>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v682: R<8>;
	let mut v640: R<16>;
	let mut v642: u64;
	let mut v2078: u64;
	let mut v647: u64;
	let mut v2080: u64;
	let mut v652: u64;
	let mut v2082: u64;
	let mut v657: u64;
	let mut v2084: u64;
	let mut v676: R<8>;
	let mut v677: bool;
	let mut v1578: u32;
	let mut v1655: u64;
	let mut v2146: u64;
	let mut v1657: R<8>;
	let mut v1663: R<8>;
	let mut v1889: R<8>;
	let mut v1890: R<8>;
	let mut v1891: bool;
	let mut v1880: R<8>;
	let mut v1937: bool;
	let mut v1996: R<16>;
	let mut v2160: u64;
	let mut v1998: R<8>;
	let mut v2001: R<16>;
	let mut v2008: R<8>;
	let mut v2009: u32;
	let mut v2010: R<8>;
	let mut v2011: R<8>;
	let mut v2004: R<8>;
	let mut v691: bool;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v686: bool;
	let mut v784: u32;
	let mut v1415: u64;
	let mut v2116: u64;
	let mut v1417: R<8>;
	let mut v1422: R<16>;
	let mut v2118: u64;
	let mut v1423: R<16>;
	let mut v2120: u64;
	let mut v1426: R<16>;
	let mut v1430: R<8>;
	let mut v1431: bool;
	let mut v1666: u32;
	let mut v1753: u64;
	let mut v2154: u64;
	let mut v1755: R<8>;
	let mut v1756: R<8>;
	let mut v1758: R<8>;
	let mut v1765: R<8>;
	let mut v1894: R<8>;
	let mut v1897: R<8>;
	let mut v1898: R<8>;
	let mut v1899: R<8>;
	let mut v1900: R<8>;
	let mut v1901: R<8>;
	let mut v1902: R<8>;
	let mut v1903: bool;
	let mut v1881: R<8>;
	let mut v1885: R<8>;
	let mut v1886: bool;
	let mut v1948: R<8>;
	let mut v1949: R<8>;
	let mut v1950: bool;
	let mut v1939: R<8>;
	let mut v2012: bool;
	let mut v2005: R<8>;
	let mut v2006: bool;
	let mut v693: R<8>;
	let mut v694: u32;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v698: u32;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<8>;
	let mut v702: R<8>;
	let mut v704: R<8>;
	let mut v707: R<8>;
	let mut v716: R<8>;
	let mut v717: R<8>;
	let mut v718: R<8>;
	let mut v710: R<8>;
	let mut v1434: u32;
	let mut v1585: u64;
	let mut v2140: u64;
	let mut v1587: R<8>;
	let mut v1593: R<8>;
	let mut v1768: u32;
	let mut v1906: R<8>;
	let mut v1909: u32;
	let mut v1953: R<8>;
	let mut v1956: R<8>;
	let mut v1957: R<8>;
	let mut v1958: R<8>;
	let mut v1959: R<8>;
	let mut v1960: R<8>;
	let mut v1961: R<8>;
	let mut v1962: bool;
	let mut v1940: R<8>;
	let mut v1944: R<8>;
	let mut v1945: bool;
	let mut v2022: R<8>;
	let mut v2023: R<8>;
	let mut v2024: bool;
	let mut v2014: R<8>;
	let mut v2052: u32;
	let mut v719: bool;
	let mut v712: R<8>;
	let mut v713: R<8>;
	let mut v714: bool;
	let mut v790: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v793: R<16>;
	let mut v1596: u32;
	let mut v1673: u64;
	let mut v2148: u64;
	let mut v1675: R<8>;
	let mut v1681: R<8>;
	let mut v1965: R<8>;
	let mut v1968: u32;
	let mut v2027: R<16>;
	let mut v2029: u64;
	let mut v2031: R<8>;
	let mut v2032: R<8>;
	let mut v2034: R<8>;
	let mut v2035: R<8>;
	let mut v2036: R<8>;
	let mut v2037: R<8>;
	let mut v2038: R<8>;
	let mut v2039: R<8>;
	let mut v2041: R<8>;
	let mut v2042: R<8>;
	let mut v2043: R<8>;
	let mut v2044: R<8>;
	let mut v2045: R<8>;
	let mut v2046: bool;
	let mut v2015: R<8>;
	let mut v2019: R<8>;
	let mut v721: R<8>;
	let mut v722: u32;
	let mut v724: R<8>;
	let mut v725: R<8>;
	let mut v726: u32;
	let mut v727: u32;
	let mut v728: u32;
	let mut v729: R<8>;
	let mut v730: R<8>;
	let mut v732: R<8>;
	let mut v735: R<8>;
	let mut v744: R<8>;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v738: R<8>;
	let mut v798: R<8>;
	let mut v799: R<16>;
	let mut v802: R<16>;
	let mut v1441: u64;
	let mut v2122: u64;
	let mut v1443: R<8>;
	let mut v1448: R<16>;
	let mut v2124: u64;
	let mut v1449: R<16>;
	let mut v2126: u64;
	let mut v1452: R<16>;
	let mut v1456: R<8>;
	let mut v1457: bool;
	let mut v1684: u32;
	let mut v1775: u64;
	let mut v2156: u64;
	let mut v1777: R<8>;
	let mut v1778: R<8>;
	let mut v1780: R<8>;
	let mut v1787: R<8>;
	let mut v2049: u32;
	let mut v747: bool;
	let mut v740: R<8>;
	let mut v741: R<8>;
	let mut v742: bool;
	let mut v803: R<8>;
	let mut v804: R<8>;
	let mut v806: R<8>;
	let mut v808: R<8>;
	let mut v809: R<8>;
	let mut v811: R<8>;
	let mut v812: R<8>;
	let mut v813: R<8>;
	let mut v815: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v819: R<8>;
	let mut v820: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: bool;
	let mut v1460: u32;
	let mut v1790: u32;
	let mut v749: R<8>;
	let mut v750: u32;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: u32;
	let mut v755: u32;
	let mut v756: u32;
	let mut v757: R<8>;
	let mut v758: R<8>;
	let mut v760: R<8>;
	let mut v763: R<8>;
	let mut v766: R<8>;
	let mut v767: R<8>;
	let mut v768: R<8>;
	let mut v828: R<8>;
	let mut v829: R<8>;
	let mut v830: bool;
	let mut v833: R<8>;
	let mut v834: R<8>;
	let mut v835: R<8>;
	let mut v836: R<8>;
	let mut v769: bool;
	let mut v875: R<8>;
	let mut v884: R<8>;
	let mut v885: R<8>;
	let mut v886: R<8>;
	let mut v878: R<8>;
	let mut v838: u64;
	let mut v2086: u64;
	let mut v843: u64;
	let mut v2088: u64;
	let mut v848: u64;
	let mut v2090: u64;
	let mut v853: u64;
	let mut v2092: u64;
	let mut v872: R<8>;
	let mut v873: bool;
	let mut v1467: u64;
	let mut v2128: u64;
	let mut v1469: R<8>;
	let mut v1474: R<16>;
	let mut v2130: u64;
	let mut v1475: R<16>;
	let mut v2132: u64;
	let mut v1478: R<16>;
	let mut v1482: R<8>;
	let mut v1483: bool;
	let mut v771: R<8>;
	let mut v772: u32;
	let mut v774: R<8>;
	let mut v775: R<8>;
	let mut v776: u32;
	let mut v777: u32;
	let mut v778: u32;
	let mut v779: R<8>;
	let mut v780: R<8>;
	let mut v782: R<8>;
	let mut v887: bool;
	let mut v880: R<8>;
	let mut v881: R<8>;
	let mut v882: bool;
	let mut v980: u32;
	let mut v1486: u32;
	let mut v889: R<8>;
	let mut v890: u32;
	let mut v892: R<8>;
	let mut v893: R<8>;
	let mut v894: u32;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: R<8>;
	let mut v898: R<8>;
	let mut v900: R<8>;
	let mut v903: R<8>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v906: R<8>;
	let mut v915: bool;
	let mut v908: R<8>;
	let mut v909: R<8>;
	let mut v910: bool;
	let mut v986: u64;
	let mut v987: u32;
	let mut v988: u64;
	let mut v989: R<16>;
	let mut v917: R<8>;
	let mut v918: u32;
	let mut v920: R<8>;
	let mut v921: R<8>;
	let mut v922: u32;
	let mut v923: u32;
	let mut v924: u32;
	let mut v925: R<8>;
	let mut v926: R<8>;
	let mut v928: R<8>;
	let mut v931: R<8>;
	let mut v940: R<8>;
	let mut v941: R<8>;
	let mut v942: R<8>;
	let mut v934: R<8>;
	let mut v994: R<8>;
	let mut v995: R<16>;
	let mut v998: R<16>;
	let mut v943: bool;
	let mut v936: R<8>;
	let mut v937: R<8>;
	let mut v938: bool;
	let mut v999: R<8>;
	let mut v1000: R<8>;
	let mut v1002: R<8>;
	let mut v1004: R<8>;
	let mut v1005: R<8>;
	let mut v1007: R<8>;
	let mut v1008: R<8>;
	let mut v1009: R<8>;
	let mut v1011: R<8>;
	let mut v1012: R<8>;
	let mut v1013: R<8>;
	let mut v1015: R<8>;
	let mut v1016: R<8>;
	let mut v1019: R<8>;
	let mut v1020: R<8>;
	let mut v1021: bool;
	let mut v945: R<8>;
	let mut v946: u32;
	let mut v948: R<8>;
	let mut v949: R<8>;
	let mut v950: u32;
	let mut v951: u32;
	let mut v952: u32;
	let mut v953: R<8>;
	let mut v954: R<8>;
	let mut v956: R<8>;
	let mut v959: R<8>;
	let mut v962: R<8>;
	let mut v963: R<8>;
	let mut v964: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: bool;
	let mut v1029: R<8>;
	let mut v1030: R<8>;
	let mut v1031: R<8>;
	let mut v1032: R<8>;
	let mut v965: bool;
	let mut v1071: R<8>;
	let mut v1080: R<8>;
	let mut v1081: R<8>;
	let mut v1082: R<8>;
	let mut v1074: R<8>;
	let mut v1034: u64;
	let mut v2094: u64;
	let mut v1039: u64;
	let mut v2096: u64;
	let mut v1044: u64;
	let mut v2098: u64;
	let mut v1049: u64;
	let mut v2100: u64;
	let mut v1068: R<8>;
	let mut v1069: bool;
	let mut v967: R<8>;
	let mut v968: u32;
	let mut v970: R<8>;
	let mut v971: R<8>;
	let mut v972: u32;
	let mut v973: u32;
	let mut v974: u32;
	let mut v975: R<8>;
	let mut v976: R<8>;
	let mut v978: R<8>;
	let mut v1083: bool;
	let mut v1076: R<8>;
	let mut v1077: R<8>;
	let mut v1078: bool;
	let mut v1176: u32;
	let mut v1085: R<8>;
	let mut v1086: u32;
	let mut v1088: R<8>;
	let mut v1089: R<8>;
	let mut v1090: u32;
	let mut v1091: u32;
	let mut v1092: u32;
	let mut v1093: R<8>;
	let mut v1094: R<8>;
	let mut v1096: R<8>;
	let mut v1099: R<8>;
	let mut v1108: R<8>;
	let mut v1109: R<8>;
	let mut v1110: R<8>;
	let mut v1102: R<8>;
	let mut v1111: bool;
	let mut v1104: R<8>;
	let mut v1105: R<8>;
	let mut v1106: bool;
	let mut v1182: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1185: R<16>;
	let mut v1113: R<8>;
	let mut v1114: u32;
	let mut v1116: R<8>;
	let mut v1117: R<8>;
	let mut v1118: u32;
	let mut v1119: u32;
	let mut v1120: u32;
	let mut v1121: R<8>;
	let mut v1122: R<8>;
	let mut v1124: R<8>;
	let mut v1127: R<8>;
	let mut v1136: R<8>;
	let mut v1137: R<8>;
	let mut v1138: R<8>;
	let mut v1130: R<8>;
	let mut v1190: R<8>;
	let mut v1191: R<16>;
	let mut v1194: R<16>;
	let mut v1139: bool;
	let mut v1132: R<8>;
	let mut v1133: R<8>;
	let mut v1134: bool;
	let mut v1195: R<8>;
	let mut v1196: R<8>;
	let mut v1198: R<8>;
	let mut v1200: R<8>;
	let mut v1201: R<8>;
	let mut v1203: R<8>;
	let mut v1204: R<8>;
	let mut v1205: R<8>;
	let mut v1207: R<8>;
	let mut v1208: R<8>;
	let mut v1209: R<8>;
	let mut v1211: R<8>;
	let mut v1212: R<8>;
	let mut v1215: R<8>;
	let mut v1216: R<8>;
	let mut v1217: bool;
	let mut v1141: R<8>;
	let mut v1142: u32;
	let mut v1144: R<8>;
	let mut v1145: R<8>;
	let mut v1146: u32;
	let mut v1147: u32;
	let mut v1148: u32;
	let mut v1149: R<8>;
	let mut v1150: R<8>;
	let mut v1152: R<8>;
	let mut v1155: R<8>;
	let mut v1158: R<8>;
	let mut v1159: R<8>;
	let mut v1160: R<8>;
	let mut v1220: R<8>;
	let mut v1221: R<8>;
	let mut v1222: bool;
	let mut v1225: R<8>;
	let mut v1226: R<8>;
	let mut v1227: R<8>;
	let mut v1228: R<8>;
	let mut v1161: bool;
	let mut v1267: R<8>;
	let mut v1276: R<8>;
	let mut v1277: R<8>;
	let mut v1278: R<8>;
	let mut v1270: R<8>;
	let mut v1230: u64;
	let mut v2102: u64;
	let mut v1235: u64;
	let mut v2104: u64;
	let mut v1240: u64;
	let mut v2106: u64;
	let mut v1245: u64;
	let mut v2108: u64;
	let mut v1264: R<8>;
	let mut v1265: bool;
	let mut v1163: R<8>;
	let mut v1164: u32;
	let mut v1166: R<8>;
	let mut v1167: R<8>;
	let mut v1168: u32;
	let mut v1169: u32;
	let mut v1170: u32;
	let mut v1171: R<8>;
	let mut v1172: R<8>;
	let mut v1174: R<8>;
	let mut v1279: bool;
	let mut v1272: R<8>;
	let mut v1273: R<8>;
	let mut v1274: bool;
	let mut v1372: u32;
	let mut v1281: R<8>;
	let mut v1282: u32;
	let mut v1284: R<8>;
	let mut v1285: R<8>;
	let mut v1286: u32;
	let mut v1287: u32;
	let mut v1288: u32;
	let mut v1289: R<8>;
	let mut v1290: R<8>;
	let mut v1292: R<8>;
	let mut v1295: R<8>;
	let mut v1304: R<8>;
	let mut v1305: R<8>;
	let mut v1306: R<8>;
	let mut v1298: R<8>;
	let mut v1307: bool;
	let mut v1300: R<8>;
	let mut v1301: R<8>;
	let mut v1302: bool;
	let mut v1309: R<8>;
	let mut v1310: u32;
	let mut v1312: R<8>;
	let mut v1313: R<8>;
	let mut v1314: u32;
	let mut v1315: u32;
	let mut v1316: u32;
	let mut v1317: R<8>;
	let mut v1318: R<8>;
	let mut v1320: R<8>;
	let mut v1323: R<8>;
	let mut v1332: R<8>;
	let mut v1333: R<8>;
	let mut v1334: R<8>;
	let mut v1326: R<8>;
	let mut v1335: bool;
	let mut v1328: R<8>;
	let mut v1329: R<8>;
	let mut v1330: bool;
	let mut v1337: R<8>;
	let mut v1338: u32;
	let mut v1340: R<8>;
	let mut v1341: R<8>;
	let mut v1342: u32;
	let mut v1343: u32;
	let mut v1344: u32;
	let mut v1345: R<8>;
	let mut v1346: R<8>;
	let mut v1348: R<8>;
	let mut v1351: R<8>;
	let mut v1354: R<8>;
	let mut v1355: R<8>;
	let mut v1356: R<8>;
	let mut v1357: bool;
	let mut v1359: R<8>;
	let mut v1360: u32;
	let mut v1362: R<8>;
	let mut v1363: R<8>;
	let mut v1364: u32;
	let mut v1365: u32;
	let mut v1366: u32;
	let mut v1367: R<8>;
	let mut v1368: R<8>;
	let mut v1370: R<8>;
	'b5: {
		v11 = k;
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v30 = R([vdupq_n_u32(0); 8]);
		v46 = 0u64;
		v49 = 0u32;
		v62 = 0u64;
		v69 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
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
	v104 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v105 = (fp as u64).wrapping_add(11776);
	v106 = (fp as u64).wrapping_add(56320);
	(((v106.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v106.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v106.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v106.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v106.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v106.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v106.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v106.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v106.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v125 = (fp as u64).wrapping_add(16896);
	v127 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v106 as u64) as *const u8, (v127 as u64) as *mut u8, 72);
	v129 = (fp as u64).wrapping_add(54528);
	core::ptr::copy((v106 as u64) as *const u8, (v129 as u64) as *mut u8, 72);
	v133 = (((v69 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v137 = v12.wrapping_add(((((v133 & ((!63u64)))) as u64)));
	v138 = (fp as u64).wrapping_add(57344);
	v139 = v138.wrapping_add(0u64);
	v140 = v129.wrapping_add(0u64);
	core::ptr::copy((v140 as u64) as *const u8, (v139 as u64) as *mut u8, 72);
	(((v138.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v137);
	v144 = (fp as u64).wrapping_add(14336);
	core::ptr::copy((v138 as u64) as *const u8, (v105 as u64) as *mut u8, 80);
	if ((v69 == 0u32)) {
		return;
	} else {
		(v151, v152, v153) = (v11, splat(v69 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v154 = any(&v151);
				if v154 {
					v161 = cgt_r(sub_r(v152, v153), splat(1u32 as u32));
					v162 = and_r(v151, v161);
					v163 = any(&v162);
					if v163 {
						v167 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v153, v152).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v172 = ld_u32((0u64.wrapping_add((v12 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v162, v167), 136);
						v173 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v172.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
						v177 = cle_r(add_r(v173, mul_r(splat(2u32 as u32), v167)), v104);
						v178 = and_r(v162, v177);
						v179 = bic_r(v162, v177);
						v180 = bsl_r(v178, v167, v153);
						v181 = bsl_r(v179, v167, v152);
						(v151, v152, v153) = (v162, v181, v180);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v156 = all_eq_r(&v153, &v11);
			if ((!v156)) {
				(v203, v204) = (v11, v11);
				'l20: loop {
					v205 = any(&v203);
					if v205 {
						v207 = iota(cx.lid0 % 32);
						v208 = (words8(v207)[first(&v203) & 31] as u32);
						v210 = ceq_r(v207, splat(v208 as u32));
						v211 = and_r(v203, v210);
						v212 = (words8(v153)[first(&v211) & 31] as u32);
						v213 = (words8(v104)[first(&v211) & 31] as u32);
						b12_label_leaves_mixed(cx, fp.wrapping_add(51712), v211[0], v211[1], v211[2], v211[3], v211[4], v211[5], v211[6], v211[7], v105, v212, v213);
						v215 = bic_r(v203, v211);
						(v203, v204) = (v215, v211);
						continue 'l20;
					} else {
						return;
					}
				}
			} else {
				'b30: {
					'b25: {
						v185 = (words8(v153)[first(&v11) & 31] as u32);
						v186 = (fp as u64).wrapping_add(20224);
						v189 = v12.wrapping_add((((v185 as u64)).wrapping_mul(136u64)));
						core::ptr::copy((v189 as u64) as *const u8, (v186 as u64) as *mut u8, 136);
						v191 = (fp as u64).wrapping_add(51968);
						core::ptr::copy((v189 as u64) as *const u8, (v191 as u64) as *mut u8, 136);
						v193 = (fp as u64).wrapping_add(66816);
						core::ptr::copy((v189 as u64) as *const u8, (v193 as u64) as *mut u8, 136);
						v195 = (fp as u64).wrapping_add(66940);
						v196 = (((v195 as u64)) as *const u32).read_unaligned();
						v197 = v105.wrapping_add(64u64);
						v198 = (((v197 as u64)) as *const u64).read_unaligned();
						v200 = (((v198.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v200 == v196)) {
							v218 = (((v105 as u64)) as *const u64).read_unaligned();
							v219 = (((v197 as u64)) as *const u64).read_unaligned();
							v221 = (((v219.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v223 = v218.wrapping_sub(((v221 as u64)));
							(v227, v228) = (v30, v223);
							break 'b25;
						} else {
							if ((v200 == 0u32)) {
								v233 = 0u64;
								break 'b30;
							} else {
								(v227, v228) = (v11, v46);
								break 'b25;
							}
						}
					}
					v229 = any(&v227);
					if v229 {
						'b35: {
							v260 = (((v197 as u64)) as *const u64).read_unaligned();
							v262 = (((v260.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v262 == v196)) {
								v267 = (((v105.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v268 = (((v197 as u64)) as *const u64).read_unaligned();
								v270 = (((v268.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v273 = if any(&v227) { v267.wrapping_sub(((v270 as u64))) } else { v228 };
								(v277, v278) = (v30, v273);
								break 'b35;
							} else {
								if ((v262 == 0u32)) {
									v281 = if any(&v227) { 0u64 } else { v228 };
									v233 = v281;
									break 'b30;
								} else {
									(v277, v278) = (v227, v228);
									break 'b35;
								}
							}
						}
						v279 = any(&v277);
						if v279 {
							'b47: {
								v284 = (((v197 as u64)) as *const u64).read_unaligned();
								v286 = (((v284.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v286 == v196)) {
									v291 = (((v105.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v292 = (((v197 as u64)) as *const u64).read_unaligned();
									v294 = (((v292.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v297 = if any(&v277) { v291.wrapping_sub(((v294 as u64))) } else { v278 };
									(v301, v302) = (v30, v297);
									break 'b47;
								} else {
									if ((v286 == 0u32)) {
										v305 = if any(&v277) { 0u64 } else { v278 };
										v233 = v305;
										break 'b30;
									} else {
										(v301, v302) = (v277, v278);
										break 'b47;
									}
								}
							}
							v303 = any(&v301);
							if v303 {
								'b63: {
									v308 = (((v197 as u64)) as *const u64).read_unaligned();
									v310 = (((v308.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v310 == v196)) {
										v315 = (((v105.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v316 = (((v197 as u64)) as *const u64).read_unaligned();
										v318 = (((v316.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v321 = if any(&v301) { v315.wrapping_sub(((v318 as u64))) } else { v302 };
										(v325, v326) = (v30, v321);
										break 'b63;
									} else {
										if ((v310 == 0u32)) {
											v329 = if any(&v301) { 0u64 } else { v302 };
											v233 = v329;
											break 'b30;
										} else {
											(v325, v326) = (v301, v302);
											break 'b63;
										}
									}
								}
								v327 = any(&v325);
								if v327 {
									'b80: {
										v332 = (((v197 as u64)) as *const u64).read_unaligned();
										v334 = (((v332.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v334 == v196)) {
											v339 = (((v105.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v340 = (((v197 as u64)) as *const u64).read_unaligned();
											v342 = (((v340.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v345 = if any(&v325) { v339.wrapping_sub(((v342 as u64))) } else { v326 };
											(v349, v350) = (v30, v345);
											break 'b80;
										} else {
											if ((v334 == 0u32)) {
												v353 = if any(&v325) { 0u64 } else { v326 };
												v233 = v353;
												break 'b30;
											} else {
												(v349, v350) = (v325, v326);
												break 'b80;
											}
										}
									}
									v351 = any(&v349);
									if v351 {
										'b108: {
											v356 = (((v197 as u64)) as *const u64).read_unaligned();
											v358 = (((v356.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v358 == v196)) {
												v363 = (((v105.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v364 = (((v197 as u64)) as *const u64).read_unaligned();
												v366 = (((v364.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v369 = if any(&v349) { v363.wrapping_sub(((v366 as u64))) } else { v350 };
												(v373, v374) = (v30, v369);
												break 'b108;
											} else {
												if ((v358 == 0u32)) {
													v377 = if any(&v349) { 0u64 } else { v350 };
													v233 = v377;
													break 'b30;
												} else {
													(v373, v374) = (v349, v350);
													break 'b108;
												}
											}
										}
										v375 = any(&v373);
										if v375 {
											'b128: {
												v380 = (((v197 as u64)) as *const u64).read_unaligned();
												v382 = (((v380.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v382 == v196)) {
													v387 = (((v105.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v388 = (((v197 as u64)) as *const u64).read_unaligned();
													v390 = (((v388.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v393 = if any(&v373) { v387.wrapping_sub(((v390 as u64))) } else { v374 };
													(v397, v398) = (v30, v393);
													break 'b128;
												} else {
													if ((v382 == 0u32)) {
														v401 = if any(&v373) { 0u64 } else { v374 };
														v233 = v401;
														break 'b30;
													} else {
														(v397, v398) = (v373, v374);
														break 'b128;
													}
												}
											}
											v399 = any(&v397);
											if v399 {
												'b167: {
													v404 = (((v197 as u64)) as *const u64).read_unaligned();
													v406 = (((v404.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v406 == v196)) {
														v411 = (((v105.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v412 = (((v197 as u64)) as *const u64).read_unaligned();
														v414 = (((v412.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v417 = if any(&v397) { v411.wrapping_sub(((v414 as u64))) } else { v398 };
														(v421, v422) = (v30, v417);
														break 'b167;
													} else {
														if ((v406 == 0u32)) {
															v425 = if any(&v397) { 0u64 } else { v398 };
															v233 = v425;
															break 'b30;
														} else {
															(v421, v422) = (v397, v398);
															break 'b167;
														}
													}
												}
												v423 = if any(&v421) { 0u64 } else { v422 };
												v233 = v423;
												break 'b30;
											} else {
												v233 = v398;
												break 'b30;
											}
										} else {
											v233 = v374;
											break 'b30;
										}
									} else {
										v233 = v350;
										break 'b30;
									}
								} else {
									v233 = v326;
									break 'b30;
								}
							} else {
								v233 = v302;
								break 'b30;
							}
						} else {
							v233 = v278;
							break 'b30;
						}
					} else {
						v233 = v228;
						break 'b30;
					}
				}
				v234 = (((v193 as u64)) as *const u32).read_unaligned();
				v236 = v233.wrapping_add(((v234 as u64)));
				v238 = (((v105.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v239 = (fp as u64).wrapping_add(56320);
				v240 = v239.wrapping_add(16u64);
				core::ptr::copy((v191 as u64) as *const u8, (v240 as u64) as *mut u8, 136);
				v242 = (fp as u64).wrapping_add(24576);
				v243 = v242.wrapping_add(16u64);
				core::ptr::copy((v191 as u64) as *const u8, (v243 as u64) as *mut u8, 136);
				(((v242.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v236);
				(((v242.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v238);
				v249 = (fp as u64).wrapping_add(20232);
				v250 = (((v249 as u64)) as *const u32).read_unaligned();
				v251 = v250.checked_div(32u32).unwrap_or(0);
				v253 = v251.wrapping_add(2u32.wrapping_mul(v185));
				v255 = clt_r(v104, splat(v253 as u32));
				v256 = and_r(v11, v255);
				v257 = bic_r(v11, v256);
				v258 = any(&v257);
				if v258 {
					v428 = sub_r(v104, splat(v253 as u32));
					v429 = (fp as u64).wrapping_add(20228);
					v430 = (((v429 as u64)) as *const u32).read_unaligned();
					v431 = mul_r(v428, splat(32u32 as u32));
					v433 = cge_r(v431, splat(v430 as u32));
					v434 = and_r(v257, v433);
					v435 = orr_r(v256, v434);
					v436 = bic_r(v257, v435);
					v437 = any(&v436);
					if v437 {
						'b46: {
							v440 = (((v242 as u64)) as *const u64).read_unaligned();
							v441 = (fp as u64).wrapping_add(20308);
							v442 = (((v441 as u64)) as *const u32).read_unaligned();
							v445 = v440.wrapping_add(((((v442 as i32)) as u64)));
							v448 = cle_r(add_r(v431, splat(32u32 as u32)), splat(v430 as u32));
							v449 = bic_r(v436, v448);
							v450 = bsl_r(v449, splat(0u32 as u32), splat(1u32 as u32));
							v451 = all_eq_r(&v450, &v436);
							if v451 {
								v454 = (words8(v450)[first(&v436) & 31] as u32);
								v456 = bsl_r(v436, splat(if ((v454 != 0u32)) { u32::MAX } else { 0 }), splat(if v451 { u32::MAX } else { 0 }));
								v459 = v456;
								break 'b46;
							} else {
								v459 = splat(if v451 { u32::MAX } else { 0 });
								break 'b46;
							}
						}
						v461 = (words8(and_r(v459, splat(1)))[first(&v436) & 31] as i32);
						if ((!((v461 != 0)))) {
							v465 = sub_r(splat(v430 as u32), v431);
							v467 = clt_r(splat(32u32 as u32), v465);
							v468 = bic_r(v436, v467);
							v469 = bsl_r(v468, v465, splat(32u32 as u32));
							(v472, v473) = (v436, v436);
							'l54: loop {
								v474 = any(&v472);
								if v474 {
									v476 = iota(cx.lid0 % 32);
									v477 = (words8(v476)[first(&v472) & 31] as u32);
									v479 = ceq_r(v476, splat(v477 as u32));
									v480 = and_r(v472, v479);
									v481 = (words8(v428)[first(&v480) & 31] as u32);
									v482 = (words8(v431)[first(&v480) & 31] as u32);
									v483 = (words8(v469)[first(&v480) & 31] as u32);
									b13_label_leaves_tail(cx, fp.wrapping_add(51712), v480[0], v480[1], v480[2], v480[3], v480[4], v480[5], v480[6], v480[7], v242, v445, v253, v481, v482, v483);
									v485 = bic_r(v472, v480);
									(v472, v473) = (v485, v480);
									continue 'l54;
								} else {
									return;
								}
							}
						} else {
							if v437 {
								'b68: {
									if v437 {
										if ((0u32 < v71)) {
											(v490, v491) = (v436, 0u32);
											'l71: loop {
												'b85: {
													v495 = (((base_on(&v490, (v13.wrapping_add((((v491 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v496 = (v495 & 255u32);
													if ((v496 != 18u32)) {
														if ((v496 != 19u32)) {
															if ((v496 != 21u32)) {
																if ((v496 != 22u32)) {
																	v520 = bsl_r(v490, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
																	v499 = v520;
																	break 'b68;
																} else {
																	break 'b85;
																}
															} else {
																break 'b85;
															}
														} else {
															break 'b85;
														}
													} else {
														break 'b85;
													}
												}
												v508 = bic_r(v490, v435);
												v509 = any(&v508);
												if v509 {
													v523 = v491.wrapping_add(1u32);
													if v509 {
														if ((v523 < v71)) {
															(v490, v491) = (v508, v523);
															continue 'l71;
														} else {
															v499 = splat(if false { u32::MAX } else { 0 });
															break 'b68;
														}
													} else {
														v499 = splat(if false { u32::MAX } else { 0 });
														break 'b68;
													}
												} else {
													v499 = splat(if false { u32::MAX } else { 0 });
													break 'b68;
												}
											}
										} else {
											v499 = splat(if false { u32::MAX } else { 0 });
											break 'b68;
										}
									} else {
										v499 = splat(if false { u32::MAX } else { 0 });
										break 'b68;
									}
								}
								v500 = bic_r(v436, v435);
								v501 = any(&v500);
								if v501 {
									'b88: {
										v531 = (words8(v499)[first(&v500) & 31] != 0);
										if v531 {
											'b95: {
												v534 = bsl_r(v500, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
												v536 = (words8(and_r(v534, splat(1)))[first(&v500) & 31] as i32);
												v537 = (v536 != 0);
												if v537 {
													v550 = 16u32;
													break 'b95;
												} else {
													v548 = (((v243.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v550 = v548;
													break 'b95;
												}
											}
											'b113: {
												if v537 {
													v559 = 16u32;
													break 'b113;
												} else {
													v557 = (((v243.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v559 = v557;
													break 'b113;
												}
											}
											'b123: {
												v560 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v431.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v561 = false;
												if v561 {
													v570 = 16u32;
													break 'b123;
												} else {
													v568 = (((v243.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v570 = v568;
													break 'b123;
												}
											}
											'b141: {
												v571 = mul_r(v560, splat(v570 as u32));
												if v561 {
													v580 = 16u32;
													break 'b141;
												} else {
													v578 = (((v243.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v580 = v578;
													break 'b141;
												}
											}
											'b171: {
												v581 = add_r(v571, splat(v580 as u32));
												v583 = add_r(v581, and_r(v431, splat(1023u32 as u32)));
												if v501 {
													(v585, v586) = (v500, 0u32);
													'l170: loop {
														'b205: {
															v587 = (((base_on(&v585, (v242 as u64)) as u64)) as *const u64).read_unaligned();
															v588 = cat_w(v583, R([vdupq_n_u32(0); 8]));
															v589 = v586.wrapping_mul(4u32);
															v590 = (v589 as u64);
															v591 = add64(v588, splat64(v590 as u64));
															v592 = any(&v585);
															if v592 {
																v601 = ld_u32((0u64.wrapping_add((v590 as u64)).wrapping_add((v587 as u64))) as *const u8, ix_on(v585, v583), 1);
																v602 = cat_w(v601, R([vdupq_n_u32(0); 8]));
																v605 = v602;
																break 'b205;
															} else {
																v605 = splat64(v62 as u64);
																break 'b205;
															}
														}
														'b249: {
															v606 = lo::<8, 16>(v605);
															v607 = and_r(v606, splat(255u32 as u32));
															v609 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v606.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v611 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v606.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v612 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v606.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v614 = clt_r(v607, v609);
															v615 = bic_r(v585, v614);
															v616 = bsl_r(v615, v607, v609);
															v618 = clt_r(v611, v612);
															v619 = bic_r(v585, v618);
															v620 = bsl_r(v619, v611, v612);
															v622 = clt_r(v616, v620);
															v623 = bic_r(v585, v622);
															v626 = cge_r(bsl_r(v623, v616, v620), splat(v550 as u32));
															v627 = and_r(v585, v626);
															v628 = any(&v627);
															if v628 {
																'b266: {
																	v631 = cge_r(v607, splat(v550 as u32));
																	v632 = and_r(v627, v631);
																	v633 = any(&v632);
																	if v633 {
																		v679 = add_r(v431, splat(v589 as u32));
																		(v688, v689, v690) = (v632, v632, splat(v49 as u32));
																		'l265: loop {
																			v691 = any(&v688);
																			if v691 {
																				v693 = iota(cx.lid0 % 32);
																				v694 = (words8(v693)[first(&v688) & 31] as u32);
																				v696 = ceq_r(v693, splat(v694 as u32));
																				v697 = and_r(v688, v696);
																				v698 = (words8(v679)[first(&v697) & 31] as u32);
																				v699 = (words8(v607)[first(&v697) & 31] as u32);
																				v700 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v697[0], v697[1], v697[2], v697[3], v697[4], v697[5], v697[6], v697[7], v242, v698, v699, v550, v559);
																				v701 = bsl_r(v697, splat(v700 as u32), v690);
																				v702 = bic_r(v688, v697);
																				(v688, v689, v690) = (v702, v697, v701);
																				continue 'l265;
																			} else {
																				v704 = bsl_r(v632, v690, v607);
																				v682 = v704;
																				break 'b266;
																			}
																		}
																	} else {
																		v682 = v607;
																		break 'b266;
																	}
																}
																'b310: {
																	v684 = cge_r(v609, splat(v550 as u32));
																	v685 = and_r(v627, v684);
																	v686 = any(&v685);
																	if v686 {
																		v707 = add_r(add_r(v431, splat(v589 as u32)), splat(1u32 as u32));
																		(v716, v717, v718) = (v685, v685, splat(v49 as u32));
																		'l309: loop {
																			v719 = any(&v716);
																			if v719 {
																				v721 = iota(cx.lid0 % 32);
																				v722 = (words8(v721)[first(&v716) & 31] as u32);
																				v724 = ceq_r(v721, splat(v722 as u32));
																				v725 = and_r(v716, v724);
																				v726 = (words8(v707)[first(&v725) & 31] as u32);
																				v727 = (words8(v609)[first(&v725) & 31] as u32);
																				v728 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v725[0], v725[1], v725[2], v725[3], v725[4], v725[5], v725[6], v725[7], v242, v726, v727, v550, v559);
																				v729 = bsl_r(v725, splat(v728 as u32), v718);
																				v730 = bic_r(v716, v725);
																				(v716, v717, v718) = (v730, v725, v729);
																				continue 'l309;
																			} else {
																				v732 = bsl_r(v685, v718, v609);
																				v710 = v732;
																				break 'b310;
																			}
																		}
																	} else {
																		v710 = v609;
																		break 'b310;
																	}
																}
																'b355: {
																	v712 = cge_r(v611, splat(v550 as u32));
																	v713 = and_r(v627, v712);
																	v714 = any(&v713);
																	if v714 {
																		v735 = add_r(add_r(v431, splat(v589 as u32)), splat(2u32 as u32));
																		(v744, v745, v746) = (v713, v713, splat(v49 as u32));
																		'l354: loop {
																			v747 = any(&v744);
																			if v747 {
																				v749 = iota(cx.lid0 % 32);
																				v750 = (words8(v749)[first(&v744) & 31] as u32);
																				v752 = ceq_r(v749, splat(v750 as u32));
																				v753 = and_r(v744, v752);
																				v754 = (words8(v735)[first(&v753) & 31] as u32);
																				v755 = (words8(v611)[first(&v753) & 31] as u32);
																				v756 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v753[0], v753[1], v753[2], v753[3], v753[4], v753[5], v753[6], v753[7], v242, v754, v755, v550, v559);
																				v757 = bsl_r(v753, splat(v756 as u32), v746);
																				v758 = bic_r(v744, v753);
																				(v744, v745, v746) = (v758, v753, v757);
																				continue 'l354;
																			} else {
																				v760 = bsl_r(v713, v746, v611);
																				v738 = v760;
																				break 'b355;
																			}
																		}
																	} else {
																		v738 = v611;
																		break 'b355;
																	}
																}
																v740 = cge_r(v612, splat(v550 as u32));
																v741 = and_r(v627, v740);
																v742 = any(&v741);
																if v742 {
																	v763 = add_r(add_r(v431, splat(v589 as u32)), splat(3u32 as u32));
																	(v766, v767, v768) = (v741, v741, splat(v49 as u32));
																	'l379: loop {
																		v769 = any(&v766);
																		if v769 {
																			v771 = iota(cx.lid0 % 32);
																			v772 = (words8(v771)[first(&v766) & 31] as u32);
																			v774 = ceq_r(v771, splat(v772 as u32));
																			v775 = and_r(v766, v774);
																			v776 = (words8(v763)[first(&v775) & 31] as u32);
																			v777 = (words8(v612)[first(&v775) & 31] as u32);
																			v778 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v775[0], v775[1], v775[2], v775[3], v775[4], v775[5], v775[6], v775[7], v242, v776, v777, v550, v559);
																			v779 = bsl_r(v775, splat(v778 as u32), v768);
																			v780 = bic_r(v766, v775);
																			(v766, v767, v768) = (v780, v775, v779);
																			continue 'l379;
																		} else {
																			v782 = bsl_r(v741, v768, v612);
																			(v636, v637, v638, v639) = (v682, v710, v738, v782);
																			break 'b249;
																		}
																	}
																} else {
																	(v636, v637, v638, v639) = (v682, v710, v738, v612);
																	break 'b249;
																}
															} else {
																(v636, v637, v638, v639) = (v607, v609, v611, v612);
																break 'b249;
															}
														}
														v640 = fla((fp as u64).wrapping_add(35840), 4);
														v642 = ((v589 as u64)).wrapping_mul(4u64);
														v2078 = v642.wrapping_shl(5u64 as u32);
														{ let v = v636; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2078 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v585, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2078 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v647 = ((v589.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
														v2080 = v647.wrapping_shl(5u64 as u32);
														{ let v = v637; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2080 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v585, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2080 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v652 = ((v589.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
														v2082 = v652.wrapping_shl(5u64 as u32);
														{ let v = v638; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2082 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v585, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2082 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v657 = ((v589.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
														v2084 = v657.wrapping_shl(5u64 as u32);
														{ let v = v639; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2084 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v585, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2084 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v636, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v585);
														prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v637, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v585);
														prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v638, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v585);
														prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v639, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v585);
														v676 = bic_r(v585, v435);
														v677 = any(&v676);
														if v677 {
															v784 = v586.wrapping_add(1u32);
															if v677 {
																if ((v784 < 8u32)) {
																	'b356: {
																		v790 = (((v242 as u64)) as *const u64).read_unaligned();
																		v791 = v784.wrapping_mul(4u32);
																		v792 = (v791 as u64);
																		v793 = add64(v588, splat64(v792 as u64));
																		if v677 {
																			v798 = ld_u32((0u64.wrapping_add((v792 as u64)).wrapping_add((v790 as u64))) as *const u8, ix_on(v676, v583), 1);
																			v799 = cat_w(v798, R([vdupq_n_u32(0); 8]));
																			v802 = v799;
																			break 'b356;
																		} else {
																			v802 = splat64(v62 as u64);
																			break 'b356;
																		}
																	}
																	'b382: {
																		v803 = lo::<8, 16>(v802);
																		v804 = and_r(v803, splat(255u32 as u32));
																		v806 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v803.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v808 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v803.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v809 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v803.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																		v811 = clt_r(v804, v806);
																		v812 = bic_r(v676, v811);
																		v813 = bsl_r(v812, v804, v806);
																		v815 = clt_r(v808, v809);
																		v816 = bic_r(v676, v815);
																		v817 = bsl_r(v816, v808, v809);
																		v819 = clt_r(v813, v817);
																		v820 = bic_r(v676, v819);
																		v823 = cge_r(bsl_r(v820, v813, v817), splat(v550 as u32));
																		v824 = and_r(v676, v823);
																		v825 = any(&v824);
																		if v825 {
																			'b390: {
																				v828 = cge_r(v804, splat(v550 as u32));
																				v829 = and_r(v824, v828);
																				v830 = any(&v829);
																				if v830 {
																					v875 = add_r(v431, splat(v791 as u32));
																					(v884, v885, v886) = (v829, v829, splat(v49 as u32));
																					'l389: loop {
																						v887 = any(&v884);
																						if v887 {
																							v889 = iota(cx.lid0 % 32);
																							v890 = (words8(v889)[first(&v884) & 31] as u32);
																							v892 = ceq_r(v889, splat(v890 as u32));
																							v893 = and_r(v884, v892);
																							v894 = (words8(v875)[first(&v893) & 31] as u32);
																							v895 = (words8(v804)[first(&v893) & 31] as u32);
																							v896 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v893[0], v893[1], v893[2], v893[3], v893[4], v893[5], v893[6], v893[7], v242, v894, v895, v550, v559);
																							v897 = bsl_r(v893, splat(v896 as u32), v886);
																							v898 = bic_r(v884, v893);
																							(v884, v885, v886) = (v898, v893, v897);
																							continue 'l389;
																						} else {
																							v900 = bsl_r(v829, v886, v804);
																							v878 = v900;
																							break 'b390;
																						}
																					}
																				} else {
																					v878 = v804;
																					break 'b390;
																				}
																			}
																			'b404: {
																				v880 = cge_r(v806, splat(v550 as u32));
																				v881 = and_r(v824, v880);
																				v882 = any(&v881);
																				if v882 {
																					v903 = add_r(add_r(v431, splat(v791 as u32)), splat(1u32 as u32));
																					(v912, v913, v914) = (v881, v881, splat(v49 as u32));
																					'l403: loop {
																						v915 = any(&v912);
																						if v915 {
																							v917 = iota(cx.lid0 % 32);
																							v918 = (words8(v917)[first(&v912) & 31] as u32);
																							v920 = ceq_r(v917, splat(v918 as u32));
																							v921 = and_r(v912, v920);
																							v922 = (words8(v903)[first(&v921) & 31] as u32);
																							v923 = (words8(v806)[first(&v921) & 31] as u32);
																							v924 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v921[0], v921[1], v921[2], v921[3], v921[4], v921[5], v921[6], v921[7], v242, v922, v923, v550, v559);
																							v925 = bsl_r(v921, splat(v924 as u32), v914);
																							v926 = bic_r(v912, v921);
																							(v912, v913, v914) = (v926, v921, v925);
																							continue 'l403;
																						} else {
																							v928 = bsl_r(v881, v914, v806);
																							v906 = v928;
																							break 'b404;
																						}
																					}
																				} else {
																					v906 = v806;
																					break 'b404;
																				}
																			}
																			'b416: {
																				v908 = cge_r(v808, splat(v550 as u32));
																				v909 = and_r(v824, v908);
																				v910 = any(&v909);
																				if v910 {
																					v931 = add_r(add_r(v431, splat(v791 as u32)), splat(2u32 as u32));
																					(v940, v941, v942) = (v909, v909, splat(v49 as u32));
																					'l415: loop {
																						v943 = any(&v940);
																						if v943 {
																							v945 = iota(cx.lid0 % 32);
																							v946 = (words8(v945)[first(&v940) & 31] as u32);
																							v948 = ceq_r(v945, splat(v946 as u32));
																							v949 = and_r(v940, v948);
																							v950 = (words8(v931)[first(&v949) & 31] as u32);
																							v951 = (words8(v808)[first(&v949) & 31] as u32);
																							v952 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v949[0], v949[1], v949[2], v949[3], v949[4], v949[5], v949[6], v949[7], v242, v950, v951, v550, v559);
																							v953 = bsl_r(v949, splat(v952 as u32), v942);
																							v954 = bic_r(v940, v949);
																							(v940, v941, v942) = (v954, v949, v953);
																							continue 'l415;
																						} else {
																							v956 = bsl_r(v909, v942, v808);
																							v934 = v956;
																							break 'b416;
																						}
																					}
																				} else {
																					v934 = v808;
																					break 'b416;
																				}
																			}
																			v936 = cge_r(v809, splat(v550 as u32));
																			v937 = and_r(v824, v936);
																			v938 = any(&v937);
																			if v938 {
																				v959 = add_r(add_r(v431, splat(v791 as u32)), splat(3u32 as u32));
																				(v962, v963, v964) = (v937, v937, splat(v49 as u32));
																				'l424: loop {
																					v965 = any(&v962);
																					if v965 {
																						v967 = iota(cx.lid0 % 32);
																						v968 = (words8(v967)[first(&v962) & 31] as u32);
																						v970 = ceq_r(v967, splat(v968 as u32));
																						v971 = and_r(v962, v970);
																						v972 = (words8(v959)[first(&v971) & 31] as u32);
																						v973 = (words8(v809)[first(&v971) & 31] as u32);
																						v974 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v971[0], v971[1], v971[2], v971[3], v971[4], v971[5], v971[6], v971[7], v242, v972, v973, v550, v559);
																						v975 = bsl_r(v971, splat(v974 as u32), v964);
																						v976 = bic_r(v962, v971);
																						(v962, v963, v964) = (v976, v971, v975);
																						continue 'l424;
																					} else {
																						v978 = bsl_r(v937, v964, v809);
																						(v833, v834, v835, v836) = (v878, v906, v934, v978);
																						break 'b382;
																					}
																				}
																			} else {
																				(v833, v834, v835, v836) = (v878, v906, v934, v809);
																				break 'b382;
																			}
																		} else {
																			(v833, v834, v835, v836) = (v804, v806, v808, v809);
																			break 'b382;
																		}
																	}
																	v838 = ((v791 as u64)).wrapping_mul(4u64);
																	v2086 = v838.wrapping_shl(5u64 as u32);
																	{ let v = v833; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2086 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v676, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2086 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v843 = ((v791.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																	v2088 = v843.wrapping_shl(5u64 as u32);
																	{ let v = v834; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2088 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v676, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2088 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v848 = ((v791.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																	v2090 = v848.wrapping_shl(5u64 as u32);
																	{ let v = v835; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2090 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v676, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2090 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v853 = ((v791.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																	v2092 = v853.wrapping_shl(5u64 as u32);
																	{ let v = v836; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2092 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v676, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2092 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v833, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v676);
																	prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v834, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v676);
																	prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v835, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v676);
																	prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v836, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v676);
																	v872 = bic_r(v676, v435);
																	v873 = any(&v872);
																	if v873 {
																		v980 = v784.wrapping_add(1u32);
																		if v873 {
																			if ((v980 < 8u32)) {
																				'b417: {
																					v986 = (((v242 as u64)) as *const u64).read_unaligned();
																					v987 = v980.wrapping_mul(4u32);
																					v988 = (v987 as u64);
																					v989 = add64(v588, splat64(v988 as u64));
																					if v873 {
																						v994 = ld_u32((0u64.wrapping_add((v988 as u64)).wrapping_add((v986 as u64))) as *const u8, ix_on(v872, v583), 1);
																						v995 = cat_w(v994, R([vdupq_n_u32(0); 8]));
																						v998 = v995;
																						break 'b417;
																					} else {
																						v998 = splat64(v62 as u64);
																						break 'b417;
																					}
																				}
																				'b427: {
																					v999 = lo::<8, 16>(v998);
																					v1000 = and_r(v999, splat(255u32 as u32));
																					v1002 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v999.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1004 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v999.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1005 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v999.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																					v1007 = clt_r(v1000, v1002);
																					v1008 = bic_r(v872, v1007);
																					v1009 = bsl_r(v1008, v1000, v1002);
																					v1011 = clt_r(v1004, v1005);
																					v1012 = bic_r(v872, v1011);
																					v1013 = bsl_r(v1012, v1004, v1005);
																					v1015 = clt_r(v1009, v1013);
																					v1016 = bic_r(v872, v1015);
																					v1019 = cge_r(bsl_r(v1016, v1009, v1013), splat(v550 as u32));
																					v1020 = and_r(v872, v1019);
																					v1021 = any(&v1020);
																					if v1021 {
																						'b431: {
																							v1024 = cge_r(v1000, splat(v550 as u32));
																							v1025 = and_r(v1020, v1024);
																							v1026 = any(&v1025);
																							if v1026 {
																								v1071 = add_r(v431, splat(v987 as u32));
																								(v1080, v1081, v1082) = (v1025, v1025, splat(v49 as u32));
																								'l430: loop {
																									v1083 = any(&v1080);
																									if v1083 {
																										v1085 = iota(cx.lid0 % 32);
																										v1086 = (words8(v1085)[first(&v1080) & 31] as u32);
																										v1088 = ceq_r(v1085, splat(v1086 as u32));
																										v1089 = and_r(v1080, v1088);
																										v1090 = (words8(v1071)[first(&v1089) & 31] as u32);
																										v1091 = (words8(v1000)[first(&v1089) & 31] as u32);
																										v1092 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1089[0], v1089[1], v1089[2], v1089[3], v1089[4], v1089[5], v1089[6], v1089[7], v242, v1090, v1091, v550, v559);
																										v1093 = bsl_r(v1089, splat(v1092 as u32), v1082);
																										v1094 = bic_r(v1080, v1089);
																										(v1080, v1081, v1082) = (v1094, v1089, v1093);
																										continue 'l430;
																									} else {
																										v1096 = bsl_r(v1025, v1082, v1000);
																										v1074 = v1096;
																										break 'b431;
																									}
																								}
																							} else {
																								v1074 = v1000;
																								break 'b431;
																							}
																						}
																						'b441: {
																							v1076 = cge_r(v1002, splat(v550 as u32));
																							v1077 = and_r(v1020, v1076);
																							v1078 = any(&v1077);
																							if v1078 {
																								v1099 = add_r(add_r(v431, splat(v987 as u32)), splat(1u32 as u32));
																								(v1108, v1109, v1110) = (v1077, v1077, splat(v49 as u32));
																								'l440: loop {
																									v1111 = any(&v1108);
																									if v1111 {
																										v1113 = iota(cx.lid0 % 32);
																										v1114 = (words8(v1113)[first(&v1108) & 31] as u32);
																										v1116 = ceq_r(v1113, splat(v1114 as u32));
																										v1117 = and_r(v1108, v1116);
																										v1118 = (words8(v1099)[first(&v1117) & 31] as u32);
																										v1119 = (words8(v1002)[first(&v1117) & 31] as u32);
																										v1120 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1117[0], v1117[1], v1117[2], v1117[3], v1117[4], v1117[5], v1117[6], v1117[7], v242, v1118, v1119, v550, v559);
																										v1121 = bsl_r(v1117, splat(v1120 as u32), v1110);
																										v1122 = bic_r(v1108, v1117);
																										(v1108, v1109, v1110) = (v1122, v1117, v1121);
																										continue 'l440;
																									} else {
																										v1124 = bsl_r(v1077, v1110, v1002);
																										v1102 = v1124;
																										break 'b441;
																									}
																								}
																							} else {
																								v1102 = v1002;
																								break 'b441;
																							}
																						}
																						'b451: {
																							v1104 = cge_r(v1004, splat(v550 as u32));
																							v1105 = and_r(v1020, v1104);
																							v1106 = any(&v1105);
																							if v1106 {
																								v1127 = add_r(add_r(v431, splat(v987 as u32)), splat(2u32 as u32));
																								(v1136, v1137, v1138) = (v1105, v1105, splat(v49 as u32));
																								'l450: loop {
																									v1139 = any(&v1136);
																									if v1139 {
																										v1141 = iota(cx.lid0 % 32);
																										v1142 = (words8(v1141)[first(&v1136) & 31] as u32);
																										v1144 = ceq_r(v1141, splat(v1142 as u32));
																										v1145 = and_r(v1136, v1144);
																										v1146 = (words8(v1127)[first(&v1145) & 31] as u32);
																										v1147 = (words8(v1004)[first(&v1145) & 31] as u32);
																										v1148 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1145[0], v1145[1], v1145[2], v1145[3], v1145[4], v1145[5], v1145[6], v1145[7], v242, v1146, v1147, v550, v559);
																										v1149 = bsl_r(v1145, splat(v1148 as u32), v1138);
																										v1150 = bic_r(v1136, v1145);
																										(v1136, v1137, v1138) = (v1150, v1145, v1149);
																										continue 'l450;
																									} else {
																										v1152 = bsl_r(v1105, v1138, v1004);
																										v1130 = v1152;
																										break 'b451;
																									}
																								}
																							} else {
																								v1130 = v1004;
																								break 'b451;
																							}
																						}
																						v1132 = cge_r(v1005, splat(v550 as u32));
																						v1133 = and_r(v1020, v1132);
																						v1134 = any(&v1133);
																						if v1134 {
																							v1155 = add_r(add_r(v431, splat(v987 as u32)), splat(3u32 as u32));
																							(v1158, v1159, v1160) = (v1133, v1133, splat(v49 as u32));
																							'l459: loop {
																								v1161 = any(&v1158);
																								if v1161 {
																									v1163 = iota(cx.lid0 % 32);
																									v1164 = (words8(v1163)[first(&v1158) & 31] as u32);
																									v1166 = ceq_r(v1163, splat(v1164 as u32));
																									v1167 = and_r(v1158, v1166);
																									v1168 = (words8(v1155)[first(&v1167) & 31] as u32);
																									v1169 = (words8(v1005)[first(&v1167) & 31] as u32);
																									v1170 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1167[0], v1167[1], v1167[2], v1167[3], v1167[4], v1167[5], v1167[6], v1167[7], v242, v1168, v1169, v550, v559);
																									v1171 = bsl_r(v1167, splat(v1170 as u32), v1160);
																									v1172 = bic_r(v1158, v1167);
																									(v1158, v1159, v1160) = (v1172, v1167, v1171);
																									continue 'l459;
																								} else {
																									v1174 = bsl_r(v1133, v1160, v1005);
																									(v1029, v1030, v1031, v1032) = (v1074, v1102, v1130, v1174);
																									break 'b427;
																								}
																							}
																						} else {
																							(v1029, v1030, v1031, v1032) = (v1074, v1102, v1130, v1005);
																							break 'b427;
																						}
																					} else {
																						(v1029, v1030, v1031, v1032) = (v1000, v1002, v1004, v1005);
																						break 'b427;
																					}
																				}
																				v1034 = ((v987 as u64)).wrapping_mul(4u64);
																				v2094 = v1034.wrapping_shl(5u64 as u32);
																				{ let v = v1029; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2094 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v872, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2094 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1039 = ((v987.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																				v2096 = v1039.wrapping_shl(5u64 as u32);
																				{ let v = v1030; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2096 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v872, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2096 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1044 = ((v987.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																				v2098 = v1044.wrapping_shl(5u64 as u32);
																				{ let v = v1031; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2098 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v872, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2098 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1049 = ((v987.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																				v2100 = v1049.wrapping_shl(5u64 as u32);
																				{ let v = v1032; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v872, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1029, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v872);
																				prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1030, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v872);
																				prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1031, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v872);
																				prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1032, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v872);
																				v1068 = bic_r(v872, v435);
																				v1069 = any(&v1068);
																				if v1069 {
																					v1176 = v980.wrapping_add(1u32);
																					if v1069 {
																						if ((v1176 < 8u32)) {
																							'b452: {
																								v1182 = (((v242 as u64)) as *const u64).read_unaligned();
																								v1183 = v1176.wrapping_mul(4u32);
																								v1184 = (v1183 as u64);
																								v1185 = add64(v588, splat64(v1184 as u64));
																								if v1069 {
																									v1190 = ld_u32((0u64.wrapping_add((v1184 as u64)).wrapping_add((v1182 as u64))) as *const u8, ix_on(v1068, v583), 1);
																									v1191 = cat_w(v1190, R([vdupq_n_u32(0); 8]));
																									v1194 = v1191;
																									break 'b452;
																								} else {
																									v1194 = splat64(v62 as u64);
																									break 'b452;
																								}
																							}
																							'b462: {
																								v1195 = lo::<8, 16>(v1194);
																								v1196 = and_r(v1195, splat(255u32 as u32));
																								v1198 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1195.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1200 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1195.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1201 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1195.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																								v1203 = clt_r(v1196, v1198);
																								v1204 = bic_r(v1068, v1203);
																								v1205 = bsl_r(v1204, v1196, v1198);
																								v1207 = clt_r(v1200, v1201);
																								v1208 = bic_r(v1068, v1207);
																								v1209 = bsl_r(v1208, v1200, v1201);
																								v1211 = clt_r(v1205, v1209);
																								v1212 = bic_r(v1068, v1211);
																								v1215 = cge_r(bsl_r(v1212, v1205, v1209), splat(v550 as u32));
																								v1216 = and_r(v1068, v1215);
																								v1217 = any(&v1216);
																								if v1217 {
																									'b466: {
																										v1220 = cge_r(v1196, splat(v550 as u32));
																										v1221 = and_r(v1216, v1220);
																										v1222 = any(&v1221);
																										if v1222 {
																											v1267 = add_r(v431, splat(v1183 as u32));
																											(v1276, v1277, v1278) = (v1221, v1221, splat(v49 as u32));
																											'l465: loop {
																												v1279 = any(&v1276);
																												if v1279 {
																													v1281 = iota(cx.lid0 % 32);
																													v1282 = (words8(v1281)[first(&v1276) & 31] as u32);
																													v1284 = ceq_r(v1281, splat(v1282 as u32));
																													v1285 = and_r(v1276, v1284);
																													v1286 = (words8(v1267)[first(&v1285) & 31] as u32);
																													v1287 = (words8(v1196)[first(&v1285) & 31] as u32);
																													v1288 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1285[0], v1285[1], v1285[2], v1285[3], v1285[4], v1285[5], v1285[6], v1285[7], v242, v1286, v1287, v550, v559);
																													v1289 = bsl_r(v1285, splat(v1288 as u32), v1278);
																													v1290 = bic_r(v1276, v1285);
																													(v1276, v1277, v1278) = (v1290, v1285, v1289);
																													continue 'l465;
																												} else {
																													v1292 = bsl_r(v1221, v1278, v1196);
																													v1270 = v1292;
																													break 'b466;
																												}
																											}
																										} else {
																											v1270 = v1196;
																											break 'b466;
																										}
																									}
																									'b476: {
																										v1272 = cge_r(v1198, splat(v550 as u32));
																										v1273 = and_r(v1216, v1272);
																										v1274 = any(&v1273);
																										if v1274 {
																											v1295 = add_r(add_r(v431, splat(v1183 as u32)), splat(1u32 as u32));
																											(v1304, v1305, v1306) = (v1273, v1273, splat(v49 as u32));
																											'l475: loop {
																												v1307 = any(&v1304);
																												if v1307 {
																													v1309 = iota(cx.lid0 % 32);
																													v1310 = (words8(v1309)[first(&v1304) & 31] as u32);
																													v1312 = ceq_r(v1309, splat(v1310 as u32));
																													v1313 = and_r(v1304, v1312);
																													v1314 = (words8(v1295)[first(&v1313) & 31] as u32);
																													v1315 = (words8(v1198)[first(&v1313) & 31] as u32);
																													v1316 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1313[0], v1313[1], v1313[2], v1313[3], v1313[4], v1313[5], v1313[6], v1313[7], v242, v1314, v1315, v550, v559);
																													v1317 = bsl_r(v1313, splat(v1316 as u32), v1306);
																													v1318 = bic_r(v1304, v1313);
																													(v1304, v1305, v1306) = (v1318, v1313, v1317);
																													continue 'l475;
																												} else {
																													v1320 = bsl_r(v1273, v1306, v1198);
																													v1298 = v1320;
																													break 'b476;
																												}
																											}
																										} else {
																											v1298 = v1198;
																											break 'b476;
																										}
																									}
																									'b484: {
																										v1300 = cge_r(v1200, splat(v550 as u32));
																										v1301 = and_r(v1216, v1300);
																										v1302 = any(&v1301);
																										if v1302 {
																											v1323 = add_r(add_r(v431, splat(v1183 as u32)), splat(2u32 as u32));
																											(v1332, v1333, v1334) = (v1301, v1301, splat(v49 as u32));
																											'l483: loop {
																												v1335 = any(&v1332);
																												if v1335 {
																													v1337 = iota(cx.lid0 % 32);
																													v1338 = (words8(v1337)[first(&v1332) & 31] as u32);
																													v1340 = ceq_r(v1337, splat(v1338 as u32));
																													v1341 = and_r(v1332, v1340);
																													v1342 = (words8(v1323)[first(&v1341) & 31] as u32);
																													v1343 = (words8(v1200)[first(&v1341) & 31] as u32);
																													v1344 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1341[0], v1341[1], v1341[2], v1341[3], v1341[4], v1341[5], v1341[6], v1341[7], v242, v1342, v1343, v550, v559);
																													v1345 = bsl_r(v1341, splat(v1344 as u32), v1334);
																													v1346 = bic_r(v1332, v1341);
																													(v1332, v1333, v1334) = (v1346, v1341, v1345);
																													continue 'l483;
																												} else {
																													v1348 = bsl_r(v1301, v1334, v1200);
																													v1326 = v1348;
																													break 'b484;
																												}
																											}
																										} else {
																											v1326 = v1200;
																											break 'b484;
																										}
																									}
																									v1328 = cge_r(v1201, splat(v550 as u32));
																									v1329 = and_r(v1216, v1328);
																									v1330 = any(&v1329);
																									if v1330 {
																										v1351 = add_r(add_r(v431, splat(v1183 as u32)), splat(3u32 as u32));
																										(v1354, v1355, v1356) = (v1329, v1329, splat(v49 as u32));
																										'l489: loop {
																											v1357 = any(&v1354);
																											if v1357 {
																												v1359 = iota(cx.lid0 % 32);
																												v1360 = (words8(v1359)[first(&v1354) & 31] as u32);
																												v1362 = ceq_r(v1359, splat(v1360 as u32));
																												v1363 = and_r(v1354, v1362);
																												v1364 = (words8(v1351)[first(&v1363) & 31] as u32);
																												v1365 = (words8(v1201)[first(&v1363) & 31] as u32);
																												v1366 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1363[0], v1363[1], v1363[2], v1363[3], v1363[4], v1363[5], v1363[6], v1363[7], v242, v1364, v1365, v550, v559);
																												v1367 = bsl_r(v1363, splat(v1366 as u32), v1356);
																												v1368 = bic_r(v1354, v1363);
																												(v1354, v1355, v1356) = (v1368, v1363, v1367);
																												continue 'l489;
																											} else {
																												v1370 = bsl_r(v1329, v1356, v1201);
																												(v1225, v1226, v1227, v1228) = (v1270, v1298, v1326, v1370);
																												break 'b462;
																											}
																										}
																									} else {
																										(v1225, v1226, v1227, v1228) = (v1270, v1298, v1326, v1201);
																										break 'b462;
																									}
																								} else {
																									(v1225, v1226, v1227, v1228) = (v1196, v1198, v1200, v1201);
																									break 'b462;
																								}
																							}
																							v1230 = ((v1183 as u64)).wrapping_mul(4u64);
																							v2102 = v1230.wrapping_shl(5u64 as u32);
																							{ let v = v1225; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2102 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1068, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2102 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1235 = ((v1183.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																							v2104 = v1235.wrapping_shl(5u64 as u32);
																							{ let v = v1226; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2104 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1068, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2104 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1240 = ((v1183.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																							v2106 = v1240.wrapping_shl(5u64 as u32);
																							{ let v = v1227; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2106 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1068, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2106 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1245 = ((v1183.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																							v2108 = v1245.wrapping_shl(5u64 as u32);
																							{ let v = v1228; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2108 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1068, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2108 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1225, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1068);
																							prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1226, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1068);
																							prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1227, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1068);
																							prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1228, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1068);
																							v1264 = bic_r(v1068, v435);
																							v1265 = any(&v1264);
																							if v1265 {
																								v1372 = v1176.wrapping_add(1u32);
																								if v1265 {
																									if ((v1372 < 8u32)) {
																										(v585, v586) = (v1264, v1372);
																										continue 'l170;
																									} else {
																										break 'b171;
																									}
																								} else {
																									break 'b171;
																								}
																							} else {
																								break 'b171;
																							}
																						} else {
																							break 'b171;
																						}
																					} else {
																						break 'b171;
																					}
																				} else {
																					break 'b171;
																				}
																			} else {
																				break 'b171;
																			}
																		} else {
																			break 'b171;
																		}
																	} else {
																		break 'b171;
																	}
																} else {
																	break 'b171;
																}
															} else {
																break 'b171;
															}
														} else {
															break 'b171;
														}
													}
												} else {
													break 'b171;
												}
											}
											'b207: {
												v594 = bic_r(v500, v435);
												v595 = any(&v594);
												if v595 {
													(v1380, v1381) = (v594, 0u32);
													'l206: loop {
														v1382 = fla((fp as u64).wrapping_add(35840), 4);
														v1384 = ((v1381 as u64)).wrapping_mul(4u64);
														v2110 = v1384.wrapping_shl(5u64 as u32);
														v1386 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2110 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v1391 = ld_u64(base_on(&v1380, 0u64.wrapping_add((v445 as u64))), ix_on(v1380, v1386), 24);
														v1392 = fla((fp as u64).wrapping_add(39936), 4);
														v2112 = v1384.wrapping_shl(5u64 as u32);
														v1393 = add64(v1392, splat64(v2112 as u64));
														{ let v = (lo::<8, 16>(v1391)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2112 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1380, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2112 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1396 = fla((fp as u64).wrapping_add(44032), 4);
														v2114 = v1384.wrapping_shl(5u64 as u32);
														v1397 = add64(v1396, splat64(v2114 as u64));
														{ let v = (lo::<8, 16>(shr64(v1391, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1380, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2114 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1401 = bic_r(v1380, v435);
														v1402 = any(&v1401);
														if v1402 {
															v1408 = v1381.wrapping_add(1u32);
															if v1402 {
																if ((v1408 < 32u32)) {
																	v1415 = ((v1408 as u64)).wrapping_mul(4u64);
																	v2116 = v1415.wrapping_shl(5u64 as u32);
																	v1417 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2116 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1422 = ld_u64((0u64.wrapping_add((v445 as u64))) as *const u8, ix_on(v1401, v1417), 24);
																	v2118 = v1415.wrapping_shl(5u64 as u32);
																	v1423 = add64(v1392, splat64(v2118 as u64));
																	{ let v = (lo::<8, 16>(v1422)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2118 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1401, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2118 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v2120 = v1415.wrapping_shl(5u64 as u32);
																	v1426 = add64(v1396, splat64(v2120 as u64));
																	{ let v = (lo::<8, 16>(shr64(v1422, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2120 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1401, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2120 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v1430 = bic_r(v1401, v435);
																	v1431 = any(&v1430);
																	if v1431 {
																		v1434 = v1408.wrapping_add(1u32);
																		if v1431 {
																			if ((v1434 < 32u32)) {
																				v1441 = ((v1434 as u64)).wrapping_mul(4u64);
																				v2122 = v1441.wrapping_shl(5u64 as u32);
																				v1443 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2122 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1448 = ld_u64((0u64.wrapping_add((v445 as u64))) as *const u8, ix_on(v1430, v1443), 24);
																				v2124 = v1441.wrapping_shl(5u64 as u32);
																				v1449 = add64(v1392, splat64(v2124 as u64));
																				{ let v = (lo::<8, 16>(v1448)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2124 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1430, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2124 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v2126 = v1441.wrapping_shl(5u64 as u32);
																				v1452 = add64(v1396, splat64(v2126 as u64));
																				{ let v = (lo::<8, 16>(shr64(v1448, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2126 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1430, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2126 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1456 = bic_r(v1430, v435);
																				v1457 = any(&v1456);
																				if v1457 {
																					v1460 = v1434.wrapping_add(1u32);
																					if v1457 {
																						if ((v1460 < 32u32)) {
																							v1467 = ((v1460 as u64)).wrapping_mul(4u64);
																							v2128 = v1467.wrapping_shl(5u64 as u32);
																							v1469 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2128 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1474 = ld_u64((0u64.wrapping_add((v445 as u64))) as *const u8, ix_on(v1456, v1469), 24);
																							v2130 = v1467.wrapping_shl(5u64 as u32);
																							v1475 = add64(v1392, splat64(v2130 as u64));
																							{ let v = (lo::<8, 16>(v1474)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2130 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1456, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2130 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v2132 = v1467.wrapping_shl(5u64 as u32);
																							v1478 = add64(v1396, splat64(v2132 as u64));
																							{ let v = (lo::<8, 16>(shr64(v1474, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2132 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1456, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2132 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1482 = bic_r(v1456, v435);
																							v1483 = any(&v1482);
																							if v1483 {
																								v1486 = v1460.wrapping_add(1u32);
																								if v1483 {
																									if ((v1486 < 32u32)) {
																										(v1380, v1381) = (v1482, v1486);
																										continue 'l206;
																									} else {
																										break 'b207;
																									}
																								} else {
																									break 'b207;
																								}
																							} else {
																								break 'b207;
																							}
																						} else {
																							break 'b207;
																						}
																					} else {
																						break 'b207;
																					}
																				} else {
																					break 'b207;
																				}
																			} else {
																				break 'b207;
																			}
																		} else {
																			break 'b207;
																		}
																	} else {
																		break 'b207;
																	}
																} else {
																	break 'b207;
																}
															} else {
																break 'b207;
															}
														} else {
															break 'b207;
														}
													}
												} else {
													break 'b207;
												}
											}
											v1404 = bic_r(v594, v435);
											v540 = v1404;
											break 'b88;
										} else {
											v540 = v500;
											break 'b88;
										}
									}
									v541 = any(&v540);
									if v541 {
										if ((0u32 < v71)) {
											(v1494, v1495) = (v540, 0u32);
											'l114: loop {
												'b144: {
													v1499 = (((base_on(&v1494, (v13.wrapping_add((((v1495 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v1500 = (v1499 & 255u32);
													v1501 = v1499.wrapping_shr(8u32 as u32);
													if ((v1500 == 1u32)) {
														'b134: {
															v1512 = any(&v1494);
															if v1512 {
																(v1520, v1521, v1522) = (v1494, 0u32, splat(0u32 as u32));
																'l133: loop {
																	v1523 = fla((fp as u64).wrapping_add(39936), 4);
																	v1525 = ((v1521 as u64)).wrapping_mul(4u64);
																	v2134 = v1525.wrapping_shl(5u64 as u32);
																	v1527 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2134 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1533 = bsl_r(v1520, orr_r(v1522, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1527, splat(65535u32 as u32)), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1521 as u32) % 32) as i32))); r += 1; } R(_o) })), v1522);
																	v1534 = bic_r(v1520, v435);
																	v1535 = any(&v1534);
																	if v1535 {
																		v1542 = v1521.wrapping_add(1u32);
																		if v1535 {
																			if ((v1542 < 32u32)) {
																				v1549 = ((v1542 as u64)).wrapping_mul(4u64);
																				v2136 = v1549.wrapping_shl(5u64 as u32);
																				v1551 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2136 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1557 = bsl_r(v1534, orr_r(v1533, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1551, splat(65535u32 as u32)), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1542 as u32) % 32) as i32))); r += 1; } R(_o) })), v1533);
																				if v1535 {
																					v1560 = v1542.wrapping_add(1u32);
																					if v1535 {
																						if ((v1560 < 32u32)) {
																							v1567 = ((v1560 as u64)).wrapping_mul(4u64);
																							v2138 = v1567.wrapping_shl(5u64 as u32);
																							v1569 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2138 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1575 = bsl_r(v1534, orr_r(v1557, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1569, splat(65535u32 as u32)), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1560 as u32) % 32) as i32))); r += 1; } R(_o) })), v1533);
																							if v1535 {
																								v1578 = v1560.wrapping_add(1u32);
																								if v1535 {
																									if ((v1578 < 32u32)) {
																										v1585 = ((v1578 as u64)).wrapping_mul(4u64);
																										v2140 = v1585.wrapping_shl(5u64 as u32);
																										v1587 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2140 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																										v1593 = bsl_r(v1534, orr_r(v1575, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1587, splat(65535u32 as u32)), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1578 as u32) % 32) as i32))); r += 1; } R(_o) })), v1533);
																										if v1535 {
																											v1596 = v1578.wrapping_add(1u32);
																											if v1535 {
																												if ((v1596 < 32u32)) {
																													(v1520, v1521, v1522) = (v1534, v1596, v1593);
																													continue 'l133;
																												} else {
																													v1537 = v1593;
																													break 'b134;
																												}
																											} else {
																												v1537 = v1593;
																												break 'b134;
																											}
																										} else {
																											v1537 = v1593;
																											break 'b134;
																										}
																									} else {
																										v1537 = v1575;
																										break 'b134;
																									}
																								} else {
																									v1537 = v1575;
																									break 'b134;
																								}
																							} else {
																								v1537 = v1575;
																								break 'b134;
																							}
																						} else {
																							v1537 = v1557;
																							break 'b134;
																						}
																					} else {
																						v1537 = v1557;
																						break 'b134;
																					}
																				} else {
																					v1537 = v1557;
																					break 'b134;
																				}
																			} else {
																				v1537 = v1533;
																				break 'b134;
																			}
																		} else {
																			v1537 = v1533;
																			break 'b134;
																		}
																	} else {
																		v1537 = v1533;
																		break 'b134;
																	}
																}
															} else {
																v1537 = splat(0u32 as u32);
																break 'b134;
															}
														}
														v1538 = bic_r(v1494, v435);
														(v1516, v1517) = (v1538, v1537);
														break 'b144;
													} else {
														if ((v1500 == 2u32)) {
															'b146: {
																v1604 = any(&v1494);
																if v1604 {
																	(v1608, v1609, v1610) = (v1494, 0u32, splat(0u32 as u32));
																	'l145: loop {
																		v1611 = fla((fp as u64).wrapping_add(39936), 4);
																		v1613 = ((v1609 as u64)).wrapping_mul(4u64);
																		v2142 = v1613.wrapping_shl(5u64 as u32);
																		v1615 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v1621 = bsl_r(v1608, orr_r(v1610, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1615.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1609 as u32) % 32) as i32))); r += 1; } R(_o) })), v1610);
																		v1622 = bic_r(v1608, v435);
																		v1623 = any(&v1622);
																		if v1623 {
																			v1630 = v1609.wrapping_add(1u32);
																			if v1623 {
																				if ((v1630 < 32u32)) {
																					v1637 = ((v1630 as u64)).wrapping_mul(4u64);
																					v2144 = v1637.wrapping_shl(5u64 as u32);
																					v1639 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2144 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																					v1645 = bsl_r(v1622, orr_r(v1621, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1639.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1630 as u32) % 32) as i32))); r += 1; } R(_o) })), v1621);
																					if v1623 {
																						v1648 = v1630.wrapping_add(1u32);
																						if v1623 {
																							if ((v1648 < 32u32)) {
																								v1655 = ((v1648 as u64)).wrapping_mul(4u64);
																								v2146 = v1655.wrapping_shl(5u64 as u32);
																								v1657 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2146 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1663 = bsl_r(v1622, orr_r(v1645, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1657.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1648 as u32) % 32) as i32))); r += 1; } R(_o) })), v1621);
																								if v1623 {
																									v1666 = v1648.wrapping_add(1u32);
																									if v1623 {
																										if ((v1666 < 32u32)) {
																											v1673 = ((v1666 as u64)).wrapping_mul(4u64);
																											v2148 = v1673.wrapping_shl(5u64 as u32);
																											v1675 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2148 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																											v1681 = bsl_r(v1622, orr_r(v1663, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1675.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1666 as u32) % 32) as i32))); r += 1; } R(_o) })), v1621);
																											if v1623 {
																												v1684 = v1666.wrapping_add(1u32);
																												if v1623 {
																													if ((v1684 < 32u32)) {
																														(v1608, v1609, v1610) = (v1622, v1684, v1681);
																														continue 'l145;
																													} else {
																														v1625 = v1681;
																														break 'b146;
																													}
																												} else {
																													v1625 = v1681;
																													break 'b146;
																												}
																											} else {
																												v1625 = v1681;
																												break 'b146;
																											}
																										} else {
																											v1625 = v1663;
																											break 'b146;
																										}
																									} else {
																										v1625 = v1663;
																										break 'b146;
																									}
																								} else {
																									v1625 = v1663;
																									break 'b146;
																								}
																							} else {
																								v1625 = v1645;
																								break 'b146;
																							}
																						} else {
																							v1625 = v1645;
																							break 'b146;
																						}
																					} else {
																						v1625 = v1645;
																						break 'b146;
																					}
																				} else {
																					v1625 = v1621;
																					break 'b146;
																				}
																			} else {
																				v1625 = v1621;
																				break 'b146;
																			}
																		} else {
																			v1625 = v1621;
																			break 'b146;
																		}
																	}
																} else {
																	v1625 = splat(0u32 as u32);
																	break 'b146;
																}
															}
															v1626 = bic_r(v1494, v435);
															(v1516, v1517) = (v1626, v1625);
															break 'b144;
														} else {
															if ((v1500 == 3u32)) {
																'b162: {
																	v1692 = (v1501 & 255u32);
																	v1693 = v1501.wrapping_shr(8u32 as u32);
																	v1694 = any(&v1494);
																	if v1694 {
																		(v1698, v1699, v1700) = (v1494, 0u32, splat(0u32 as u32));
																		'l161: loop {
																			v1701 = fla((fp as u64).wrapping_add(44032), 4);
																			v1703 = ((v1699 as u64)).wrapping_mul(4u64);
																			v2150 = v1703.wrapping_shl(5u64 as u32);
																			v1705 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2150 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			v1706 = and_r(v1705, splat(255u32 as u32));
																			v1708 = ceq_r(and_r(v1706, splat(v1692 as u32)), splat(v1692 as u32));
																			v1715 = bsl_r(v1698, orr_r(v1700, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1708, ceq_r(and_r(v1706, splat(v1693 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1699 as u32) % 32) as i32))); r += 1; } R(_o) })), v1700);
																			v1716 = bic_r(v1698, v435);
																			v1717 = any(&v1716);
																			if v1717 {
																				v1724 = v1699.wrapping_add(1u32);
																				if v1717 {
																					if ((v1724 < 32u32)) {
																						v1731 = ((v1724 as u64)).wrapping_mul(4u64);
																						v2152 = v1731.wrapping_shl(5u64 as u32);
																						v1733 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2152 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v1734 = and_r(v1733, splat(255u32 as u32));
																						v1736 = ceq_r(and_r(v1734, splat(v1692 as u32)), splat(v1692 as u32));
																						v1743 = bsl_r(v1716, orr_r(v1715, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1736, ceq_r(and_r(v1734, splat(v1693 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1724 as u32) % 32) as i32))); r += 1; } R(_o) })), v1715);
																						if v1717 {
																							v1746 = v1724.wrapping_add(1u32);
																							if v1717 {
																								if ((v1746 < 32u32)) {
																									v1753 = ((v1746 as u64)).wrapping_mul(4u64);
																									v2154 = v1753.wrapping_shl(5u64 as u32);
																									v1755 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2154 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v1756 = and_r(v1755, splat(255u32 as u32));
																									v1758 = ceq_r(and_r(v1756, splat(v1692 as u32)), splat(v1692 as u32));
																									v1765 = bsl_r(v1716, orr_r(v1743, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1758, ceq_r(and_r(v1756, splat(v1693 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1746 as u32) % 32) as i32))); r += 1; } R(_o) })), v1715);
																									if v1717 {
																										v1768 = v1746.wrapping_add(1u32);
																										if v1717 {
																											if ((v1768 < 32u32)) {
																												v1775 = ((v1768 as u64)).wrapping_mul(4u64);
																												v2156 = v1775.wrapping_shl(5u64 as u32);
																												v1777 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2156 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																												v1778 = and_r(v1777, splat(255u32 as u32));
																												v1780 = ceq_r(and_r(v1778, splat(v1692 as u32)), splat(v1692 as u32));
																												v1787 = bsl_r(v1716, orr_r(v1765, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1780, ceq_r(and_r(v1778, splat(v1693 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1768 as u32) % 32) as i32))); r += 1; } R(_o) })), v1715);
																												if v1717 {
																													v1790 = v1768.wrapping_add(1u32);
																													if v1717 {
																														if ((v1790 < 32u32)) {
																															(v1698, v1699, v1700) = (v1716, v1790, v1787);
																															continue 'l161;
																														} else {
																															v1719 = v1787;
																															break 'b162;
																														}
																													} else {
																														v1719 = v1787;
																														break 'b162;
																													}
																												} else {
																													v1719 = v1787;
																													break 'b162;
																												}
																											} else {
																												v1719 = v1765;
																												break 'b162;
																											}
																										} else {
																											v1719 = v1765;
																											break 'b162;
																										}
																									} else {
																										v1719 = v1765;
																										break 'b162;
																									}
																								} else {
																									v1719 = v1743;
																									break 'b162;
																								}
																							} else {
																								v1719 = v1743;
																								break 'b162;
																							}
																						} else {
																							v1719 = v1743;
																							break 'b162;
																						}
																					} else {
																						v1719 = v1715;
																						break 'b162;
																					}
																				} else {
																					v1719 = v1715;
																					break 'b162;
																				}
																			} else {
																				v1719 = v1715;
																				break 'b162;
																			}
																		}
																	} else {
																		v1719 = splat(0u32 as u32);
																		break 'b162;
																	}
																}
																v1720 = bic_r(v1494, v435);
																(v1516, v1517) = (v1720, v1719);
																break 'b144;
															} else {
																if ((v1500 == 18u32)) {
																	'b180: {
																		v1798 = any(&v1494);
																		if v1798 {
																			(v1802, v1803, v1804) = (v1494, 0u32, splat(0u32 as u32));
																			'l179: loop {
																				v1806 = { let c0: R<8> = add_r(v431, splat(v1803 as u32)); b2_tape_next(cx, fp.wrapping_add(51712), v1802[0], v1802[1], v1802[2], v1802[3], v1802[4], v1802[5], v1802[6], v1802[7], v242, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																				v1811 = bsl_r(v1802, orr_r(v1804, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cne_r(v1806, splat(4294967295u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1803 as u32) % 32) as i32))); r += 1; } R(_o) })), v1804);
																				v1812 = bic_r(v1802, v435);
																				v1813 = any(&v1812);
																				if v1813 {
																					v1820 = v1803.wrapping_add(1u32);
																					if v1813 {
																						if ((v1820 < 32u32)) {
																							(v1802, v1803, v1804) = (v1812, v1820, v1811);
																							continue 'l179;
																						} else {
																							v1815 = v1811;
																							break 'b180;
																						}
																					} else {
																						v1815 = v1811;
																						break 'b180;
																					}
																				} else {
																					v1815 = v1811;
																					break 'b180;
																				}
																			}
																		} else {
																			v1815 = splat(0u32 as u32);
																			break 'b180;
																		}
																	}
																	v1816 = bic_r(v1494, v435);
																	(v1516, v1517) = (v1816, v1815);
																	break 'b144;
																} else {
																	if ((v1500 == 19u32)) {
																		'b200: {
																			v1828 = any(&v1494);
																			if v1828 {
																				(v1832, v1833, v1834) = (v1494, 0u32, splat(0u32 as u32));
																				'l199: loop {
																					v1836 = { let c0: R<8> = add_r(v431, splat(v1833 as u32)); b3_tape_size(cx, fp.wrapping_add(51712), v1832[0], v1832[1], v1832[2], v1832[3], v1832[4], v1832[5], v1832[6], v1832[7], v242, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																					v1841 = bsl_r(v1832, orr_r(v1834, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cgt_r(v1836, splat(1u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1833 as u32) % 32) as i32))); r += 1; } R(_o) })), v1834);
																					v1842 = bic_r(v1832, v435);
																					v1843 = any(&v1842);
																					if v1843 {
																						v1850 = v1833.wrapping_add(1u32);
																						if v1843 {
																							if ((v1850 < 32u32)) {
																								(v1832, v1833, v1834) = (v1842, v1850, v1841);
																								continue 'l199;
																							} else {
																								v1845 = v1841;
																								break 'b200;
																							}
																						} else {
																							v1845 = v1841;
																							break 'b200;
																						}
																					} else {
																						v1845 = v1841;
																						break 'b200;
																					}
																				}
																			} else {
																				v1845 = splat(0u32 as u32);
																				break 'b200;
																			}
																		}
																		v1846 = bic_r(v1494, v435);
																		(v1516, v1517) = (v1846, v1845);
																		break 'b144;
																	} else {
																		if ((v1500 == 21u32)) {
																			'b221: {
																				v1858 = any(&v1494);
																				if v1858 {
																					(v1862, v1863, v1864) = (v1494, 0u32, splat(0u32 as u32));
																					'l220: loop {
																						v1865 = add_r(v431, splat(v1863 as u32));
																						v1866 = b4_tape_end_of(cx, fp.wrapping_add(51712), v1862[0], v1862[1], v1862[2], v1862[3], v1862[4], v1862[5], v1862[6], v1862[7], v242, v1865[0], v1865[1], v1865[2], v1865[3], v1865[4], v1865[5], v1865[6], v1865[7]);
																						v1867 = b5_tape_first_child(cx, fp.wrapping_add(51712), v1862[0], v1862[1], v1862[2], v1862[3], v1862[4], v1862[5], v1862[6], v1862[7], v242, v1865[0], v1865[1], v1865[2], v1865[3], v1865[4], v1865[5], v1865[6], v1865[7]);
																						(v1874, v1875, v1876, v1877) = (v1862, v1867, splat(if false { u32::MAX } else { 0 }), v30);
																						'l242: loop {
																							'b279: {
																								v1878 = any(&v1874);
																								if v1878 {
																									v1889 = cne_r(v1875, splat(4294967295u32 as u32));
																									v1890 = and_r(v1874, v1889);
																									v1891 = any(&v1890);
																									if v1891 {
																										v1894 = b6_tape_flags(cx, fp.wrapping_add(51712), v1890[0], v1890[1], v1890[2], v1890[3], v1890[4], v1890[5], v1890[6], v1890[7], v242, v1875[0], v1875[1], v1875[2], v1875[3], v1875[4], v1875[5], v1875[6], v1875[7]);
																										v1897 = cne_r(and_r(v1894, splat(1u32 as u32)), splat(0u32 as u32));
																										v1898 = and_r(v1890, v1897);
																										v1899 = bsl_r(v1898, splat(if true { u32::MAX } else { 0 }), v1876);
																										v1900 = orr_r(v1877, v1898);
																										v1901 = bic_r(v1890, v1900);
																										v1902 = bic_r(v1901, v435);
																										v1903 = any(&v1902);
																										if v1903 {
																											v1906 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1902[0], v1902[1], v1902[2], v1902[3], v1902[4], v1902[5], v1902[6], v1902[7], v242, v1875[0], v1875[1], v1875[2], v1875[3], v1875[4], v1875[5], v1875[6], v1875[7], v1866[0], v1866[1], v1866[2], v1866[3], v1866[4], v1866[5], v1866[6], v1866[7]);
																											(v1874, v1875, v1876, v1877) = (v1902, v1906, v1899, v1900);
																											continue 'l242;
																										} else {
																											v1880 = v1899;
																											break 'b279;
																										}
																									} else {
																										v1880 = v1876;
																										break 'b279;
																									}
																								} else {
																									v1880 = v1876;
																									break 'b279;
																								}
																							}
																							v1881 = bic_r(v1862, v435);
																							v1885 = bsl_r(v1881, orr_r(v1864, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1880, splat(1)).0[r], vdupq_n_s32((((v1863 as u32) % 32) as i32))); r += 1; } R(_o) })), v1864);
																							v1886 = any(&v1881);
																							if v1886 {
																								v1909 = v1863.wrapping_add(1u32);
																								if v1886 {
																									if ((v1909 < 32u32)) {
																										(v1862, v1863, v1864) = (v1881, v1909, v1885);
																										continue 'l220;
																									} else {
																										v1869 = v1885;
																										break 'b221;
																									}
																								} else {
																									v1869 = v1885;
																									break 'b221;
																								}
																							} else {
																								v1869 = v1885;
																								break 'b221;
																							}
																						}
																					}
																				} else {
																					v1869 = splat(0u32 as u32);
																					break 'b221;
																				}
																			}
																			v1870 = bic_r(v1494, v435);
																			(v1516, v1517) = (v1870, v1869);
																			break 'b144;
																		} else {
																			if ((v1500 == 22u32)) {
																				'b244: {
																					v1917 = any(&v1494);
																					if v1917 {
																						(v1921, v1922, v1923) = (v1494, 0u32, splat(0u32 as u32));
																						'l243: loop {
																							v1924 = add_r(v431, splat(v1922 as u32));
																							v1925 = b8_tape_siblings_end(cx, fp.wrapping_add(51712), v1921[0], v1921[1], v1921[2], v1921[3], v1921[4], v1921[5], v1921[6], v1921[7], v242, v1924[0], v1924[1], v1924[2], v1924[3], v1924[4], v1924[5], v1924[6], v1924[7]);
																							v1926 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1921[0], v1921[1], v1921[2], v1921[3], v1921[4], v1921[5], v1921[6], v1921[7], v242, v1924[0], v1924[1], v1924[2], v1924[3], v1924[4], v1924[5], v1924[6], v1924[7], v1925[0], v1925[1], v1925[2], v1925[3], v1925[4], v1925[5], v1925[6], v1925[7]);
																							(v1933, v1934, v1935, v1936) = (v1921, v1926, splat(if false { u32::MAX } else { 0 }), v30);
																							'l262: loop {
																								'b304: {
																									v1937 = any(&v1933);
																									if v1937 {
																										v1948 = cne_r(v1934, splat(4294967295u32 as u32));
																										v1949 = and_r(v1933, v1948);
																										v1950 = any(&v1949);
																										if v1950 {
																											v1953 = b6_tape_flags(cx, fp.wrapping_add(51712), v1949[0], v1949[1], v1949[2], v1949[3], v1949[4], v1949[5], v1949[6], v1949[7], v242, v1934[0], v1934[1], v1934[2], v1934[3], v1934[4], v1934[5], v1934[6], v1934[7]);
																											v1956 = cne_r(and_r(v1953, splat(1u32 as u32)), splat(0u32 as u32));
																											v1957 = and_r(v1949, v1956);
																											v1958 = bsl_r(v1957, splat(if true { u32::MAX } else { 0 }), v1935);
																											v1959 = orr_r(v1936, v1957);
																											v1960 = bic_r(v1949, v1959);
																											v1961 = bic_r(v1960, v435);
																											v1962 = any(&v1961);
																											if v1962 {
																												v1965 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1961[0], v1961[1], v1961[2], v1961[3], v1961[4], v1961[5], v1961[6], v1961[7], v242, v1934[0], v1934[1], v1934[2], v1934[3], v1934[4], v1934[5], v1934[6], v1934[7], v1925[0], v1925[1], v1925[2], v1925[3], v1925[4], v1925[5], v1925[6], v1925[7]);
																												(v1933, v1934, v1935, v1936) = (v1961, v1965, v1958, v1959);
																												continue 'l262;
																											} else {
																												v1939 = v1958;
																												break 'b304;
																											}
																										} else {
																											v1939 = v1935;
																											break 'b304;
																										}
																									} else {
																										v1939 = v1935;
																										break 'b304;
																									}
																								}
																								v1940 = bic_r(v1921, v435);
																								v1944 = bsl_r(v1940, orr_r(v1923, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1939, splat(1)).0[r], vdupq_n_s32((((v1922 as u32) % 32) as i32))); r += 1; } R(_o) })), v1923);
																								v1945 = any(&v1940);
																								if v1945 {
																									v1968 = v1922.wrapping_add(1u32);
																									if v1945 {
																										if ((v1968 < 32u32)) {
																											(v1921, v1922, v1923) = (v1940, v1968, v1944);
																											continue 'l243;
																										} else {
																											v1928 = v1944;
																											break 'b244;
																										}
																									} else {
																										v1928 = v1944;
																										break 'b244;
																									}
																								} else {
																									v1928 = v1944;
																									break 'b244;
																								}
																							}
																						}
																					} else {
																						v1928 = splat(0u32 as u32);
																						break 'b244;
																					}
																				}
																				v1929 = bic_r(v1494, v435);
																				(v1516, v1517) = (v1929, v1928);
																				break 'b144;
																			} else {
																				'b246: {
																					v1919 = any(&v1494);
																					if v1919 {
																						(v1976, v1977, v1978) = (v1494, 0u32, splat(0u32 as u32));
																						'l245: loop {
																							'b283: {
																								v1979 = fla((fp as u64).wrapping_add(44032), 4);
																								v1981 = ((v1977 as u64)).wrapping_mul(4u64);
																								v2158 = v1981.wrapping_shl(5u64 as u32);
																								v1983 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2158 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1985 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1983.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1987 = cne_r(v1985, splat(0u32 as u32));
																								v1988 = and_r(v1976, v1987);
																								v1989 = any(&v1988);
																								if v1989 {
																									v1996 = fla((fp as u64).wrapping_add(35840), 4);
																									v2160 = v1981.wrapping_shl(5u64 as u32);
																									v1998 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2160 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v2001 = add64(splat64(v445 as u64), mul64(cat_w(v1998, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
																									(v2008, v2009, v2010, v2011) = (v1988, 0u32, splat(if false { u32::MAX } else { 0 }), v30);
																									'l282: loop {
																										'b329: {
																											v2012 = any(&v2008);
																											if v2012 {
																												v2022 = clt_r(splat(v2009 as u32), v1985);
																												v2023 = and_r(v2008, v2022);
																												v2024 = any(&v2023);
																												if v2024 {
																													v2027 = add64(v2001, splat64(8u64 as u64));
																													v2029 = ((v2009 as u64)).wrapping_mul(2u64);
																													v2031 = ld_u16((0u64.wrapping_add((v445 as u64)).wrapping_add(8u64).wrapping_add((v2029 as u64))) as *const u8, ix_on(v2023, v1998), 24);
																													v2032 = v2031;
																													v2034 = ceq_r(v2032, splat(v1501 as u32));
																													v2035 = and_r(v2023, v2034);
																													v2036 = bsl_r(v2035, splat(if true { u32::MAX } else { 0 }), v2010);
																													v2037 = orr_r(v2011, v2035);
																													v2038 = bic_r(v2023, v2037);
																													v2039 = bic_r(v2038, v435);
																													v2041 = cgt_r(v2032, splat(v1501 as u32));
																													v2042 = and_r(v2039, v2041);
																													v2043 = orr_r(v2037, v2042);
																													v2044 = bic_r(v2023, v2043);
																													v2045 = bic_r(v2044, v435);
																													v2046 = any(&v2045);
																													if v2046 {
																														v2049 = v2009.wrapping_add(1u32);
																														(v2008, v2009, v2010, v2011) = (v2045, v2049, v2036, v2043);
																														continue 'l282;
																													} else {
																														v2014 = v2036;
																														break 'b329;
																													}
																												} else {
																													v2014 = v2010;
																													break 'b329;
																												}
																											} else {
																												v2014 = v2010;
																												break 'b329;
																											}
																										}
																										v2015 = bic_r(v1988, v435);
																										v2019 = bsl_r(v2015, orr_r(v1978, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v2014, splat(1)).0[r], vdupq_n_s32((((v1977 as u32) % 32) as i32))); r += 1; } R(_o) })), v1978);
																										v2004 = v2019;
																										break 'b283;
																									}
																								} else {
																									v2004 = v1978;
																									break 'b283;
																								}
																							}
																							v2005 = bic_r(v1976, v435);
																							v2006 = any(&v2005);
																							if v2006 {
																								v2052 = v1977.wrapping_add(1u32);
																								if v2006 {
																									if ((v2052 < 32u32)) {
																										(v1976, v1977, v1978) = (v2005, v2052, v2004);
																										continue 'l245;
																									} else {
																										v1991 = v2004;
																										break 'b246;
																									}
																								} else {
																									v1991 = v2004;
																									break 'b246;
																								}
																							} else {
																								v1991 = v2004;
																								break 'b246;
																							}
																						}
																					} else {
																						v1991 = splat(0u32 as u32);
																						break 'b246;
																					}
																				}
																				v1992 = bic_r(v1494, v435);
																				(v1516, v1517) = (v1992, v1991);
																				break 'b144;
																			}
																		}
																	}
																}
															}
														}
													}
												}
												'b174: {
													v1518 = any(&v1516);
													if v1518 {
														v2061 = v1495.wrapping_mul(v73).wrapping_add(v253);
														stj_u32(v1516, v1517, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((v2061 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_sub((v253 as u64)))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
														break 'b174;
													} else {
														break 'b174;
													}
												}
												v1509 = bic_r(v1494, v435);
												v1510 = any(&v1509);
												if v1510 {
													v2069 = v1495.wrapping_add(1u32);
													if v1510 {
														if ((v2069 < v71)) {
															(v1494, v1495) = (v1509, v2069);
															continue 'l114;
														} else {
															return;
														}
													} else {
														return;
													}
												} else {
													return;
												}
											}
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `label_leaves`'s chunk of every lane.
unsafe fn b0_label_leaves_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v11: R<8>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: R<8>;
	let mut v46: u64;
	let mut v49: u32;
	let mut v62: u64;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: R<8>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v94: u32;
	let mut v99: u32;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: bool;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v163: R<8>;
	let mut v168: R<8>;
	let mut v169: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v152: bool;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v201: bool;
	let mut v214: u64;
	let mut v215: u64;
	let mut v217: u32;
	let mut v219: u64;
	let mut v223: R<8>;
	let mut v224: u64;
	let mut v203: R<8>;
	let mut v204: u32;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: R<8>;
	let mut v225: bool;
	let mut v229: u64;
	let mut v255: u64;
	let mut v257: u32;
	let mut v230: u32;
	let mut v232: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v238: u64;
	let mut v239: u64;
	let mut v245: u64;
	let mut v246: u32;
	let mut v247: u32;
	let mut v249: u32;
	let mut v251: R<8>;
	let mut v252: R<8>;
	let mut v253: bool;
	let mut v262: u64;
	let mut v263: u64;
	let mut v265: u32;
	let mut v268: u64;
	let mut v272: R<8>;
	let mut v273: u64;
	let mut v423: R<8>;
	let mut v424: u64;
	let mut v425: u32;
	let mut v426: R<8>;
	let mut v428: R<8>;
	let mut v429: R<8>;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: bool;
	let mut v274: bool;
	let mut v276: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u32;
	let mut v440: u64;
	let mut v443: R<8>;
	let mut v444: R<8>;
	let mut v445: R<8>;
	let mut v446: bool;
	let mut v279: u64;
	let mut v281: u32;
	let mut v449: u32;
	let mut v451: R<8>;
	let mut v454: R<8>;
	let mut v286: u64;
	let mut v287: u64;
	let mut v289: u32;
	let mut v292: u64;
	let mut v296: R<8>;
	let mut v297: u64;
	let mut v456: i32;
	let mut v298: bool;
	let mut v300: u64;
	let mut v460: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v467: R<8>;
	let mut v468: R<8>;
	let mut v303: u64;
	let mut v305: u32;
	let mut v469: bool;
	let mut v310: u64;
	let mut v311: u64;
	let mut v313: u32;
	let mut v316: u64;
	let mut v320: R<8>;
	let mut v321: u64;
	let mut v471: R<8>;
	let mut v472: u32;
	let mut v474: R<8>;
	let mut v475: R<8>;
	let mut v476: u32;
	let mut v477: u32;
	let mut v478: u32;
	let mut v480: R<8>;
	let mut v494: R<8>;
	let mut v322: bool;
	let mut v324: u64;
	let mut v485: R<8>;
	let mut v486: u32;
	let mut v495: R<8>;
	let mut v496: bool;
	let mut v327: u64;
	let mut v329: u32;
	let mut v490: u32;
	let mut v491: u32;
	let mut v526: bool;
	let mut v334: u64;
	let mut v335: u64;
	let mut v337: u32;
	let mut v340: u64;
	let mut v344: R<8>;
	let mut v345: u64;
	let mut v529: R<8>;
	let mut v531: i32;
	let mut v532: bool;
	let mut v535: R<8>;
	let mut v346: bool;
	let mut v348: u64;
	let mut v503: R<8>;
	let mut v504: bool;
	let mut v545: u32;
	let mut v543: u32;
	let mut v536: bool;
	let mut v351: u64;
	let mut v353: u32;
	let mut v518: u32;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u32;
	let mut v364: u64;
	let mut v368: R<8>;
	let mut v369: u64;
	let mut v515: R<8>;
	let mut v554: u32;
	let mut v552: u32;
	let mut v1489: R<8>;
	let mut v1490: u32;
	let mut v370: bool;
	let mut v372: u64;
	let mut v555: R<8>;
	let mut v556: bool;
	let mut v1494: u32;
	let mut v1495: u32;
	let mut v1496: u32;
	let mut v375: u64;
	let mut v377: u32;
	let mut v565: u32;
	let mut v563: u32;
	let mut v1507: bool;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u32;
	let mut v388: u64;
	let mut v392: R<8>;
	let mut v393: u64;
	let mut v566: R<8>;
	let mut v1515: R<8>;
	let mut v1516: u32;
	let mut v1517: R<8>;
	let mut v1532: R<8>;
	let mut v1599: bool;
	let mut v394: bool;
	let mut v396: u64;
	let mut v575: u32;
	let mut v573: u32;
	let mut v1518: R<16>;
	let mut v1520: u64;
	let mut v2129: u64;
	let mut v1522: R<8>;
	let mut v1528: R<8>;
	let mut v1529: R<8>;
	let mut v1530: bool;
	let mut v1533: R<8>;
	let mut v1511: R<8>;
	let mut v1512: R<8>;
	let mut v1603: R<8>;
	let mut v1604: u32;
	let mut v1605: R<8>;
	let mut v1620: R<8>;
	let mut v1687: u32;
	let mut v1688: u32;
	let mut v1689: bool;
	let mut v399: u64;
	let mut v401: u32;
	let mut v576: R<8>;
	let mut v578: R<8>;
	let mut v1537: u32;
	let mut v1513: bool;
	let mut v1606: R<16>;
	let mut v1608: u64;
	let mut v2137: u64;
	let mut v1610: R<8>;
	let mut v1616: R<8>;
	let mut v1617: R<8>;
	let mut v1618: bool;
	let mut v1621: R<8>;
	let mut v1693: R<8>;
	let mut v1694: u32;
	let mut v1695: R<8>;
	let mut v1714: R<8>;
	let mut v1793: bool;
	let mut v406: u64;
	let mut v407: u64;
	let mut v409: u32;
	let mut v412: u64;
	let mut v416: R<8>;
	let mut v417: u64;
	let mut v580: R<8>;
	let mut v581: u32;
	let mut v2056: u32;
	let mut v1625: u32;
	let mut v1696: R<16>;
	let mut v1698: u64;
	let mut v2145: u64;
	let mut v1700: R<8>;
	let mut v1701: R<8>;
	let mut v1703: R<8>;
	let mut v1710: R<8>;
	let mut v1711: R<8>;
	let mut v1712: bool;
	let mut v1715: R<8>;
	let mut v1797: R<8>;
	let mut v1798: u32;
	let mut v1799: R<8>;
	let mut v1810: R<8>;
	let mut v1823: bool;
	let mut v418: u64;
	let mut v420: u64;
	let mut v582: u64;
	let mut v583: R<16>;
	let mut v584: u32;
	let mut v585: u64;
	let mut v586: R<16>;
	let mut v587: bool;
	let mut v589: R<8>;
	let mut v590: bool;
	let mut v1544: u64;
	let mut v2131: u64;
	let mut v1546: R<8>;
	let mut v1552: R<8>;
	let mut v1504: R<8>;
	let mut v1505: bool;
	let mut v1719: u32;
	let mut v1801: R<8>;
	let mut v1806: R<8>;
	let mut v1807: R<8>;
	let mut v1808: bool;
	let mut v1811: R<8>;
	let mut v1827: R<8>;
	let mut v1828: u32;
	let mut v1829: R<8>;
	let mut v1840: R<8>;
	let mut v1853: bool;
	let mut v596: R<8>;
	let mut v597: R<16>;
	let mut v600: R<16>;
	let mut v1375: R<8>;
	let mut v1376: u32;
	let mut v1555: u32;
	let mut v2064: u32;
	let mut v1632: u64;
	let mut v2139: u64;
	let mut v1634: R<8>;
	let mut v1640: R<8>;
	let mut v1815: u32;
	let mut v1831: R<8>;
	let mut v1836: R<8>;
	let mut v1837: R<8>;
	let mut v1838: bool;
	let mut v1841: R<8>;
	let mut v1857: R<8>;
	let mut v1858: u32;
	let mut v1859: R<8>;
	let mut v1864: R<8>;
	let mut v1912: bool;
	let mut v1914: bool;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v604: R<8>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v609: R<8>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v613: R<8>;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v621: R<8>;
	let mut v622: R<8>;
	let mut v623: bool;
	let mut v1377: R<16>;
	let mut v1379: u64;
	let mut v2105: u64;
	let mut v1381: R<8>;
	let mut v1386: R<16>;
	let mut v1387: R<16>;
	let mut v2107: u64;
	let mut v1388: R<16>;
	let mut v1391: R<16>;
	let mut v2109: u64;
	let mut v1392: R<16>;
	let mut v1396: R<8>;
	let mut v1397: bool;
	let mut v1399: R<8>;
	let mut v1643: u32;
	let mut v1726: u64;
	let mut v2147: u64;
	let mut v1728: R<8>;
	let mut v1729: R<8>;
	let mut v1731: R<8>;
	let mut v1738: R<8>;
	let mut v1845: u32;
	let mut v1860: R<8>;
	let mut v1861: R<8>;
	let mut v1862: R<8>;
	let mut v1869: R<8>;
	let mut v1870: R<8>;
	let mut v1871: R<8>;
	let mut v1872: R<8>;
	let mut v1865: R<8>;
	let mut v1916: R<8>;
	let mut v1917: u32;
	let mut v1918: R<8>;
	let mut v1923: R<8>;
	let mut v1971: R<8>;
	let mut v1972: u32;
	let mut v1973: R<8>;
	let mut v1986: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: bool;
	let mut v631: R<8>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: R<8>;
	let mut v1403: u32;
	let mut v1562: u64;
	let mut v2133: u64;
	let mut v1564: R<8>;
	let mut v1570: R<8>;
	let mut v1741: u32;
	let mut v1873: bool;
	let mut v1919: R<8>;
	let mut v1920: R<8>;
	let mut v1921: R<8>;
	let mut v1928: R<8>;
	let mut v1929: R<8>;
	let mut v1930: R<8>;
	let mut v1931: R<8>;
	let mut v1924: R<8>;
	let mut v1974: R<16>;
	let mut v1976: u64;
	let mut v2153: u64;
	let mut v1978: R<8>;
	let mut v1980: R<8>;
	let mut v1982: R<8>;
	let mut v1983: R<8>;
	let mut v1984: bool;
	let mut v1987: R<8>;
	let mut v674: R<8>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v677: R<8>;
	let mut v635: R<16>;
	let mut v637: u64;
	let mut v2073: u64;
	let mut v642: u64;
	let mut v2075: u64;
	let mut v647: u64;
	let mut v2077: u64;
	let mut v652: u64;
	let mut v2079: u64;
	let mut v671: R<8>;
	let mut v672: bool;
	let mut v1573: u32;
	let mut v1650: u64;
	let mut v2141: u64;
	let mut v1652: R<8>;
	let mut v1658: R<8>;
	let mut v1884: R<8>;
	let mut v1885: R<8>;
	let mut v1886: bool;
	let mut v1875: R<8>;
	let mut v1932: bool;
	let mut v1991: R<16>;
	let mut v2155: u64;
	let mut v1993: R<8>;
	let mut v1996: R<16>;
	let mut v2003: R<8>;
	let mut v2004: u32;
	let mut v2005: R<8>;
	let mut v2006: R<8>;
	let mut v1999: R<8>;
	let mut v686: bool;
	let mut v679: R<8>;
	let mut v680: R<8>;
	let mut v681: bool;
	let mut v779: u32;
	let mut v1410: u64;
	let mut v2111: u64;
	let mut v1412: R<8>;
	let mut v1417: R<16>;
	let mut v2113: u64;
	let mut v1418: R<16>;
	let mut v2115: u64;
	let mut v1421: R<16>;
	let mut v1425: R<8>;
	let mut v1426: bool;
	let mut v1661: u32;
	let mut v1748: u64;
	let mut v2149: u64;
	let mut v1750: R<8>;
	let mut v1751: R<8>;
	let mut v1753: R<8>;
	let mut v1760: R<8>;
	let mut v1889: R<8>;
	let mut v1892: R<8>;
	let mut v1893: R<8>;
	let mut v1894: R<8>;
	let mut v1895: R<8>;
	let mut v1896: R<8>;
	let mut v1897: R<8>;
	let mut v1898: bool;
	let mut v1876: R<8>;
	let mut v1880: R<8>;
	let mut v1881: bool;
	let mut v1943: R<8>;
	let mut v1944: R<8>;
	let mut v1945: bool;
	let mut v1934: R<8>;
	let mut v2007: bool;
	let mut v2000: R<8>;
	let mut v2001: bool;
	let mut v688: R<8>;
	let mut v689: u32;
	let mut v691: R<8>;
	let mut v692: R<8>;
	let mut v693: u32;
	let mut v694: u32;
	let mut v695: u32;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v699: R<8>;
	let mut v702: R<8>;
	let mut v711: R<8>;
	let mut v712: R<8>;
	let mut v713: R<8>;
	let mut v705: R<8>;
	let mut v1429: u32;
	let mut v1580: u64;
	let mut v2135: u64;
	let mut v1582: R<8>;
	let mut v1588: R<8>;
	let mut v1763: u32;
	let mut v1901: R<8>;
	let mut v1904: u32;
	let mut v1948: R<8>;
	let mut v1951: R<8>;
	let mut v1952: R<8>;
	let mut v1953: R<8>;
	let mut v1954: R<8>;
	let mut v1955: R<8>;
	let mut v1956: R<8>;
	let mut v1957: bool;
	let mut v1935: R<8>;
	let mut v1939: R<8>;
	let mut v1940: bool;
	let mut v2017: R<8>;
	let mut v2018: R<8>;
	let mut v2019: bool;
	let mut v2009: R<8>;
	let mut v2047: u32;
	let mut v714: bool;
	let mut v707: R<8>;
	let mut v708: R<8>;
	let mut v709: bool;
	let mut v785: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v788: R<16>;
	let mut v1591: u32;
	let mut v1668: u64;
	let mut v2143: u64;
	let mut v1670: R<8>;
	let mut v1676: R<8>;
	let mut v1960: R<8>;
	let mut v1963: u32;
	let mut v2022: R<16>;
	let mut v2024: u64;
	let mut v2026: R<8>;
	let mut v2027: R<8>;
	let mut v2029: R<8>;
	let mut v2030: R<8>;
	let mut v2031: R<8>;
	let mut v2032: R<8>;
	let mut v2033: R<8>;
	let mut v2034: R<8>;
	let mut v2036: R<8>;
	let mut v2037: R<8>;
	let mut v2038: R<8>;
	let mut v2039: R<8>;
	let mut v2040: R<8>;
	let mut v2041: bool;
	let mut v2010: R<8>;
	let mut v2014: R<8>;
	let mut v716: R<8>;
	let mut v717: u32;
	let mut v719: R<8>;
	let mut v720: R<8>;
	let mut v721: u32;
	let mut v722: u32;
	let mut v723: u32;
	let mut v724: R<8>;
	let mut v725: R<8>;
	let mut v727: R<8>;
	let mut v730: R<8>;
	let mut v739: R<8>;
	let mut v740: R<8>;
	let mut v741: R<8>;
	let mut v733: R<8>;
	let mut v793: R<8>;
	let mut v794: R<16>;
	let mut v797: R<16>;
	let mut v1436: u64;
	let mut v2117: u64;
	let mut v1438: R<8>;
	let mut v1443: R<16>;
	let mut v2119: u64;
	let mut v1444: R<16>;
	let mut v2121: u64;
	let mut v1447: R<16>;
	let mut v1451: R<8>;
	let mut v1452: bool;
	let mut v1679: u32;
	let mut v1770: u64;
	let mut v2151: u64;
	let mut v1772: R<8>;
	let mut v1773: R<8>;
	let mut v1775: R<8>;
	let mut v1782: R<8>;
	let mut v2044: u32;
	let mut v742: bool;
	let mut v735: R<8>;
	let mut v736: R<8>;
	let mut v737: bool;
	let mut v798: R<8>;
	let mut v799: R<8>;
	let mut v801: R<8>;
	let mut v803: R<8>;
	let mut v804: R<8>;
	let mut v806: R<8>;
	let mut v807: R<8>;
	let mut v808: R<8>;
	let mut v810: R<8>;
	let mut v811: R<8>;
	let mut v812: R<8>;
	let mut v814: R<8>;
	let mut v815: R<8>;
	let mut v818: R<8>;
	let mut v819: R<8>;
	let mut v820: bool;
	let mut v1455: u32;
	let mut v1785: u32;
	let mut v744: R<8>;
	let mut v745: u32;
	let mut v747: R<8>;
	let mut v748: R<8>;
	let mut v749: u32;
	let mut v750: u32;
	let mut v751: u32;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v755: R<8>;
	let mut v758: R<8>;
	let mut v761: R<8>;
	let mut v762: R<8>;
	let mut v763: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: bool;
	let mut v828: R<8>;
	let mut v829: R<8>;
	let mut v830: R<8>;
	let mut v831: R<8>;
	let mut v764: bool;
	let mut v870: R<8>;
	let mut v879: R<8>;
	let mut v880: R<8>;
	let mut v881: R<8>;
	let mut v873: R<8>;
	let mut v833: u64;
	let mut v2081: u64;
	let mut v838: u64;
	let mut v2083: u64;
	let mut v843: u64;
	let mut v2085: u64;
	let mut v848: u64;
	let mut v2087: u64;
	let mut v867: R<8>;
	let mut v868: bool;
	let mut v1462: u64;
	let mut v2123: u64;
	let mut v1464: R<8>;
	let mut v1469: R<16>;
	let mut v2125: u64;
	let mut v1470: R<16>;
	let mut v2127: u64;
	let mut v1473: R<16>;
	let mut v1477: R<8>;
	let mut v1478: bool;
	let mut v766: R<8>;
	let mut v767: u32;
	let mut v769: R<8>;
	let mut v770: R<8>;
	let mut v771: u32;
	let mut v772: u32;
	let mut v773: u32;
	let mut v774: R<8>;
	let mut v775: R<8>;
	let mut v777: R<8>;
	let mut v882: bool;
	let mut v875: R<8>;
	let mut v876: R<8>;
	let mut v877: bool;
	let mut v975: u32;
	let mut v1481: u32;
	let mut v884: R<8>;
	let mut v885: u32;
	let mut v887: R<8>;
	let mut v888: R<8>;
	let mut v889: u32;
	let mut v890: u32;
	let mut v891: u32;
	let mut v892: R<8>;
	let mut v893: R<8>;
	let mut v895: R<8>;
	let mut v898: R<8>;
	let mut v907: R<8>;
	let mut v908: R<8>;
	let mut v909: R<8>;
	let mut v901: R<8>;
	let mut v910: bool;
	let mut v903: R<8>;
	let mut v904: R<8>;
	let mut v905: bool;
	let mut v981: u64;
	let mut v982: u32;
	let mut v983: u64;
	let mut v984: R<16>;
	let mut v912: R<8>;
	let mut v913: u32;
	let mut v915: R<8>;
	let mut v916: R<8>;
	let mut v917: u32;
	let mut v918: u32;
	let mut v919: u32;
	let mut v920: R<8>;
	let mut v921: R<8>;
	let mut v923: R<8>;
	let mut v926: R<8>;
	let mut v935: R<8>;
	let mut v936: R<8>;
	let mut v937: R<8>;
	let mut v929: R<8>;
	let mut v989: R<8>;
	let mut v990: R<16>;
	let mut v993: R<16>;
	let mut v938: bool;
	let mut v931: R<8>;
	let mut v932: R<8>;
	let mut v933: bool;
	let mut v994: R<8>;
	let mut v995: R<8>;
	let mut v997: R<8>;
	let mut v999: R<8>;
	let mut v1000: R<8>;
	let mut v1002: R<8>;
	let mut v1003: R<8>;
	let mut v1004: R<8>;
	let mut v1006: R<8>;
	let mut v1007: R<8>;
	let mut v1008: R<8>;
	let mut v1010: R<8>;
	let mut v1011: R<8>;
	let mut v1014: R<8>;
	let mut v1015: R<8>;
	let mut v1016: bool;
	let mut v940: R<8>;
	let mut v941: u32;
	let mut v943: R<8>;
	let mut v944: R<8>;
	let mut v945: u32;
	let mut v946: u32;
	let mut v947: u32;
	let mut v948: R<8>;
	let mut v949: R<8>;
	let mut v951: R<8>;
	let mut v954: R<8>;
	let mut v957: R<8>;
	let mut v958: R<8>;
	let mut v959: R<8>;
	let mut v1019: R<8>;
	let mut v1020: R<8>;
	let mut v1021: bool;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v1027: R<8>;
	let mut v960: bool;
	let mut v1066: R<8>;
	let mut v1075: R<8>;
	let mut v1076: R<8>;
	let mut v1077: R<8>;
	let mut v1069: R<8>;
	let mut v1029: u64;
	let mut v2089: u64;
	let mut v1034: u64;
	let mut v2091: u64;
	let mut v1039: u64;
	let mut v2093: u64;
	let mut v1044: u64;
	let mut v2095: u64;
	let mut v1063: R<8>;
	let mut v1064: bool;
	let mut v962: R<8>;
	let mut v963: u32;
	let mut v965: R<8>;
	let mut v966: R<8>;
	let mut v967: u32;
	let mut v968: u32;
	let mut v969: u32;
	let mut v970: R<8>;
	let mut v971: R<8>;
	let mut v973: R<8>;
	let mut v1078: bool;
	let mut v1071: R<8>;
	let mut v1072: R<8>;
	let mut v1073: bool;
	let mut v1171: u32;
	let mut v1080: R<8>;
	let mut v1081: u32;
	let mut v1083: R<8>;
	let mut v1084: R<8>;
	let mut v1085: u32;
	let mut v1086: u32;
	let mut v1087: u32;
	let mut v1088: R<8>;
	let mut v1089: R<8>;
	let mut v1091: R<8>;
	let mut v1094: R<8>;
	let mut v1103: R<8>;
	let mut v1104: R<8>;
	let mut v1105: R<8>;
	let mut v1097: R<8>;
	let mut v1106: bool;
	let mut v1099: R<8>;
	let mut v1100: R<8>;
	let mut v1101: bool;
	let mut v1177: u64;
	let mut v1178: u32;
	let mut v1179: u64;
	let mut v1180: R<16>;
	let mut v1108: R<8>;
	let mut v1109: u32;
	let mut v1111: R<8>;
	let mut v1112: R<8>;
	let mut v1113: u32;
	let mut v1114: u32;
	let mut v1115: u32;
	let mut v1116: R<8>;
	let mut v1117: R<8>;
	let mut v1119: R<8>;
	let mut v1122: R<8>;
	let mut v1131: R<8>;
	let mut v1132: R<8>;
	let mut v1133: R<8>;
	let mut v1125: R<8>;
	let mut v1185: R<8>;
	let mut v1186: R<16>;
	let mut v1189: R<16>;
	let mut v1134: bool;
	let mut v1127: R<8>;
	let mut v1128: R<8>;
	let mut v1129: bool;
	let mut v1190: R<8>;
	let mut v1191: R<8>;
	let mut v1193: R<8>;
	let mut v1195: R<8>;
	let mut v1196: R<8>;
	let mut v1198: R<8>;
	let mut v1199: R<8>;
	let mut v1200: R<8>;
	let mut v1202: R<8>;
	let mut v1203: R<8>;
	let mut v1204: R<8>;
	let mut v1206: R<8>;
	let mut v1207: R<8>;
	let mut v1210: R<8>;
	let mut v1211: R<8>;
	let mut v1212: bool;
	let mut v1136: R<8>;
	let mut v1137: u32;
	let mut v1139: R<8>;
	let mut v1140: R<8>;
	let mut v1141: u32;
	let mut v1142: u32;
	let mut v1143: u32;
	let mut v1144: R<8>;
	let mut v1145: R<8>;
	let mut v1147: R<8>;
	let mut v1150: R<8>;
	let mut v1153: R<8>;
	let mut v1154: R<8>;
	let mut v1155: R<8>;
	let mut v1215: R<8>;
	let mut v1216: R<8>;
	let mut v1217: bool;
	let mut v1220: R<8>;
	let mut v1221: R<8>;
	let mut v1222: R<8>;
	let mut v1223: R<8>;
	let mut v1156: bool;
	let mut v1262: R<8>;
	let mut v1271: R<8>;
	let mut v1272: R<8>;
	let mut v1273: R<8>;
	let mut v1265: R<8>;
	let mut v1225: u64;
	let mut v2097: u64;
	let mut v1230: u64;
	let mut v2099: u64;
	let mut v1235: u64;
	let mut v2101: u64;
	let mut v1240: u64;
	let mut v2103: u64;
	let mut v1259: R<8>;
	let mut v1260: bool;
	let mut v1158: R<8>;
	let mut v1159: u32;
	let mut v1161: R<8>;
	let mut v1162: R<8>;
	let mut v1163: u32;
	let mut v1164: u32;
	let mut v1165: u32;
	let mut v1166: R<8>;
	let mut v1167: R<8>;
	let mut v1169: R<8>;
	let mut v1274: bool;
	let mut v1267: R<8>;
	let mut v1268: R<8>;
	let mut v1269: bool;
	let mut v1367: u32;
	let mut v1276: R<8>;
	let mut v1277: u32;
	let mut v1279: R<8>;
	let mut v1280: R<8>;
	let mut v1281: u32;
	let mut v1282: u32;
	let mut v1283: u32;
	let mut v1284: R<8>;
	let mut v1285: R<8>;
	let mut v1287: R<8>;
	let mut v1290: R<8>;
	let mut v1299: R<8>;
	let mut v1300: R<8>;
	let mut v1301: R<8>;
	let mut v1293: R<8>;
	let mut v1302: bool;
	let mut v1295: R<8>;
	let mut v1296: R<8>;
	let mut v1297: bool;
	let mut v1304: R<8>;
	let mut v1305: u32;
	let mut v1307: R<8>;
	let mut v1308: R<8>;
	let mut v1309: u32;
	let mut v1310: u32;
	let mut v1311: u32;
	let mut v1312: R<8>;
	let mut v1313: R<8>;
	let mut v1315: R<8>;
	let mut v1318: R<8>;
	let mut v1327: R<8>;
	let mut v1328: R<8>;
	let mut v1329: R<8>;
	let mut v1321: R<8>;
	let mut v1330: bool;
	let mut v1323: R<8>;
	let mut v1324: R<8>;
	let mut v1325: bool;
	let mut v1332: R<8>;
	let mut v1333: u32;
	let mut v1335: R<8>;
	let mut v1336: R<8>;
	let mut v1337: u32;
	let mut v1338: u32;
	let mut v1339: u32;
	let mut v1340: R<8>;
	let mut v1341: R<8>;
	let mut v1343: R<8>;
	let mut v1346: R<8>;
	let mut v1349: R<8>;
	let mut v1350: R<8>;
	let mut v1351: R<8>;
	let mut v1352: bool;
	let mut v1354: R<8>;
	let mut v1355: u32;
	let mut v1357: R<8>;
	let mut v1358: R<8>;
	let mut v1359: u32;
	let mut v1360: u32;
	let mut v1361: u32;
	let mut v1362: R<8>;
	let mut v1363: R<8>;
	let mut v1365: R<8>;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 8]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v30 = R([vdupq_n_u32(0); 8]);
		v46 = 0u64;
		v49 = 0u32;
		v62 = 0u64;
		v69 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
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
	v104 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v105 = (fp as u64).wrapping_add(11776);
	v106 = (fp as u64).wrapping_add(56320);
	(((v106.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v106.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v106.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v106.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v106.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v106.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v106.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v106.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v106.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v125 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v106 as u64) as *const u8, (v125 as u64) as *mut u8, 72);
	v127 = (fp as u64).wrapping_add(54528);
	core::ptr::copy((v106 as u64) as *const u8, (v127 as u64) as *mut u8, 72);
	v131 = (((v69 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v135 = v12.wrapping_add(((((v131 & ((!63u64)))) as u64)));
	v136 = (fp as u64).wrapping_add(57344);
	v137 = v136.wrapping_add(0u64);
	v138 = v127.wrapping_add(0u64);
	core::ptr::copy((v138 as u64) as *const u8, (v137 as u64) as *mut u8, 72);
	(((v136.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v135);
	core::ptr::copy((v136 as u64) as *const u8, (v105 as u64) as *mut u8, 80);
	if ((v69 == 0u32)) {
		return;
	} else {
		(v147, v148, v149) = (v11, splat(v69 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v150 = any(&v147);
				if v150 {
					v157 = cgt_r(sub_r(v148, v149), splat(1u32 as u32));
					v158 = and_r(v147, v157);
					v159 = any(&v158);
					if v159 {
						v163 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v149, v148).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v168 = ld_u32((0u64.wrapping_add((v12 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v158, v163), 136);
						v169 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v168.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
						v173 = cle_r(add_r(v169, mul_r(splat(2u32 as u32), v163)), v104);
						v174 = and_r(v158, v173);
						v175 = bic_r(v158, v173);
						v176 = bsl_r(v174, v163, v149);
						v177 = bsl_r(v175, v163, v148);
						(v147, v148, v149) = (v158, v177, v176);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v152 = all_eq_r(&v149, &v11);
			if ((!v152)) {
				(v199, v200) = (v11, v11);
				'l20: loop {
					v201 = any(&v199);
					if v201 {
						v203 = iota(cx.lid0 % 32);
						v204 = (words8(v203)[first(&v199) & 31] as u32);
						v206 = ceq_r(v203, splat(v204 as u32));
						v207 = and_r(v199, v206);
						v208 = (words8(v149)[first(&v207) & 31] as u32);
						v209 = (words8(v104)[first(&v207) & 31] as u32);
						b12_label_leaves_mixed(cx, fp.wrapping_add(51712), v207[0], v207[1], v207[2], v207[3], v207[4], v207[5], v207[6], v207[7], v105, v208, v209);
						v211 = bic_r(v199, v207);
						(v199, v200) = (v211, v207);
						continue 'l20;
					} else {
						return;
					}
				}
			} else {
				'b30: {
					'b25: {
						v181 = (words8(v149)[first(&v11) & 31] as u32);
						v182 = (fp as u64).wrapping_add(20224);
						v185 = v12.wrapping_add((((v181 as u64)).wrapping_mul(136u64)));
						core::ptr::copy((v185 as u64) as *const u8, (v182 as u64) as *mut u8, 136);
						v187 = (fp as u64).wrapping_add(51968);
						core::ptr::copy((v185 as u64) as *const u8, (v187 as u64) as *mut u8, 136);
						v189 = (fp as u64).wrapping_add(66816);
						core::ptr::copy((v185 as u64) as *const u8, (v189 as u64) as *mut u8, 136);
						v191 = (fp as u64).wrapping_add(66940);
						v192 = (((v191 as u64)) as *const u32).read_unaligned();
						v193 = v105.wrapping_add(64u64);
						v194 = (((v193 as u64)) as *const u64).read_unaligned();
						v196 = (((v194.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v196 == v192)) {
							v214 = (((v105 as u64)) as *const u64).read_unaligned();
							v215 = (((v193 as u64)) as *const u64).read_unaligned();
							v217 = (((v215.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v219 = v214.wrapping_sub(((v217 as u64)));
							(v223, v224) = (v30, v219);
							break 'b25;
						} else {
							if ((v196 == 0u32)) {
								v229 = 0u64;
								break 'b30;
							} else {
								(v223, v224) = (v11, v46);
								break 'b25;
							}
						}
					}
					v225 = any(&v223);
					if v225 {
						'b35: {
							v255 = (((v193 as u64)) as *const u64).read_unaligned();
							v257 = (((v255.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v257 == v192)) {
								v262 = (((v105.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v263 = (((v193 as u64)) as *const u64).read_unaligned();
								v265 = (((v263.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v268 = if any(&v223) { v262.wrapping_sub(((v265 as u64))) } else { v224 };
								(v272, v273) = (v30, v268);
								break 'b35;
							} else {
								if ((v257 == 0u32)) {
									v276 = if any(&v223) { 0u64 } else { v224 };
									v229 = v276;
									break 'b30;
								} else {
									(v272, v273) = (v223, v224);
									break 'b35;
								}
							}
						}
						v274 = any(&v272);
						if v274 {
							'b47: {
								v279 = (((v193 as u64)) as *const u64).read_unaligned();
								v281 = (((v279.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v281 == v192)) {
									v286 = (((v105.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v287 = (((v193 as u64)) as *const u64).read_unaligned();
									v289 = (((v287.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v292 = if any(&v272) { v286.wrapping_sub(((v289 as u64))) } else { v273 };
									(v296, v297) = (v30, v292);
									break 'b47;
								} else {
									if ((v281 == 0u32)) {
										v300 = if any(&v272) { 0u64 } else { v273 };
										v229 = v300;
										break 'b30;
									} else {
										(v296, v297) = (v272, v273);
										break 'b47;
									}
								}
							}
							v298 = any(&v296);
							if v298 {
								'b63: {
									v303 = (((v193 as u64)) as *const u64).read_unaligned();
									v305 = (((v303.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v305 == v192)) {
										v310 = (((v105.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v311 = (((v193 as u64)) as *const u64).read_unaligned();
										v313 = (((v311.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v316 = if any(&v296) { v310.wrapping_sub(((v313 as u64))) } else { v297 };
										(v320, v321) = (v30, v316);
										break 'b63;
									} else {
										if ((v305 == 0u32)) {
											v324 = if any(&v296) { 0u64 } else { v297 };
											v229 = v324;
											break 'b30;
										} else {
											(v320, v321) = (v296, v297);
											break 'b63;
										}
									}
								}
								v322 = any(&v320);
								if v322 {
									'b80: {
										v327 = (((v193 as u64)) as *const u64).read_unaligned();
										v329 = (((v327.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v329 == v192)) {
											v334 = (((v105.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v335 = (((v193 as u64)) as *const u64).read_unaligned();
											v337 = (((v335.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v340 = if any(&v320) { v334.wrapping_sub(((v337 as u64))) } else { v321 };
											(v344, v345) = (v30, v340);
											break 'b80;
										} else {
											if ((v329 == 0u32)) {
												v348 = if any(&v320) { 0u64 } else { v321 };
												v229 = v348;
												break 'b30;
											} else {
												(v344, v345) = (v320, v321);
												break 'b80;
											}
										}
									}
									v346 = any(&v344);
									if v346 {
										'b108: {
											v351 = (((v193 as u64)) as *const u64).read_unaligned();
											v353 = (((v351.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v353 == v192)) {
												v358 = (((v105.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v359 = (((v193 as u64)) as *const u64).read_unaligned();
												v361 = (((v359.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v364 = if any(&v344) { v358.wrapping_sub(((v361 as u64))) } else { v345 };
												(v368, v369) = (v30, v364);
												break 'b108;
											} else {
												if ((v353 == 0u32)) {
													v372 = if any(&v344) { 0u64 } else { v345 };
													v229 = v372;
													break 'b30;
												} else {
													(v368, v369) = (v344, v345);
													break 'b108;
												}
											}
										}
										v370 = any(&v368);
										if v370 {
											'b128: {
												v375 = (((v193 as u64)) as *const u64).read_unaligned();
												v377 = (((v375.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v377 == v192)) {
													v382 = (((v105.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v383 = (((v193 as u64)) as *const u64).read_unaligned();
													v385 = (((v383.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v388 = if any(&v368) { v382.wrapping_sub(((v385 as u64))) } else { v369 };
													(v392, v393) = (v30, v388);
													break 'b128;
												} else {
													if ((v377 == 0u32)) {
														v396 = if any(&v368) { 0u64 } else { v369 };
														v229 = v396;
														break 'b30;
													} else {
														(v392, v393) = (v368, v369);
														break 'b128;
													}
												}
											}
											v394 = any(&v392);
											if v394 {
												'b167: {
													v399 = (((v193 as u64)) as *const u64).read_unaligned();
													v401 = (((v399.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v401 == v192)) {
														v406 = (((v105.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v407 = (((v193 as u64)) as *const u64).read_unaligned();
														v409 = (((v407.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v412 = if any(&v392) { v406.wrapping_sub(((v409 as u64))) } else { v393 };
														(v416, v417) = (v30, v412);
														break 'b167;
													} else {
														if ((v401 == 0u32)) {
															v420 = if any(&v392) { 0u64 } else { v393 };
															v229 = v420;
															break 'b30;
														} else {
															(v416, v417) = (v392, v393);
															break 'b167;
														}
													}
												}
												v418 = if any(&v416) { 0u64 } else { v417 };
												v229 = v418;
												break 'b30;
											} else {
												v229 = v393;
												break 'b30;
											}
										} else {
											v229 = v369;
											break 'b30;
										}
									} else {
										v229 = v345;
										break 'b30;
									}
								} else {
									v229 = v321;
									break 'b30;
								}
							} else {
								v229 = v297;
								break 'b30;
							}
						} else {
							v229 = v273;
							break 'b30;
						}
					} else {
						v229 = v224;
						break 'b30;
					}
				}
				v230 = (((v189 as u64)) as *const u32).read_unaligned();
				v232 = v229.wrapping_add(((v230 as u64)));
				v234 = (((v105.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v235 = (fp as u64).wrapping_add(56320);
				v236 = v235.wrapping_add(16u64);
				core::ptr::copy((v187 as u64) as *const u8, (v236 as u64) as *mut u8, 136);
				v238 = (fp as u64).wrapping_add(24576);
				v239 = v238.wrapping_add(16u64);
				core::ptr::copy((v187 as u64) as *const u8, (v239 as u64) as *mut u8, 136);
				(((v238.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v232);
				(((v238.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v234);
				v245 = (fp as u64).wrapping_add(20232);
				v246 = (((v245 as u64)) as *const u32).read_unaligned();
				v247 = v246.checked_div(32u32).unwrap_or(0);
				v249 = v247.wrapping_add(2u32.wrapping_mul(v181));
				v251 = clt_r(v104, splat(v249 as u32));
				v252 = bic_r(v11, v251);
				v253 = any(&v252);
				if v253 {
					v423 = sub_r(v104, splat(v249 as u32));
					v424 = (fp as u64).wrapping_add(20228);
					v425 = (((v424 as u64)) as *const u32).read_unaligned();
					v426 = mul_r(v423, splat(32u32 as u32));
					v428 = cge_r(v426, splat(v425 as u32));
					v429 = and_r(v252, v428);
					v430 = orr_r(v251, v429);
					v431 = bic_r(v252, v430);
					v432 = any(&v431);
					if v432 {
						'b46: {
							v435 = (((v238 as u64)) as *const u64).read_unaligned();
							v436 = (fp as u64).wrapping_add(20308);
							v437 = (((v436 as u64)) as *const u32).read_unaligned();
							v440 = v435.wrapping_add(((((v437 as i32)) as u64)));
							v443 = cle_r(add_r(v426, splat(32u32 as u32)), splat(v425 as u32));
							v444 = bic_r(v431, v443);
							v445 = bsl_r(v444, splat(0u32 as u32), splat(1u32 as u32));
							v446 = all_eq_r(&v445, &v431);
							if v446 {
								v449 = (words8(v445)[first(&v431) & 31] as u32);
								v451 = bsl_r(v431, splat(if ((v449 != 0u32)) { u32::MAX } else { 0 }), splat(if v446 { u32::MAX } else { 0 }));
								v454 = v451;
								break 'b46;
							} else {
								v454 = splat(if v446 { u32::MAX } else { 0 });
								break 'b46;
							}
						}
						v456 = (words8(and_r(v454, splat(1)))[first(&v431) & 31] as i32);
						if ((!((v456 != 0)))) {
							v460 = sub_r(splat(v425 as u32), v426);
							v462 = clt_r(splat(32u32 as u32), v460);
							v463 = bic_r(v431, v462);
							v464 = bsl_r(v463, v460, splat(32u32 as u32));
							(v467, v468) = (v431, v431);
							'l54: loop {
								v469 = any(&v467);
								if v469 {
									v471 = iota(cx.lid0 % 32);
									v472 = (words8(v471)[first(&v467) & 31] as u32);
									v474 = ceq_r(v471, splat(v472 as u32));
									v475 = and_r(v467, v474);
									v476 = (words8(v423)[first(&v475) & 31] as u32);
									v477 = (words8(v426)[first(&v475) & 31] as u32);
									v478 = (words8(v464)[first(&v475) & 31] as u32);
									b13_label_leaves_tail(cx, fp.wrapping_add(51712), v475[0], v475[1], v475[2], v475[3], v475[4], v475[5], v475[6], v475[7], v238, v440, v249, v476, v477, v478);
									v480 = bic_r(v467, v475);
									(v467, v468) = (v480, v475);
									continue 'l54;
								} else {
									return;
								}
							}
						} else {
							if v432 {
								'b68: {
									if v432 {
										if ((0u32 < v71)) {
											(v485, v486) = (v431, 0u32);
											'l71: loop {
												'b85: {
													v490 = (((base_on(&v485, (v13.wrapping_add((((v486 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v491 = (v490 & 255u32);
													if ((v491 != 18u32)) {
														if ((v491 != 19u32)) {
															if ((v491 != 21u32)) {
																if ((v491 != 22u32)) {
																	v515 = bsl_r(v485, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
																	v494 = v515;
																	break 'b68;
																} else {
																	break 'b85;
																}
															} else {
																break 'b85;
															}
														} else {
															break 'b85;
														}
													} else {
														break 'b85;
													}
												}
												v503 = bic_r(v485, v430);
												v504 = any(&v503);
												if v504 {
													v518 = v486.wrapping_add(1u32);
													if v504 {
														if ((v518 < v71)) {
															(v485, v486) = (v503, v518);
															continue 'l71;
														} else {
															v494 = splat(if false { u32::MAX } else { 0 });
															break 'b68;
														}
													} else {
														v494 = splat(if false { u32::MAX } else { 0 });
														break 'b68;
													}
												} else {
													v494 = splat(if false { u32::MAX } else { 0 });
													break 'b68;
												}
											}
										} else {
											v494 = splat(if false { u32::MAX } else { 0 });
											break 'b68;
										}
									} else {
										v494 = splat(if false { u32::MAX } else { 0 });
										break 'b68;
									}
								}
								v495 = bic_r(v431, v430);
								v496 = any(&v495);
								if v496 {
									'b88: {
										v526 = (words8(v494)[first(&v495) & 31] != 0);
										if v526 {
											'b95: {
												v529 = bsl_r(v495, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
												v531 = (words8(and_r(v529, splat(1)))[first(&v495) & 31] as i32);
												v532 = (v531 != 0);
												if v532 {
													v545 = 16u32;
													break 'b95;
												} else {
													v543 = (((v239.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v545 = v543;
													break 'b95;
												}
											}
											'b113: {
												if v532 {
													v554 = 16u32;
													break 'b113;
												} else {
													v552 = (((v239.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v554 = v552;
													break 'b113;
												}
											}
											'b123: {
												v555 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v426.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v556 = false;
												if v556 {
													v565 = 16u32;
													break 'b123;
												} else {
													v563 = (((v239.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v565 = v563;
													break 'b123;
												}
											}
											'b141: {
												v566 = mul_r(v555, splat(v565 as u32));
												if v556 {
													v575 = 16u32;
													break 'b141;
												} else {
													v573 = (((v239.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v575 = v573;
													break 'b141;
												}
											}
											'b171: {
												v576 = add_r(v566, splat(v575 as u32));
												v578 = add_r(v576, and_r(v426, splat(1023u32 as u32)));
												if v496 {
													(v580, v581) = (v495, 0u32);
													'l170: loop {
														'b205: {
															v582 = (((base_on(&v580, (v238 as u64)) as u64)) as *const u64).read_unaligned();
															v583 = cat_w(v578, R([vdupq_n_u32(0); 8]));
															v584 = v581.wrapping_mul(4u32);
															v585 = (v584 as u64);
															v586 = add64(v583, splat64(v585 as u64));
															v587 = any(&v580);
															if v587 {
																v596 = ld_u32((0u64.wrapping_add((v585 as u64)).wrapping_add((v582 as u64))) as *const u8, ix_on(v580, v578), 1);
																v597 = cat_w(v596, R([vdupq_n_u32(0); 8]));
																v600 = v597;
																break 'b205;
															} else {
																v600 = splat64(v62 as u64);
																break 'b205;
															}
														}
														'b249: {
															v601 = lo::<8, 16>(v600);
															v602 = and_r(v601, splat(255u32 as u32));
															v604 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v601.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v606 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v601.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v607 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v601.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v609 = clt_r(v602, v604);
															v610 = bic_r(v580, v609);
															v611 = bsl_r(v610, v602, v604);
															v613 = clt_r(v606, v607);
															v614 = bic_r(v580, v613);
															v615 = bsl_r(v614, v606, v607);
															v617 = clt_r(v611, v615);
															v618 = bic_r(v580, v617);
															v621 = cge_r(bsl_r(v618, v611, v615), splat(v545 as u32));
															v622 = and_r(v580, v621);
															v623 = any(&v622);
															if v623 {
																'b266: {
																	v626 = cge_r(v602, splat(v545 as u32));
																	v627 = and_r(v622, v626);
																	v628 = any(&v627);
																	if v628 {
																		v674 = add_r(v426, splat(v584 as u32));
																		(v683, v684, v685) = (v627, v627, splat(v49 as u32));
																		'l265: loop {
																			v686 = any(&v683);
																			if v686 {
																				v688 = iota(cx.lid0 % 32);
																				v689 = (words8(v688)[first(&v683) & 31] as u32);
																				v691 = ceq_r(v688, splat(v689 as u32));
																				v692 = and_r(v683, v691);
																				v693 = (words8(v674)[first(&v692) & 31] as u32);
																				v694 = (words8(v602)[first(&v692) & 31] as u32);
																				v695 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v692[0], v692[1], v692[2], v692[3], v692[4], v692[5], v692[6], v692[7], v238, v693, v694, v545, v554);
																				v696 = bsl_r(v692, splat(v695 as u32), v685);
																				v697 = bic_r(v683, v692);
																				(v683, v684, v685) = (v697, v692, v696);
																				continue 'l265;
																			} else {
																				v699 = bsl_r(v627, v685, v602);
																				v677 = v699;
																				break 'b266;
																			}
																		}
																	} else {
																		v677 = v602;
																		break 'b266;
																	}
																}
																'b310: {
																	v679 = cge_r(v604, splat(v545 as u32));
																	v680 = and_r(v622, v679);
																	v681 = any(&v680);
																	if v681 {
																		v702 = add_r(add_r(v426, splat(v584 as u32)), splat(1u32 as u32));
																		(v711, v712, v713) = (v680, v680, splat(v49 as u32));
																		'l309: loop {
																			v714 = any(&v711);
																			if v714 {
																				v716 = iota(cx.lid0 % 32);
																				v717 = (words8(v716)[first(&v711) & 31] as u32);
																				v719 = ceq_r(v716, splat(v717 as u32));
																				v720 = and_r(v711, v719);
																				v721 = (words8(v702)[first(&v720) & 31] as u32);
																				v722 = (words8(v604)[first(&v720) & 31] as u32);
																				v723 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v720[0], v720[1], v720[2], v720[3], v720[4], v720[5], v720[6], v720[7], v238, v721, v722, v545, v554);
																				v724 = bsl_r(v720, splat(v723 as u32), v713);
																				v725 = bic_r(v711, v720);
																				(v711, v712, v713) = (v725, v720, v724);
																				continue 'l309;
																			} else {
																				v727 = bsl_r(v680, v713, v604);
																				v705 = v727;
																				break 'b310;
																			}
																		}
																	} else {
																		v705 = v604;
																		break 'b310;
																	}
																}
																'b355: {
																	v707 = cge_r(v606, splat(v545 as u32));
																	v708 = and_r(v622, v707);
																	v709 = any(&v708);
																	if v709 {
																		v730 = add_r(add_r(v426, splat(v584 as u32)), splat(2u32 as u32));
																		(v739, v740, v741) = (v708, v708, splat(v49 as u32));
																		'l354: loop {
																			v742 = any(&v739);
																			if v742 {
																				v744 = iota(cx.lid0 % 32);
																				v745 = (words8(v744)[first(&v739) & 31] as u32);
																				v747 = ceq_r(v744, splat(v745 as u32));
																				v748 = and_r(v739, v747);
																				v749 = (words8(v730)[first(&v748) & 31] as u32);
																				v750 = (words8(v606)[first(&v748) & 31] as u32);
																				v751 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v748[0], v748[1], v748[2], v748[3], v748[4], v748[5], v748[6], v748[7], v238, v749, v750, v545, v554);
																				v752 = bsl_r(v748, splat(v751 as u32), v741);
																				v753 = bic_r(v739, v748);
																				(v739, v740, v741) = (v753, v748, v752);
																				continue 'l354;
																			} else {
																				v755 = bsl_r(v708, v741, v606);
																				v733 = v755;
																				break 'b355;
																			}
																		}
																	} else {
																		v733 = v606;
																		break 'b355;
																	}
																}
																v735 = cge_r(v607, splat(v545 as u32));
																v736 = and_r(v622, v735);
																v737 = any(&v736);
																if v737 {
																	v758 = add_r(add_r(v426, splat(v584 as u32)), splat(3u32 as u32));
																	(v761, v762, v763) = (v736, v736, splat(v49 as u32));
																	'l379: loop {
																		v764 = any(&v761);
																		if v764 {
																			v766 = iota(cx.lid0 % 32);
																			v767 = (words8(v766)[first(&v761) & 31] as u32);
																			v769 = ceq_r(v766, splat(v767 as u32));
																			v770 = and_r(v761, v769);
																			v771 = (words8(v758)[first(&v770) & 31] as u32);
																			v772 = (words8(v607)[first(&v770) & 31] as u32);
																			v773 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v770[0], v770[1], v770[2], v770[3], v770[4], v770[5], v770[6], v770[7], v238, v771, v772, v545, v554);
																			v774 = bsl_r(v770, splat(v773 as u32), v763);
																			v775 = bic_r(v761, v770);
																			(v761, v762, v763) = (v775, v770, v774);
																			continue 'l379;
																		} else {
																			v777 = bsl_r(v736, v763, v607);
																			(v631, v632, v633, v634) = (v677, v705, v733, v777);
																			break 'b249;
																		}
																	}
																} else {
																	(v631, v632, v633, v634) = (v677, v705, v733, v607);
																	break 'b249;
																}
															} else {
																(v631, v632, v633, v634) = (v602, v604, v606, v607);
																break 'b249;
															}
														}
														v635 = fla((fp as u64).wrapping_add(35840), 4);
														v637 = ((v584 as u64)).wrapping_mul(4u64);
														v2073 = v637.wrapping_shl(5u64 as u32);
														{ let v = v631; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2073 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v580, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2073 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v642 = ((v584.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
														v2075 = v642.wrapping_shl(5u64 as u32);
														{ let v = v632; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2075 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v580, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2075 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v647 = ((v584.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
														v2077 = v647.wrapping_shl(5u64 as u32);
														{ let v = v633; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2077 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v580, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2077 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v652 = ((v584.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
														v2079 = v652.wrapping_shl(5u64 as u32);
														{ let v = v634; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2079 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v580, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2079 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v631, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v580);
														prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v632, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v580);
														prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v633, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v580);
														prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v634, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v580);
														v671 = bic_r(v580, v430);
														v672 = any(&v671);
														if v672 {
															v779 = v581.wrapping_add(1u32);
															if v672 {
																if ((v779 < 8u32)) {
																	'b356: {
																		v785 = (((v238 as u64)) as *const u64).read_unaligned();
																		v786 = v779.wrapping_mul(4u32);
																		v787 = (v786 as u64);
																		v788 = add64(v583, splat64(v787 as u64));
																		if v672 {
																			v793 = ld_u32((0u64.wrapping_add((v787 as u64)).wrapping_add((v785 as u64))) as *const u8, ix_on(v671, v578), 1);
																			v794 = cat_w(v793, R([vdupq_n_u32(0); 8]));
																			v797 = v794;
																			break 'b356;
																		} else {
																			v797 = splat64(v62 as u64);
																			break 'b356;
																		}
																	}
																	'b382: {
																		v798 = lo::<8, 16>(v797);
																		v799 = and_r(v798, splat(255u32 as u32));
																		v801 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v798.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v803 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v798.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v804 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v798.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																		v806 = clt_r(v799, v801);
																		v807 = bic_r(v671, v806);
																		v808 = bsl_r(v807, v799, v801);
																		v810 = clt_r(v803, v804);
																		v811 = bic_r(v671, v810);
																		v812 = bsl_r(v811, v803, v804);
																		v814 = clt_r(v808, v812);
																		v815 = bic_r(v671, v814);
																		v818 = cge_r(bsl_r(v815, v808, v812), splat(v545 as u32));
																		v819 = and_r(v671, v818);
																		v820 = any(&v819);
																		if v820 {
																			'b390: {
																				v823 = cge_r(v799, splat(v545 as u32));
																				v824 = and_r(v819, v823);
																				v825 = any(&v824);
																				if v825 {
																					v870 = add_r(v426, splat(v786 as u32));
																					(v879, v880, v881) = (v824, v824, splat(v49 as u32));
																					'l389: loop {
																						v882 = any(&v879);
																						if v882 {
																							v884 = iota(cx.lid0 % 32);
																							v885 = (words8(v884)[first(&v879) & 31] as u32);
																							v887 = ceq_r(v884, splat(v885 as u32));
																							v888 = and_r(v879, v887);
																							v889 = (words8(v870)[first(&v888) & 31] as u32);
																							v890 = (words8(v799)[first(&v888) & 31] as u32);
																							v891 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v888[0], v888[1], v888[2], v888[3], v888[4], v888[5], v888[6], v888[7], v238, v889, v890, v545, v554);
																							v892 = bsl_r(v888, splat(v891 as u32), v881);
																							v893 = bic_r(v879, v888);
																							(v879, v880, v881) = (v893, v888, v892);
																							continue 'l389;
																						} else {
																							v895 = bsl_r(v824, v881, v799);
																							v873 = v895;
																							break 'b390;
																						}
																					}
																				} else {
																					v873 = v799;
																					break 'b390;
																				}
																			}
																			'b404: {
																				v875 = cge_r(v801, splat(v545 as u32));
																				v876 = and_r(v819, v875);
																				v877 = any(&v876);
																				if v877 {
																					v898 = add_r(add_r(v426, splat(v786 as u32)), splat(1u32 as u32));
																					(v907, v908, v909) = (v876, v876, splat(v49 as u32));
																					'l403: loop {
																						v910 = any(&v907);
																						if v910 {
																							v912 = iota(cx.lid0 % 32);
																							v913 = (words8(v912)[first(&v907) & 31] as u32);
																							v915 = ceq_r(v912, splat(v913 as u32));
																							v916 = and_r(v907, v915);
																							v917 = (words8(v898)[first(&v916) & 31] as u32);
																							v918 = (words8(v801)[first(&v916) & 31] as u32);
																							v919 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v916[0], v916[1], v916[2], v916[3], v916[4], v916[5], v916[6], v916[7], v238, v917, v918, v545, v554);
																							v920 = bsl_r(v916, splat(v919 as u32), v909);
																							v921 = bic_r(v907, v916);
																							(v907, v908, v909) = (v921, v916, v920);
																							continue 'l403;
																						} else {
																							v923 = bsl_r(v876, v909, v801);
																							v901 = v923;
																							break 'b404;
																						}
																					}
																				} else {
																					v901 = v801;
																					break 'b404;
																				}
																			}
																			'b416: {
																				v903 = cge_r(v803, splat(v545 as u32));
																				v904 = and_r(v819, v903);
																				v905 = any(&v904);
																				if v905 {
																					v926 = add_r(add_r(v426, splat(v786 as u32)), splat(2u32 as u32));
																					(v935, v936, v937) = (v904, v904, splat(v49 as u32));
																					'l415: loop {
																						v938 = any(&v935);
																						if v938 {
																							v940 = iota(cx.lid0 % 32);
																							v941 = (words8(v940)[first(&v935) & 31] as u32);
																							v943 = ceq_r(v940, splat(v941 as u32));
																							v944 = and_r(v935, v943);
																							v945 = (words8(v926)[first(&v944) & 31] as u32);
																							v946 = (words8(v803)[first(&v944) & 31] as u32);
																							v947 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v944[0], v944[1], v944[2], v944[3], v944[4], v944[5], v944[6], v944[7], v238, v945, v946, v545, v554);
																							v948 = bsl_r(v944, splat(v947 as u32), v937);
																							v949 = bic_r(v935, v944);
																							(v935, v936, v937) = (v949, v944, v948);
																							continue 'l415;
																						} else {
																							v951 = bsl_r(v904, v937, v803);
																							v929 = v951;
																							break 'b416;
																						}
																					}
																				} else {
																					v929 = v803;
																					break 'b416;
																				}
																			}
																			v931 = cge_r(v804, splat(v545 as u32));
																			v932 = and_r(v819, v931);
																			v933 = any(&v932);
																			if v933 {
																				v954 = add_r(add_r(v426, splat(v786 as u32)), splat(3u32 as u32));
																				(v957, v958, v959) = (v932, v932, splat(v49 as u32));
																				'l424: loop {
																					v960 = any(&v957);
																					if v960 {
																						v962 = iota(cx.lid0 % 32);
																						v963 = (words8(v962)[first(&v957) & 31] as u32);
																						v965 = ceq_r(v962, splat(v963 as u32));
																						v966 = and_r(v957, v965);
																						v967 = (words8(v954)[first(&v966) & 31] as u32);
																						v968 = (words8(v804)[first(&v966) & 31] as u32);
																						v969 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v966[0], v966[1], v966[2], v966[3], v966[4], v966[5], v966[6], v966[7], v238, v967, v968, v545, v554);
																						v970 = bsl_r(v966, splat(v969 as u32), v959);
																						v971 = bic_r(v957, v966);
																						(v957, v958, v959) = (v971, v966, v970);
																						continue 'l424;
																					} else {
																						v973 = bsl_r(v932, v959, v804);
																						(v828, v829, v830, v831) = (v873, v901, v929, v973);
																						break 'b382;
																					}
																				}
																			} else {
																				(v828, v829, v830, v831) = (v873, v901, v929, v804);
																				break 'b382;
																			}
																		} else {
																			(v828, v829, v830, v831) = (v799, v801, v803, v804);
																			break 'b382;
																		}
																	}
																	v833 = ((v786 as u64)).wrapping_mul(4u64);
																	v2081 = v833.wrapping_shl(5u64 as u32);
																	{ let v = v828; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2081 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v671, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2081 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v838 = ((v786.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																	v2083 = v838.wrapping_shl(5u64 as u32);
																	{ let v = v829; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2083 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v671, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2083 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v843 = ((v786.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																	v2085 = v843.wrapping_shl(5u64 as u32);
																	{ let v = v830; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2085 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v671, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2085 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v848 = ((v786.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																	v2087 = v848.wrapping_shl(5u64 as u32);
																	{ let v = v831; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2087 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v671, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2087 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v828, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v671);
																	prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v829, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v671);
																	prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v830, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v671);
																	prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v831, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v671);
																	v867 = bic_r(v671, v430);
																	v868 = any(&v867);
																	if v868 {
																		v975 = v779.wrapping_add(1u32);
																		if v868 {
																			if ((v975 < 8u32)) {
																				'b417: {
																					v981 = (((v238 as u64)) as *const u64).read_unaligned();
																					v982 = v975.wrapping_mul(4u32);
																					v983 = (v982 as u64);
																					v984 = add64(v583, splat64(v983 as u64));
																					if v868 {
																						v989 = ld_u32((0u64.wrapping_add((v983 as u64)).wrapping_add((v981 as u64))) as *const u8, ix_on(v867, v578), 1);
																						v990 = cat_w(v989, R([vdupq_n_u32(0); 8]));
																						v993 = v990;
																						break 'b417;
																					} else {
																						v993 = splat64(v62 as u64);
																						break 'b417;
																					}
																				}
																				'b427: {
																					v994 = lo::<8, 16>(v993);
																					v995 = and_r(v994, splat(255u32 as u32));
																					v997 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v994.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v999 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v994.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1000 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v994.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																					v1002 = clt_r(v995, v997);
																					v1003 = bic_r(v867, v1002);
																					v1004 = bsl_r(v1003, v995, v997);
																					v1006 = clt_r(v999, v1000);
																					v1007 = bic_r(v867, v1006);
																					v1008 = bsl_r(v1007, v999, v1000);
																					v1010 = clt_r(v1004, v1008);
																					v1011 = bic_r(v867, v1010);
																					v1014 = cge_r(bsl_r(v1011, v1004, v1008), splat(v545 as u32));
																					v1015 = and_r(v867, v1014);
																					v1016 = any(&v1015);
																					if v1016 {
																						'b431: {
																							v1019 = cge_r(v995, splat(v545 as u32));
																							v1020 = and_r(v1015, v1019);
																							v1021 = any(&v1020);
																							if v1021 {
																								v1066 = add_r(v426, splat(v982 as u32));
																								(v1075, v1076, v1077) = (v1020, v1020, splat(v49 as u32));
																								'l430: loop {
																									v1078 = any(&v1075);
																									if v1078 {
																										v1080 = iota(cx.lid0 % 32);
																										v1081 = (words8(v1080)[first(&v1075) & 31] as u32);
																										v1083 = ceq_r(v1080, splat(v1081 as u32));
																										v1084 = and_r(v1075, v1083);
																										v1085 = (words8(v1066)[first(&v1084) & 31] as u32);
																										v1086 = (words8(v995)[first(&v1084) & 31] as u32);
																										v1087 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1084[0], v1084[1], v1084[2], v1084[3], v1084[4], v1084[5], v1084[6], v1084[7], v238, v1085, v1086, v545, v554);
																										v1088 = bsl_r(v1084, splat(v1087 as u32), v1077);
																										v1089 = bic_r(v1075, v1084);
																										(v1075, v1076, v1077) = (v1089, v1084, v1088);
																										continue 'l430;
																									} else {
																										v1091 = bsl_r(v1020, v1077, v995);
																										v1069 = v1091;
																										break 'b431;
																									}
																								}
																							} else {
																								v1069 = v995;
																								break 'b431;
																							}
																						}
																						'b441: {
																							v1071 = cge_r(v997, splat(v545 as u32));
																							v1072 = and_r(v1015, v1071);
																							v1073 = any(&v1072);
																							if v1073 {
																								v1094 = add_r(add_r(v426, splat(v982 as u32)), splat(1u32 as u32));
																								(v1103, v1104, v1105) = (v1072, v1072, splat(v49 as u32));
																								'l440: loop {
																									v1106 = any(&v1103);
																									if v1106 {
																										v1108 = iota(cx.lid0 % 32);
																										v1109 = (words8(v1108)[first(&v1103) & 31] as u32);
																										v1111 = ceq_r(v1108, splat(v1109 as u32));
																										v1112 = and_r(v1103, v1111);
																										v1113 = (words8(v1094)[first(&v1112) & 31] as u32);
																										v1114 = (words8(v997)[first(&v1112) & 31] as u32);
																										v1115 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1112[0], v1112[1], v1112[2], v1112[3], v1112[4], v1112[5], v1112[6], v1112[7], v238, v1113, v1114, v545, v554);
																										v1116 = bsl_r(v1112, splat(v1115 as u32), v1105);
																										v1117 = bic_r(v1103, v1112);
																										(v1103, v1104, v1105) = (v1117, v1112, v1116);
																										continue 'l440;
																									} else {
																										v1119 = bsl_r(v1072, v1105, v997);
																										v1097 = v1119;
																										break 'b441;
																									}
																								}
																							} else {
																								v1097 = v997;
																								break 'b441;
																							}
																						}
																						'b451: {
																							v1099 = cge_r(v999, splat(v545 as u32));
																							v1100 = and_r(v1015, v1099);
																							v1101 = any(&v1100);
																							if v1101 {
																								v1122 = add_r(add_r(v426, splat(v982 as u32)), splat(2u32 as u32));
																								(v1131, v1132, v1133) = (v1100, v1100, splat(v49 as u32));
																								'l450: loop {
																									v1134 = any(&v1131);
																									if v1134 {
																										v1136 = iota(cx.lid0 % 32);
																										v1137 = (words8(v1136)[first(&v1131) & 31] as u32);
																										v1139 = ceq_r(v1136, splat(v1137 as u32));
																										v1140 = and_r(v1131, v1139);
																										v1141 = (words8(v1122)[first(&v1140) & 31] as u32);
																										v1142 = (words8(v999)[first(&v1140) & 31] as u32);
																										v1143 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1140[0], v1140[1], v1140[2], v1140[3], v1140[4], v1140[5], v1140[6], v1140[7], v238, v1141, v1142, v545, v554);
																										v1144 = bsl_r(v1140, splat(v1143 as u32), v1133);
																										v1145 = bic_r(v1131, v1140);
																										(v1131, v1132, v1133) = (v1145, v1140, v1144);
																										continue 'l450;
																									} else {
																										v1147 = bsl_r(v1100, v1133, v999);
																										v1125 = v1147;
																										break 'b451;
																									}
																								}
																							} else {
																								v1125 = v999;
																								break 'b451;
																							}
																						}
																						v1127 = cge_r(v1000, splat(v545 as u32));
																						v1128 = and_r(v1015, v1127);
																						v1129 = any(&v1128);
																						if v1129 {
																							v1150 = add_r(add_r(v426, splat(v982 as u32)), splat(3u32 as u32));
																							(v1153, v1154, v1155) = (v1128, v1128, splat(v49 as u32));
																							'l459: loop {
																								v1156 = any(&v1153);
																								if v1156 {
																									v1158 = iota(cx.lid0 % 32);
																									v1159 = (words8(v1158)[first(&v1153) & 31] as u32);
																									v1161 = ceq_r(v1158, splat(v1159 as u32));
																									v1162 = and_r(v1153, v1161);
																									v1163 = (words8(v1150)[first(&v1162) & 31] as u32);
																									v1164 = (words8(v1000)[first(&v1162) & 31] as u32);
																									v1165 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1162[0], v1162[1], v1162[2], v1162[3], v1162[4], v1162[5], v1162[6], v1162[7], v238, v1163, v1164, v545, v554);
																									v1166 = bsl_r(v1162, splat(v1165 as u32), v1155);
																									v1167 = bic_r(v1153, v1162);
																									(v1153, v1154, v1155) = (v1167, v1162, v1166);
																									continue 'l459;
																								} else {
																									v1169 = bsl_r(v1128, v1155, v1000);
																									(v1024, v1025, v1026, v1027) = (v1069, v1097, v1125, v1169);
																									break 'b427;
																								}
																							}
																						} else {
																							(v1024, v1025, v1026, v1027) = (v1069, v1097, v1125, v1000);
																							break 'b427;
																						}
																					} else {
																						(v1024, v1025, v1026, v1027) = (v995, v997, v999, v1000);
																						break 'b427;
																					}
																				}
																				v1029 = ((v982 as u64)).wrapping_mul(4u64);
																				v2089 = v1029.wrapping_shl(5u64 as u32);
																				{ let v = v1024; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2089 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v867, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2089 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1034 = ((v982.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																				v2091 = v1034.wrapping_shl(5u64 as u32);
																				{ let v = v1025; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2091 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v867, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2091 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1039 = ((v982.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																				v2093 = v1039.wrapping_shl(5u64 as u32);
																				{ let v = v1026; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2093 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v867, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2093 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1044 = ((v982.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																				v2095 = v1044.wrapping_shl(5u64 as u32);
																				{ let v = v1027; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2095 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v867, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2095 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v1024, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v867);
																				prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v1025, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v867);
																				prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v1026, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v867);
																				prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v1027, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v867);
																				v1063 = bic_r(v867, v430);
																				v1064 = any(&v1063);
																				if v1064 {
																					v1171 = v975.wrapping_add(1u32);
																					if v1064 {
																						if ((v1171 < 8u32)) {
																							'b452: {
																								v1177 = (((v238 as u64)) as *const u64).read_unaligned();
																								v1178 = v1171.wrapping_mul(4u32);
																								v1179 = (v1178 as u64);
																								v1180 = add64(v583, splat64(v1179 as u64));
																								if v1064 {
																									v1185 = ld_u32((0u64.wrapping_add((v1179 as u64)).wrapping_add((v1177 as u64))) as *const u8, ix_on(v1063, v578), 1);
																									v1186 = cat_w(v1185, R([vdupq_n_u32(0); 8]));
																									v1189 = v1186;
																									break 'b452;
																								} else {
																									v1189 = splat64(v62 as u64);
																									break 'b452;
																								}
																							}
																							'b462: {
																								v1190 = lo::<8, 16>(v1189);
																								v1191 = and_r(v1190, splat(255u32 as u32));
																								v1193 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1190.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1195 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1190.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1196 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1190.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																								v1198 = clt_r(v1191, v1193);
																								v1199 = bic_r(v1063, v1198);
																								v1200 = bsl_r(v1199, v1191, v1193);
																								v1202 = clt_r(v1195, v1196);
																								v1203 = bic_r(v1063, v1202);
																								v1204 = bsl_r(v1203, v1195, v1196);
																								v1206 = clt_r(v1200, v1204);
																								v1207 = bic_r(v1063, v1206);
																								v1210 = cge_r(bsl_r(v1207, v1200, v1204), splat(v545 as u32));
																								v1211 = and_r(v1063, v1210);
																								v1212 = any(&v1211);
																								if v1212 {
																									'b466: {
																										v1215 = cge_r(v1191, splat(v545 as u32));
																										v1216 = and_r(v1211, v1215);
																										v1217 = any(&v1216);
																										if v1217 {
																											v1262 = add_r(v426, splat(v1178 as u32));
																											(v1271, v1272, v1273) = (v1216, v1216, splat(v49 as u32));
																											'l465: loop {
																												v1274 = any(&v1271);
																												if v1274 {
																													v1276 = iota(cx.lid0 % 32);
																													v1277 = (words8(v1276)[first(&v1271) & 31] as u32);
																													v1279 = ceq_r(v1276, splat(v1277 as u32));
																													v1280 = and_r(v1271, v1279);
																													v1281 = (words8(v1262)[first(&v1280) & 31] as u32);
																													v1282 = (words8(v1191)[first(&v1280) & 31] as u32);
																													v1283 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1280[0], v1280[1], v1280[2], v1280[3], v1280[4], v1280[5], v1280[6], v1280[7], v238, v1281, v1282, v545, v554);
																													v1284 = bsl_r(v1280, splat(v1283 as u32), v1273);
																													v1285 = bic_r(v1271, v1280);
																													(v1271, v1272, v1273) = (v1285, v1280, v1284);
																													continue 'l465;
																												} else {
																													v1287 = bsl_r(v1216, v1273, v1191);
																													v1265 = v1287;
																													break 'b466;
																												}
																											}
																										} else {
																											v1265 = v1191;
																											break 'b466;
																										}
																									}
																									'b476: {
																										v1267 = cge_r(v1193, splat(v545 as u32));
																										v1268 = and_r(v1211, v1267);
																										v1269 = any(&v1268);
																										if v1269 {
																											v1290 = add_r(add_r(v426, splat(v1178 as u32)), splat(1u32 as u32));
																											(v1299, v1300, v1301) = (v1268, v1268, splat(v49 as u32));
																											'l475: loop {
																												v1302 = any(&v1299);
																												if v1302 {
																													v1304 = iota(cx.lid0 % 32);
																													v1305 = (words8(v1304)[first(&v1299) & 31] as u32);
																													v1307 = ceq_r(v1304, splat(v1305 as u32));
																													v1308 = and_r(v1299, v1307);
																													v1309 = (words8(v1290)[first(&v1308) & 31] as u32);
																													v1310 = (words8(v1193)[first(&v1308) & 31] as u32);
																													v1311 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1308[0], v1308[1], v1308[2], v1308[3], v1308[4], v1308[5], v1308[6], v1308[7], v238, v1309, v1310, v545, v554);
																													v1312 = bsl_r(v1308, splat(v1311 as u32), v1301);
																													v1313 = bic_r(v1299, v1308);
																													(v1299, v1300, v1301) = (v1313, v1308, v1312);
																													continue 'l475;
																												} else {
																													v1315 = bsl_r(v1268, v1301, v1193);
																													v1293 = v1315;
																													break 'b476;
																												}
																											}
																										} else {
																											v1293 = v1193;
																											break 'b476;
																										}
																									}
																									'b484: {
																										v1295 = cge_r(v1195, splat(v545 as u32));
																										v1296 = and_r(v1211, v1295);
																										v1297 = any(&v1296);
																										if v1297 {
																											v1318 = add_r(add_r(v426, splat(v1178 as u32)), splat(2u32 as u32));
																											(v1327, v1328, v1329) = (v1296, v1296, splat(v49 as u32));
																											'l483: loop {
																												v1330 = any(&v1327);
																												if v1330 {
																													v1332 = iota(cx.lid0 % 32);
																													v1333 = (words8(v1332)[first(&v1327) & 31] as u32);
																													v1335 = ceq_r(v1332, splat(v1333 as u32));
																													v1336 = and_r(v1327, v1335);
																													v1337 = (words8(v1318)[first(&v1336) & 31] as u32);
																													v1338 = (words8(v1195)[first(&v1336) & 31] as u32);
																													v1339 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1336[0], v1336[1], v1336[2], v1336[3], v1336[4], v1336[5], v1336[6], v1336[7], v238, v1337, v1338, v545, v554);
																													v1340 = bsl_r(v1336, splat(v1339 as u32), v1329);
																													v1341 = bic_r(v1327, v1336);
																													(v1327, v1328, v1329) = (v1341, v1336, v1340);
																													continue 'l483;
																												} else {
																													v1343 = bsl_r(v1296, v1329, v1195);
																													v1321 = v1343;
																													break 'b484;
																												}
																											}
																										} else {
																											v1321 = v1195;
																											break 'b484;
																										}
																									}
																									v1323 = cge_r(v1196, splat(v545 as u32));
																									v1324 = and_r(v1211, v1323);
																									v1325 = any(&v1324);
																									if v1325 {
																										v1346 = add_r(add_r(v426, splat(v1178 as u32)), splat(3u32 as u32));
																										(v1349, v1350, v1351) = (v1324, v1324, splat(v49 as u32));
																										'l489: loop {
																											v1352 = any(&v1349);
																											if v1352 {
																												v1354 = iota(cx.lid0 % 32);
																												v1355 = (words8(v1354)[first(&v1349) & 31] as u32);
																												v1357 = ceq_r(v1354, splat(v1355 as u32));
																												v1358 = and_r(v1349, v1357);
																												v1359 = (words8(v1346)[first(&v1358) & 31] as u32);
																												v1360 = (words8(v1196)[first(&v1358) & 31] as u32);
																												v1361 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1358[0], v1358[1], v1358[2], v1358[3], v1358[4], v1358[5], v1358[6], v1358[7], v238, v1359, v1360, v545, v554);
																												v1362 = bsl_r(v1358, splat(v1361 as u32), v1351);
																												v1363 = bic_r(v1349, v1358);
																												(v1349, v1350, v1351) = (v1363, v1358, v1362);
																												continue 'l489;
																											} else {
																												v1365 = bsl_r(v1324, v1351, v1196);
																												(v1220, v1221, v1222, v1223) = (v1265, v1293, v1321, v1365);
																												break 'b462;
																											}
																										}
																									} else {
																										(v1220, v1221, v1222, v1223) = (v1265, v1293, v1321, v1196);
																										break 'b462;
																									}
																								} else {
																									(v1220, v1221, v1222, v1223) = (v1191, v1193, v1195, v1196);
																									break 'b462;
																								}
																							}
																							v1225 = ((v1178 as u64)).wrapping_mul(4u64);
																							v2097 = v1225.wrapping_shl(5u64 as u32);
																							{ let v = v1220; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2097 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1063, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2097 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1230 = ((v1178.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																							v2099 = v1230.wrapping_shl(5u64 as u32);
																							{ let v = v1221; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2099 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1063, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2099 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1235 = ((v1178.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																							v2101 = v1235.wrapping_shl(5u64 as u32);
																							{ let v = v1222; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2101 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1063, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2101 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1240 = ((v1178.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																							v2103 = v1240.wrapping_shl(5u64 as u32);
																							{ let v = v1223; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2103 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1063, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2103 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v1220, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1063);
																							prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v1221, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1063);
																							prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v1222, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1063);
																							prefetch_w(add64(splat64(v440 as u64), mul64(cat_w(v1223, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1063);
																							v1259 = bic_r(v1063, v430);
																							v1260 = any(&v1259);
																							if v1260 {
																								v1367 = v1171.wrapping_add(1u32);
																								if v1260 {
																									if ((v1367 < 8u32)) {
																										(v580, v581) = (v1259, v1367);
																										continue 'l170;
																									} else {
																										break 'b171;
																									}
																								} else {
																									break 'b171;
																								}
																							} else {
																								break 'b171;
																							}
																						} else {
																							break 'b171;
																						}
																					} else {
																						break 'b171;
																					}
																				} else {
																					break 'b171;
																				}
																			} else {
																				break 'b171;
																			}
																		} else {
																			break 'b171;
																		}
																	} else {
																		break 'b171;
																	}
																} else {
																	break 'b171;
																}
															} else {
																break 'b171;
															}
														} else {
															break 'b171;
														}
													}
												} else {
													break 'b171;
												}
											}
											'b207: {
												v589 = bic_r(v495, v430);
												v590 = any(&v589);
												if v590 {
													(v1375, v1376) = (v589, 0u32);
													'l206: loop {
														v1377 = fla((fp as u64).wrapping_add(35840), 4);
														v1379 = ((v1376 as u64)).wrapping_mul(4u64);
														v2105 = v1379.wrapping_shl(5u64 as u32);
														v1381 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2105 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v1386 = ld_u64(base_on(&v1375, 0u64.wrapping_add((v440 as u64))), ix_on(v1375, v1381), 24);
														v1387 = fla((fp as u64).wrapping_add(39936), 4);
														v2107 = v1379.wrapping_shl(5u64 as u32);
														v1388 = add64(v1387, splat64(v2107 as u64));
														{ let v = (lo::<8, 16>(v1386)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2107 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1375, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2107 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1391 = fla((fp as u64).wrapping_add(44032), 4);
														v2109 = v1379.wrapping_shl(5u64 as u32);
														v1392 = add64(v1391, splat64(v2109 as u64));
														{ let v = (lo::<8, 16>(shr64(v1386, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2109 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1375, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2109 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1396 = bic_r(v1375, v430);
														v1397 = any(&v1396);
														if v1397 {
															v1403 = v1376.wrapping_add(1u32);
															if v1397 {
																if ((v1403 < 32u32)) {
																	v1410 = ((v1403 as u64)).wrapping_mul(4u64);
																	v2111 = v1410.wrapping_shl(5u64 as u32);
																	v1412 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2111 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1417 = ld_u64((0u64.wrapping_add((v440 as u64))) as *const u8, ix_on(v1396, v1412), 24);
																	v2113 = v1410.wrapping_shl(5u64 as u32);
																	v1418 = add64(v1387, splat64(v2113 as u64));
																	{ let v = (lo::<8, 16>(v1417)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2113 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1396, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2113 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v2115 = v1410.wrapping_shl(5u64 as u32);
																	v1421 = add64(v1391, splat64(v2115 as u64));
																	{ let v = (lo::<8, 16>(shr64(v1417, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2115 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1396, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2115 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v1425 = bic_r(v1396, v430);
																	v1426 = any(&v1425);
																	if v1426 {
																		v1429 = v1403.wrapping_add(1u32);
																		if v1426 {
																			if ((v1429 < 32u32)) {
																				v1436 = ((v1429 as u64)).wrapping_mul(4u64);
																				v2117 = v1436.wrapping_shl(5u64 as u32);
																				v1438 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2117 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1443 = ld_u64((0u64.wrapping_add((v440 as u64))) as *const u8, ix_on(v1425, v1438), 24);
																				v2119 = v1436.wrapping_shl(5u64 as u32);
																				v1444 = add64(v1387, splat64(v2119 as u64));
																				{ let v = (lo::<8, 16>(v1443)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2119 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1425, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2119 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v2121 = v1436.wrapping_shl(5u64 as u32);
																				v1447 = add64(v1391, splat64(v2121 as u64));
																				{ let v = (lo::<8, 16>(shr64(v1443, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2121 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1425, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2121 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1451 = bic_r(v1425, v430);
																				v1452 = any(&v1451);
																				if v1452 {
																					v1455 = v1429.wrapping_add(1u32);
																					if v1452 {
																						if ((v1455 < 32u32)) {
																							v1462 = ((v1455 as u64)).wrapping_mul(4u64);
																							v2123 = v1462.wrapping_shl(5u64 as u32);
																							v1464 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2123 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1469 = ld_u64((0u64.wrapping_add((v440 as u64))) as *const u8, ix_on(v1451, v1464), 24);
																							v2125 = v1462.wrapping_shl(5u64 as u32);
																							v1470 = add64(v1387, splat64(v2125 as u64));
																							{ let v = (lo::<8, 16>(v1469)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2125 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1451, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2125 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v2127 = v1462.wrapping_shl(5u64 as u32);
																							v1473 = add64(v1391, splat64(v2127 as u64));
																							{ let v = (lo::<8, 16>(shr64(v1469, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1451, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2127 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1477 = bic_r(v1451, v430);
																							v1478 = any(&v1477);
																							if v1478 {
																								v1481 = v1455.wrapping_add(1u32);
																								if v1478 {
																									if ((v1481 < 32u32)) {
																										(v1375, v1376) = (v1477, v1481);
																										continue 'l206;
																									} else {
																										break 'b207;
																									}
																								} else {
																									break 'b207;
																								}
																							} else {
																								break 'b207;
																							}
																						} else {
																							break 'b207;
																						}
																					} else {
																						break 'b207;
																					}
																				} else {
																					break 'b207;
																				}
																			} else {
																				break 'b207;
																			}
																		} else {
																			break 'b207;
																		}
																	} else {
																		break 'b207;
																	}
																} else {
																	break 'b207;
																}
															} else {
																break 'b207;
															}
														} else {
															break 'b207;
														}
													}
												} else {
													break 'b207;
												}
											}
											v1399 = bic_r(v589, v430);
											v535 = v1399;
											break 'b88;
										} else {
											v535 = v495;
											break 'b88;
										}
									}
									v536 = any(&v535);
									if v536 {
										if ((0u32 < v71)) {
											(v1489, v1490) = (v535, 0u32);
											'l114: loop {
												'b144: {
													v1494 = (((base_on(&v1489, (v13.wrapping_add((((v1490 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v1495 = (v1494 & 255u32);
													v1496 = v1494.wrapping_shr(8u32 as u32);
													if ((v1495 == 1u32)) {
														'b134: {
															v1507 = any(&v1489);
															if v1507 {
																(v1515, v1516, v1517) = (v1489, 0u32, splat(0u32 as u32));
																'l133: loop {
																	v1518 = fla((fp as u64).wrapping_add(39936), 4);
																	v1520 = ((v1516 as u64)).wrapping_mul(4u64);
																	v2129 = v1520.wrapping_shl(5u64 as u32);
																	v1522 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2129 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1528 = bsl_r(v1515, orr_r(v1517, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1522, splat(65535u32 as u32)), splat(v1496 as u32)), splat(1)).0[r], vdupq_n_s32((((v1516 as u32) % 32) as i32))); r += 1; } R(_o) })), v1517);
																	v1529 = bic_r(v1515, v430);
																	v1530 = any(&v1529);
																	if v1530 {
																		v1537 = v1516.wrapping_add(1u32);
																		if v1530 {
																			if ((v1537 < 32u32)) {
																				v1544 = ((v1537 as u64)).wrapping_mul(4u64);
																				v2131 = v1544.wrapping_shl(5u64 as u32);
																				v1546 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1552 = bsl_r(v1529, orr_r(v1528, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1546, splat(65535u32 as u32)), splat(v1496 as u32)), splat(1)).0[r], vdupq_n_s32((((v1537 as u32) % 32) as i32))); r += 1; } R(_o) })), v1528);
																				if v1530 {
																					v1555 = v1537.wrapping_add(1u32);
																					if v1530 {
																						if ((v1555 < 32u32)) {
																							v1562 = ((v1555 as u64)).wrapping_mul(4u64);
																							v2133 = v1562.wrapping_shl(5u64 as u32);
																							v1564 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2133 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1570 = bsl_r(v1529, orr_r(v1552, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1564, splat(65535u32 as u32)), splat(v1496 as u32)), splat(1)).0[r], vdupq_n_s32((((v1555 as u32) % 32) as i32))); r += 1; } R(_o) })), v1528);
																							if v1530 {
																								v1573 = v1555.wrapping_add(1u32);
																								if v1530 {
																									if ((v1573 < 32u32)) {
																										v1580 = ((v1573 as u64)).wrapping_mul(4u64);
																										v2135 = v1580.wrapping_shl(5u64 as u32);
																										v1582 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2135 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																										v1588 = bsl_r(v1529, orr_r(v1570, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1582, splat(65535u32 as u32)), splat(v1496 as u32)), splat(1)).0[r], vdupq_n_s32((((v1573 as u32) % 32) as i32))); r += 1; } R(_o) })), v1528);
																										if v1530 {
																											v1591 = v1573.wrapping_add(1u32);
																											if v1530 {
																												if ((v1591 < 32u32)) {
																													(v1515, v1516, v1517) = (v1529, v1591, v1588);
																													continue 'l133;
																												} else {
																													v1532 = v1588;
																													break 'b134;
																												}
																											} else {
																												v1532 = v1588;
																												break 'b134;
																											}
																										} else {
																											v1532 = v1588;
																											break 'b134;
																										}
																									} else {
																										v1532 = v1570;
																										break 'b134;
																									}
																								} else {
																									v1532 = v1570;
																									break 'b134;
																								}
																							} else {
																								v1532 = v1570;
																								break 'b134;
																							}
																						} else {
																							v1532 = v1552;
																							break 'b134;
																						}
																					} else {
																						v1532 = v1552;
																						break 'b134;
																					}
																				} else {
																					v1532 = v1552;
																					break 'b134;
																				}
																			} else {
																				v1532 = v1528;
																				break 'b134;
																			}
																		} else {
																			v1532 = v1528;
																			break 'b134;
																		}
																	} else {
																		v1532 = v1528;
																		break 'b134;
																	}
																}
															} else {
																v1532 = splat(0u32 as u32);
																break 'b134;
															}
														}
														v1533 = bic_r(v1489, v430);
														(v1511, v1512) = (v1533, v1532);
														break 'b144;
													} else {
														if ((v1495 == 2u32)) {
															'b146: {
																v1599 = any(&v1489);
																if v1599 {
																	(v1603, v1604, v1605) = (v1489, 0u32, splat(0u32 as u32));
																	'l145: loop {
																		v1606 = fla((fp as u64).wrapping_add(39936), 4);
																		v1608 = ((v1604 as u64)).wrapping_mul(4u64);
																		v2137 = v1608.wrapping_shl(5u64 as u32);
																		v1610 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2137 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v1616 = bsl_r(v1603, orr_r(v1605, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1610.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1496 as u32)), splat(1)).0[r], vdupq_n_s32((((v1604 as u32) % 32) as i32))); r += 1; } R(_o) })), v1605);
																		v1617 = bic_r(v1603, v430);
																		v1618 = any(&v1617);
																		if v1618 {
																			v1625 = v1604.wrapping_add(1u32);
																			if v1618 {
																				if ((v1625 < 32u32)) {
																					v1632 = ((v1625 as u64)).wrapping_mul(4u64);
																					v2139 = v1632.wrapping_shl(5u64 as u32);
																					v1634 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2139 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																					v1640 = bsl_r(v1617, orr_r(v1616, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1634.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1496 as u32)), splat(1)).0[r], vdupq_n_s32((((v1625 as u32) % 32) as i32))); r += 1; } R(_o) })), v1616);
																					if v1618 {
																						v1643 = v1625.wrapping_add(1u32);
																						if v1618 {
																							if ((v1643 < 32u32)) {
																								v1650 = ((v1643 as u64)).wrapping_mul(4u64);
																								v2141 = v1650.wrapping_shl(5u64 as u32);
																								v1652 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2141 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1658 = bsl_r(v1617, orr_r(v1640, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1652.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1496 as u32)), splat(1)).0[r], vdupq_n_s32((((v1643 as u32) % 32) as i32))); r += 1; } R(_o) })), v1616);
																								if v1618 {
																									v1661 = v1643.wrapping_add(1u32);
																									if v1618 {
																										if ((v1661 < 32u32)) {
																											v1668 = ((v1661 as u64)).wrapping_mul(4u64);
																											v2143 = v1668.wrapping_shl(5u64 as u32);
																											v1670 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2143 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																											v1676 = bsl_r(v1617, orr_r(v1658, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1670.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1496 as u32)), splat(1)).0[r], vdupq_n_s32((((v1661 as u32) % 32) as i32))); r += 1; } R(_o) })), v1616);
																											if v1618 {
																												v1679 = v1661.wrapping_add(1u32);
																												if v1618 {
																													if ((v1679 < 32u32)) {
																														(v1603, v1604, v1605) = (v1617, v1679, v1676);
																														continue 'l145;
																													} else {
																														v1620 = v1676;
																														break 'b146;
																													}
																												} else {
																													v1620 = v1676;
																													break 'b146;
																												}
																											} else {
																												v1620 = v1676;
																												break 'b146;
																											}
																										} else {
																											v1620 = v1658;
																											break 'b146;
																										}
																									} else {
																										v1620 = v1658;
																										break 'b146;
																									}
																								} else {
																									v1620 = v1658;
																									break 'b146;
																								}
																							} else {
																								v1620 = v1640;
																								break 'b146;
																							}
																						} else {
																							v1620 = v1640;
																							break 'b146;
																						}
																					} else {
																						v1620 = v1640;
																						break 'b146;
																					}
																				} else {
																					v1620 = v1616;
																					break 'b146;
																				}
																			} else {
																				v1620 = v1616;
																				break 'b146;
																			}
																		} else {
																			v1620 = v1616;
																			break 'b146;
																		}
																	}
																} else {
																	v1620 = splat(0u32 as u32);
																	break 'b146;
																}
															}
															v1621 = bic_r(v1489, v430);
															(v1511, v1512) = (v1621, v1620);
															break 'b144;
														} else {
															if ((v1495 == 3u32)) {
																'b162: {
																	v1687 = (v1496 & 255u32);
																	v1688 = v1496.wrapping_shr(8u32 as u32);
																	v1689 = any(&v1489);
																	if v1689 {
																		(v1693, v1694, v1695) = (v1489, 0u32, splat(0u32 as u32));
																		'l161: loop {
																			v1696 = fla((fp as u64).wrapping_add(44032), 4);
																			v1698 = ((v1694 as u64)).wrapping_mul(4u64);
																			v2145 = v1698.wrapping_shl(5u64 as u32);
																			v1700 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2145 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			v1701 = and_r(v1700, splat(255u32 as u32));
																			v1703 = ceq_r(and_r(v1701, splat(v1687 as u32)), splat(v1687 as u32));
																			v1710 = bsl_r(v1693, orr_r(v1695, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1703, ceq_r(and_r(v1701, splat(v1688 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1694 as u32) % 32) as i32))); r += 1; } R(_o) })), v1695);
																			v1711 = bic_r(v1693, v430);
																			v1712 = any(&v1711);
																			if v1712 {
																				v1719 = v1694.wrapping_add(1u32);
																				if v1712 {
																					if ((v1719 < 32u32)) {
																						v1726 = ((v1719 as u64)).wrapping_mul(4u64);
																						v2147 = v1726.wrapping_shl(5u64 as u32);
																						v1728 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2147 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v1729 = and_r(v1728, splat(255u32 as u32));
																						v1731 = ceq_r(and_r(v1729, splat(v1687 as u32)), splat(v1687 as u32));
																						v1738 = bsl_r(v1711, orr_r(v1710, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1731, ceq_r(and_r(v1729, splat(v1688 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1719 as u32) % 32) as i32))); r += 1; } R(_o) })), v1710);
																						if v1712 {
																							v1741 = v1719.wrapping_add(1u32);
																							if v1712 {
																								if ((v1741 < 32u32)) {
																									v1748 = ((v1741 as u64)).wrapping_mul(4u64);
																									v2149 = v1748.wrapping_shl(5u64 as u32);
																									v1750 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2149 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v1751 = and_r(v1750, splat(255u32 as u32));
																									v1753 = ceq_r(and_r(v1751, splat(v1687 as u32)), splat(v1687 as u32));
																									v1760 = bsl_r(v1711, orr_r(v1738, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1753, ceq_r(and_r(v1751, splat(v1688 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1741 as u32) % 32) as i32))); r += 1; } R(_o) })), v1710);
																									if v1712 {
																										v1763 = v1741.wrapping_add(1u32);
																										if v1712 {
																											if ((v1763 < 32u32)) {
																												v1770 = ((v1763 as u64)).wrapping_mul(4u64);
																												v2151 = v1770.wrapping_shl(5u64 as u32);
																												v1772 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2151 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																												v1773 = and_r(v1772, splat(255u32 as u32));
																												v1775 = ceq_r(and_r(v1773, splat(v1687 as u32)), splat(v1687 as u32));
																												v1782 = bsl_r(v1711, orr_r(v1760, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1775, ceq_r(and_r(v1773, splat(v1688 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1763 as u32) % 32) as i32))); r += 1; } R(_o) })), v1710);
																												if v1712 {
																													v1785 = v1763.wrapping_add(1u32);
																													if v1712 {
																														if ((v1785 < 32u32)) {
																															(v1693, v1694, v1695) = (v1711, v1785, v1782);
																															continue 'l161;
																														} else {
																															v1714 = v1782;
																															break 'b162;
																														}
																													} else {
																														v1714 = v1782;
																														break 'b162;
																													}
																												} else {
																													v1714 = v1782;
																													break 'b162;
																												}
																											} else {
																												v1714 = v1760;
																												break 'b162;
																											}
																										} else {
																											v1714 = v1760;
																											break 'b162;
																										}
																									} else {
																										v1714 = v1760;
																										break 'b162;
																									}
																								} else {
																									v1714 = v1738;
																									break 'b162;
																								}
																							} else {
																								v1714 = v1738;
																								break 'b162;
																							}
																						} else {
																							v1714 = v1738;
																							break 'b162;
																						}
																					} else {
																						v1714 = v1710;
																						break 'b162;
																					}
																				} else {
																					v1714 = v1710;
																					break 'b162;
																				}
																			} else {
																				v1714 = v1710;
																				break 'b162;
																			}
																		}
																	} else {
																		v1714 = splat(0u32 as u32);
																		break 'b162;
																	}
																}
																v1715 = bic_r(v1489, v430);
																(v1511, v1512) = (v1715, v1714);
																break 'b144;
															} else {
																if ((v1495 == 18u32)) {
																	'b180: {
																		v1793 = any(&v1489);
																		if v1793 {
																			(v1797, v1798, v1799) = (v1489, 0u32, splat(0u32 as u32));
																			'l179: loop {
																				v1801 = { let c0: R<8> = add_r(v426, splat(v1798 as u32)); b2_tape_next(cx, fp.wrapping_add(51712), v1797[0], v1797[1], v1797[2], v1797[3], v1797[4], v1797[5], v1797[6], v1797[7], v238, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																				v1806 = bsl_r(v1797, orr_r(v1799, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cne_r(v1801, splat(4294967295u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1798 as u32) % 32) as i32))); r += 1; } R(_o) })), v1799);
																				v1807 = bic_r(v1797, v430);
																				v1808 = any(&v1807);
																				if v1808 {
																					v1815 = v1798.wrapping_add(1u32);
																					if v1808 {
																						if ((v1815 < 32u32)) {
																							(v1797, v1798, v1799) = (v1807, v1815, v1806);
																							continue 'l179;
																						} else {
																							v1810 = v1806;
																							break 'b180;
																						}
																					} else {
																						v1810 = v1806;
																						break 'b180;
																					}
																				} else {
																					v1810 = v1806;
																					break 'b180;
																				}
																			}
																		} else {
																			v1810 = splat(0u32 as u32);
																			break 'b180;
																		}
																	}
																	v1811 = bic_r(v1489, v430);
																	(v1511, v1512) = (v1811, v1810);
																	break 'b144;
																} else {
																	if ((v1495 == 19u32)) {
																		'b200: {
																			v1823 = any(&v1489);
																			if v1823 {
																				(v1827, v1828, v1829) = (v1489, 0u32, splat(0u32 as u32));
																				'l199: loop {
																					v1831 = { let c0: R<8> = add_r(v426, splat(v1828 as u32)); b3_tape_size(cx, fp.wrapping_add(51712), v1827[0], v1827[1], v1827[2], v1827[3], v1827[4], v1827[5], v1827[6], v1827[7], v238, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																					v1836 = bsl_r(v1827, orr_r(v1829, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cgt_r(v1831, splat(1u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1828 as u32) % 32) as i32))); r += 1; } R(_o) })), v1829);
																					v1837 = bic_r(v1827, v430);
																					v1838 = any(&v1837);
																					if v1838 {
																						v1845 = v1828.wrapping_add(1u32);
																						if v1838 {
																							if ((v1845 < 32u32)) {
																								(v1827, v1828, v1829) = (v1837, v1845, v1836);
																								continue 'l199;
																							} else {
																								v1840 = v1836;
																								break 'b200;
																							}
																						} else {
																							v1840 = v1836;
																							break 'b200;
																						}
																					} else {
																						v1840 = v1836;
																						break 'b200;
																					}
																				}
																			} else {
																				v1840 = splat(0u32 as u32);
																				break 'b200;
																			}
																		}
																		v1841 = bic_r(v1489, v430);
																		(v1511, v1512) = (v1841, v1840);
																		break 'b144;
																	} else {
																		if ((v1495 == 21u32)) {
																			'b221: {
																				v1853 = any(&v1489);
																				if v1853 {
																					(v1857, v1858, v1859) = (v1489, 0u32, splat(0u32 as u32));
																					'l220: loop {
																						v1860 = add_r(v426, splat(v1858 as u32));
																						v1861 = b4_tape_end_of(cx, fp.wrapping_add(51712), v1857[0], v1857[1], v1857[2], v1857[3], v1857[4], v1857[5], v1857[6], v1857[7], v238, v1860[0], v1860[1], v1860[2], v1860[3], v1860[4], v1860[5], v1860[6], v1860[7]);
																						v1862 = b5_tape_first_child(cx, fp.wrapping_add(51712), v1857[0], v1857[1], v1857[2], v1857[3], v1857[4], v1857[5], v1857[6], v1857[7], v238, v1860[0], v1860[1], v1860[2], v1860[3], v1860[4], v1860[5], v1860[6], v1860[7]);
																						(v1869, v1870, v1871, v1872) = (v1857, v1862, splat(if false { u32::MAX } else { 0 }), v30);
																						'l242: loop {
																							'b279: {
																								v1873 = any(&v1869);
																								if v1873 {
																									v1884 = cne_r(v1870, splat(4294967295u32 as u32));
																									v1885 = and_r(v1869, v1884);
																									v1886 = any(&v1885);
																									if v1886 {
																										v1889 = b6_tape_flags(cx, fp.wrapping_add(51712), v1885[0], v1885[1], v1885[2], v1885[3], v1885[4], v1885[5], v1885[6], v1885[7], v238, v1870[0], v1870[1], v1870[2], v1870[3], v1870[4], v1870[5], v1870[6], v1870[7]);
																										v1892 = cne_r(and_r(v1889, splat(1u32 as u32)), splat(0u32 as u32));
																										v1893 = and_r(v1885, v1892);
																										v1894 = bsl_r(v1893, splat(if true { u32::MAX } else { 0 }), v1871);
																										v1895 = orr_r(v1872, v1893);
																										v1896 = bic_r(v1885, v1895);
																										v1897 = bic_r(v1896, v430);
																										v1898 = any(&v1897);
																										if v1898 {
																											v1901 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1897[0], v1897[1], v1897[2], v1897[3], v1897[4], v1897[5], v1897[6], v1897[7], v238, v1870[0], v1870[1], v1870[2], v1870[3], v1870[4], v1870[5], v1870[6], v1870[7], v1861[0], v1861[1], v1861[2], v1861[3], v1861[4], v1861[5], v1861[6], v1861[7]);
																											(v1869, v1870, v1871, v1872) = (v1897, v1901, v1894, v1895);
																											continue 'l242;
																										} else {
																											v1875 = v1894;
																											break 'b279;
																										}
																									} else {
																										v1875 = v1871;
																										break 'b279;
																									}
																								} else {
																									v1875 = v1871;
																									break 'b279;
																								}
																							}
																							v1876 = bic_r(v1857, v430);
																							v1880 = bsl_r(v1876, orr_r(v1859, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1875, splat(1)).0[r], vdupq_n_s32((((v1858 as u32) % 32) as i32))); r += 1; } R(_o) })), v1859);
																							v1881 = any(&v1876);
																							if v1881 {
																								v1904 = v1858.wrapping_add(1u32);
																								if v1881 {
																									if ((v1904 < 32u32)) {
																										(v1857, v1858, v1859) = (v1876, v1904, v1880);
																										continue 'l220;
																									} else {
																										v1864 = v1880;
																										break 'b221;
																									}
																								} else {
																									v1864 = v1880;
																									break 'b221;
																								}
																							} else {
																								v1864 = v1880;
																								break 'b221;
																							}
																						}
																					}
																				} else {
																					v1864 = splat(0u32 as u32);
																					break 'b221;
																				}
																			}
																			v1865 = bic_r(v1489, v430);
																			(v1511, v1512) = (v1865, v1864);
																			break 'b144;
																		} else {
																			if ((v1495 == 22u32)) {
																				'b244: {
																					v1912 = any(&v1489);
																					if v1912 {
																						(v1916, v1917, v1918) = (v1489, 0u32, splat(0u32 as u32));
																						'l243: loop {
																							v1919 = add_r(v426, splat(v1917 as u32));
																							v1920 = b8_tape_siblings_end(cx, fp.wrapping_add(51712), v1916[0], v1916[1], v1916[2], v1916[3], v1916[4], v1916[5], v1916[6], v1916[7], v238, v1919[0], v1919[1], v1919[2], v1919[3], v1919[4], v1919[5], v1919[6], v1919[7]);
																							v1921 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1916[0], v1916[1], v1916[2], v1916[3], v1916[4], v1916[5], v1916[6], v1916[7], v238, v1919[0], v1919[1], v1919[2], v1919[3], v1919[4], v1919[5], v1919[6], v1919[7], v1920[0], v1920[1], v1920[2], v1920[3], v1920[4], v1920[5], v1920[6], v1920[7]);
																							(v1928, v1929, v1930, v1931) = (v1916, v1921, splat(if false { u32::MAX } else { 0 }), v30);
																							'l262: loop {
																								'b304: {
																									v1932 = any(&v1928);
																									if v1932 {
																										v1943 = cne_r(v1929, splat(4294967295u32 as u32));
																										v1944 = and_r(v1928, v1943);
																										v1945 = any(&v1944);
																										if v1945 {
																											v1948 = b6_tape_flags(cx, fp.wrapping_add(51712), v1944[0], v1944[1], v1944[2], v1944[3], v1944[4], v1944[5], v1944[6], v1944[7], v238, v1929[0], v1929[1], v1929[2], v1929[3], v1929[4], v1929[5], v1929[6], v1929[7]);
																											v1951 = cne_r(and_r(v1948, splat(1u32 as u32)), splat(0u32 as u32));
																											v1952 = and_r(v1944, v1951);
																											v1953 = bsl_r(v1952, splat(if true { u32::MAX } else { 0 }), v1930);
																											v1954 = orr_r(v1931, v1952);
																											v1955 = bic_r(v1944, v1954);
																											v1956 = bic_r(v1955, v430);
																											v1957 = any(&v1956);
																											if v1957 {
																												v1960 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1956[0], v1956[1], v1956[2], v1956[3], v1956[4], v1956[5], v1956[6], v1956[7], v238, v1929[0], v1929[1], v1929[2], v1929[3], v1929[4], v1929[5], v1929[6], v1929[7], v1920[0], v1920[1], v1920[2], v1920[3], v1920[4], v1920[5], v1920[6], v1920[7]);
																												(v1928, v1929, v1930, v1931) = (v1956, v1960, v1953, v1954);
																												continue 'l262;
																											} else {
																												v1934 = v1953;
																												break 'b304;
																											}
																										} else {
																											v1934 = v1930;
																											break 'b304;
																										}
																									} else {
																										v1934 = v1930;
																										break 'b304;
																									}
																								}
																								v1935 = bic_r(v1916, v430);
																								v1939 = bsl_r(v1935, orr_r(v1918, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1934, splat(1)).0[r], vdupq_n_s32((((v1917 as u32) % 32) as i32))); r += 1; } R(_o) })), v1918);
																								v1940 = any(&v1935);
																								if v1940 {
																									v1963 = v1917.wrapping_add(1u32);
																									if v1940 {
																										if ((v1963 < 32u32)) {
																											(v1916, v1917, v1918) = (v1935, v1963, v1939);
																											continue 'l243;
																										} else {
																											v1923 = v1939;
																											break 'b244;
																										}
																									} else {
																										v1923 = v1939;
																										break 'b244;
																									}
																								} else {
																									v1923 = v1939;
																									break 'b244;
																								}
																							}
																						}
																					} else {
																						v1923 = splat(0u32 as u32);
																						break 'b244;
																					}
																				}
																				v1924 = bic_r(v1489, v430);
																				(v1511, v1512) = (v1924, v1923);
																				break 'b144;
																			} else {
																				'b246: {
																					v1914 = any(&v1489);
																					if v1914 {
																						(v1971, v1972, v1973) = (v1489, 0u32, splat(0u32 as u32));
																						'l245: loop {
																							'b283: {
																								v1974 = fla((fp as u64).wrapping_add(44032), 4);
																								v1976 = ((v1972 as u64)).wrapping_mul(4u64);
																								v2153 = v1976.wrapping_shl(5u64 as u32);
																								v1978 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2153 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1980 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1978.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1982 = cne_r(v1980, splat(0u32 as u32));
																								v1983 = and_r(v1971, v1982);
																								v1984 = any(&v1983);
																								if v1984 {
																									v1991 = fla((fp as u64).wrapping_add(35840), 4);
																									v2155 = v1976.wrapping_shl(5u64 as u32);
																									v1993 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2155 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v1996 = add64(splat64(v440 as u64), mul64(cat_w(v1993, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
																									(v2003, v2004, v2005, v2006) = (v1983, 0u32, splat(if false { u32::MAX } else { 0 }), v30);
																									'l282: loop {
																										'b329: {
																											v2007 = any(&v2003);
																											if v2007 {
																												v2017 = clt_r(splat(v2004 as u32), v1980);
																												v2018 = and_r(v2003, v2017);
																												v2019 = any(&v2018);
																												if v2019 {
																													v2022 = add64(v1996, splat64(8u64 as u64));
																													v2024 = ((v2004 as u64)).wrapping_mul(2u64);
																													v2026 = ld_u16((0u64.wrapping_add((v440 as u64)).wrapping_add(8u64).wrapping_add((v2024 as u64))) as *const u8, ix_on(v2018, v1993), 24);
																													v2027 = v2026;
																													v2029 = ceq_r(v2027, splat(v1496 as u32));
																													v2030 = and_r(v2018, v2029);
																													v2031 = bsl_r(v2030, splat(if true { u32::MAX } else { 0 }), v2005);
																													v2032 = orr_r(v2006, v2030);
																													v2033 = bic_r(v2018, v2032);
																													v2034 = bic_r(v2033, v430);
																													v2036 = cgt_r(v2027, splat(v1496 as u32));
																													v2037 = and_r(v2034, v2036);
																													v2038 = orr_r(v2032, v2037);
																													v2039 = bic_r(v2018, v2038);
																													v2040 = bic_r(v2039, v430);
																													v2041 = any(&v2040);
																													if v2041 {
																														v2044 = v2004.wrapping_add(1u32);
																														(v2003, v2004, v2005, v2006) = (v2040, v2044, v2031, v2038);
																														continue 'l282;
																													} else {
																														v2009 = v2031;
																														break 'b329;
																													}
																												} else {
																													v2009 = v2005;
																													break 'b329;
																												}
																											} else {
																												v2009 = v2005;
																												break 'b329;
																											}
																										}
																										v2010 = bic_r(v1983, v430);
																										v2014 = bsl_r(v2010, orr_r(v1973, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v2009, splat(1)).0[r], vdupq_n_s32((((v1972 as u32) % 32) as i32))); r += 1; } R(_o) })), v1973);
																										v1999 = v2014;
																										break 'b283;
																									}
																								} else {
																									v1999 = v1973;
																									break 'b283;
																								}
																							}
																							v2000 = bic_r(v1971, v430);
																							v2001 = any(&v2000);
																							if v2001 {
																								v2047 = v1972.wrapping_add(1u32);
																								if v2001 {
																									if ((v2047 < 32u32)) {
																										(v1971, v1972, v1973) = (v2000, v2047, v1999);
																										continue 'l245;
																									} else {
																										v1986 = v1999;
																										break 'b246;
																									}
																								} else {
																									v1986 = v1999;
																									break 'b246;
																								}
																							} else {
																								v1986 = v1999;
																								break 'b246;
																							}
																						}
																					} else {
																						v1986 = splat(0u32 as u32);
																						break 'b246;
																					}
																				}
																				v1987 = bic_r(v1489, v430);
																				(v1511, v1512) = (v1987, v1986);
																				break 'b144;
																			}
																		}
																	}
																}
															}
														}
													}
												}
												'b174: {
													v1513 = any(&v1511);
													if v1513 {
														v2056 = v1490.wrapping_mul(v73).wrapping_add(v249);
														stj_u32(v1511, v1512, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((v2056 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_sub((v249 as u64)))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
														break 'b174;
													} else {
														break 'b174;
													}
												}
												v1504 = bic_r(v1489, v430);
												v1505 = any(&v1504);
												if v1505 {
													v2064 = v1490.wrapping_add(1u32);
													if v1505 {
														if ((v2064 < v71)) {
															(v1489, v1490) = (v1504, v2064);
															continue 'l114;
														} else {
															return;
														}
													} else {
														return;
													}
												} else {
													return;
												}
											}
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				} else {
					return;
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
pub unsafe fn label_leaves_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 132608);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		fill(fp, argv, &[(0, 0, 8, true, true), (9, 4352, 8, true, true)]);
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
