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
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u32;
	let mut v72: u64;
	let mut v76: R<8>;
	let mut v77: u64;
	let mut v78: bool;
	let mut v82: u64;
	let mut v113: u64;
	let mut v115: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v126: u64;
	let mut v130: R<8>;
	let mut v131: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v284: u32;
	let mut v132: bool;
	let mut v134: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v299: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u32;
	let mut v150: u64;
	let mut v154: R<8>;
	let mut v155: u64;
	let mut v156: bool;
	let mut v158: u64;
	let mut v161: u64;
	let mut v163: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: u64;
	let mut v178: R<8>;
	let mut v179: u64;
	let mut v180: bool;
	let mut v182: u64;
	let mut v185: u64;
	let mut v187: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v195: u32;
	let mut v198: u64;
	let mut v202: R<8>;
	let mut v203: u64;
	let mut v204: bool;
	let mut v206: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v216: u64;
	let mut v217: u64;
	let mut v219: u32;
	let mut v222: u64;
	let mut v226: R<8>;
	let mut v227: u64;
	let mut v228: bool;
	let mut v230: u64;
	let mut v233: u64;
	let mut v235: u32;
	let mut v240: u64;
	let mut v241: u64;
	let mut v243: u32;
	let mut v246: u64;
	let mut v250: R<8>;
	let mut v251: u64;
	let mut v252: bool;
	let mut v254: u64;
	let mut v257: u64;
	let mut v259: u32;
	let mut v264: u64;
	let mut v265: u64;
	let mut v267: u32;
	let mut v270: u64;
	let mut v274: R<8>;
	let mut v275: u64;
	let mut v276: u64;
	let mut v278: u64;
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
						v53 = (fp as u64).wrapping_add(8704);
						v54 = (fp as u64).wrapping_add(20224);
						core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 136);
						v56 = (fp as u64).wrapping_add(35072);
						core::ptr::copy((v51 as u64) as *const u8, (v56 as u64) as *mut u8, 136);
						v58 = (fp as u64).wrapping_add(35196);
						v59 = (((v58 as u64)) as *const u32).read_unaligned();
						v60 = a4.wrapping_add(64u64);
						v61 = (((v60 as u64)) as *const u64).read_unaligned();
						v63 = (((v61.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v63 == v59)) {
							v67 = (((a4 as u64)) as *const u64).read_unaligned();
							v68 = (((v60 as u64)) as *const u64).read_unaligned();
							v70 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v72 = v67.wrapping_sub(((v70 as u64)));
							(v76, v77) = (v17, v72);
							break 'b8;
						} else {
							if ((v63 == 0u32)) {
								v82 = 0u64;
								break 'b13;
							} else {
								(v76, v77) = (v44, v23);
								break 'b8;
							}
						}
					}
					v78 = any(&v76);
					if v78 {
						'b18: {
							v113 = (((v60 as u64)) as *const u64).read_unaligned();
							v115 = (((v113.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v115 == v59)) {
								v120 = (((a4.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v121 = (((v60 as u64)) as *const u64).read_unaligned();
								v123 = (((v121.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v126 = if any(&v76) { v120.wrapping_sub(((v123 as u64))) } else { v77 };
								(v130, v131) = (v17, v126);
								break 'b18;
							} else {
								if ((v115 == 0u32)) {
									v134 = if any(&v76) { 0u64 } else { v77 };
									v82 = v134;
									break 'b13;
								} else {
									(v130, v131) = (v76, v77);
									break 'b18;
								}
							}
						}
						v132 = any(&v130);
						if v132 {
							'b30: {
								v137 = (((v60 as u64)) as *const u64).read_unaligned();
								v139 = (((v137.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v139 == v59)) {
									v144 = (((a4.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v145 = (((v60 as u64)) as *const u64).read_unaligned();
									v147 = (((v145.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v150 = if any(&v130) { v144.wrapping_sub(((v147 as u64))) } else { v131 };
									(v154, v155) = (v17, v150);
									break 'b30;
								} else {
									if ((v139 == 0u32)) {
										v158 = if any(&v130) { 0u64 } else { v131 };
										v82 = v158;
										break 'b13;
									} else {
										(v154, v155) = (v130, v131);
										break 'b30;
									}
								}
							}
							v156 = any(&v154);
							if v156 {
								'b37: {
									v161 = (((v60 as u64)) as *const u64).read_unaligned();
									v163 = (((v161.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v163 == v59)) {
										v168 = (((a4.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v169 = (((v60 as u64)) as *const u64).read_unaligned();
										v171 = (((v169.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v174 = if any(&v154) { v168.wrapping_sub(((v171 as u64))) } else { v155 };
										(v178, v179) = (v17, v174);
										break 'b37;
									} else {
										if ((v163 == 0u32)) {
											v182 = if any(&v154) { 0u64 } else { v155 };
											v82 = v182;
											break 'b13;
										} else {
											(v178, v179) = (v154, v155);
											break 'b37;
										}
									}
								}
								v180 = any(&v178);
								if v180 {
									'b44: {
										v185 = (((v60 as u64)) as *const u64).read_unaligned();
										v187 = (((v185.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v187 == v59)) {
											v192 = (((a4.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v193 = (((v60 as u64)) as *const u64).read_unaligned();
											v195 = (((v193.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v198 = if any(&v178) { v192.wrapping_sub(((v195 as u64))) } else { v179 };
											(v202, v203) = (v17, v198);
											break 'b44;
										} else {
											if ((v187 == 0u32)) {
												v206 = if any(&v178) { 0u64 } else { v179 };
												v82 = v206;
												break 'b13;
											} else {
												(v202, v203) = (v178, v179);
												break 'b44;
											}
										}
									}
									v204 = any(&v202);
									if v204 {
										'b51: {
											v209 = (((v60 as u64)) as *const u64).read_unaligned();
											v211 = (((v209.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v211 == v59)) {
												v216 = (((a4.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v217 = (((v60 as u64)) as *const u64).read_unaligned();
												v219 = (((v217.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v222 = if any(&v202) { v216.wrapping_sub(((v219 as u64))) } else { v203 };
												(v226, v227) = (v17, v222);
												break 'b51;
											} else {
												if ((v211 == 0u32)) {
													v230 = if any(&v202) { 0u64 } else { v203 };
													v82 = v230;
													break 'b13;
												} else {
													(v226, v227) = (v202, v203);
													break 'b51;
												}
											}
										}
										v228 = any(&v226);
										if v228 {
											'b58: {
												v233 = (((v60 as u64)) as *const u64).read_unaligned();
												v235 = (((v233.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v235 == v59)) {
													v240 = (((a4.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v241 = (((v60 as u64)) as *const u64).read_unaligned();
													v243 = (((v241.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v246 = if any(&v226) { v240.wrapping_sub(((v243 as u64))) } else { v227 };
													(v250, v251) = (v17, v246);
													break 'b58;
												} else {
													if ((v235 == 0u32)) {
														v254 = if any(&v226) { 0u64 } else { v227 };
														v82 = v254;
														break 'b13;
													} else {
														(v250, v251) = (v226, v227);
														break 'b58;
													}
												}
											}
											v252 = any(&v250);
											if v252 {
												'b65: {
													v257 = (((v60 as u64)) as *const u64).read_unaligned();
													v259 = (((v257.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v259 == v59)) {
														v264 = (((a4.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v265 = (((v60 as u64)) as *const u64).read_unaligned();
														v267 = (((v265.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v270 = if any(&v250) { v264.wrapping_sub(((v267 as u64))) } else { v251 };
														(v274, v275) = (v17, v270);
														break 'b65;
													} else {
														if ((v259 == 0u32)) {
															v278 = if any(&v250) { 0u64 } else { v251 };
															v82 = v278;
															break 'b13;
														} else {
															(v274, v275) = (v250, v251);
															break 'b65;
														}
													}
												}
												v276 = if any(&v274) { 0u64 } else { v275 };
												v82 = v276;
												break 'b13;
											} else {
												v82 = v251;
												break 'b13;
											}
										} else {
											v82 = v227;
											break 'b13;
										}
									} else {
										v82 = v203;
										break 'b13;
									}
								} else {
									v82 = v179;
									break 'b13;
								}
							} else {
								v82 = v155;
								break 'b13;
							}
						} else {
							v82 = v131;
							break 'b13;
						}
					} else {
						v82 = v77;
						break 'b13;
					}
				}
				v83 = (((v56 as u64)) as *const u32).read_unaligned();
				v86 = if any(&v44) { v82.wrapping_add(((v83 as u64))) } else { v37 };
				v88 = (((a4.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v89 = if any(&v44) { v88 } else { v38 };
				v90 = (fp as u64).wrapping_add(24576);
				v91 = v90.wrapping_add(16u64);
				core::ptr::copy((v54 as u64) as *const u8, (v91 as u64) as *mut u8, 136);
				v93 = (fp as u64).wrapping_add(29696);
				v94 = v93.wrapping_add(16u64);
				core::ptr::copy((v54 as u64) as *const u8, (v94 as u64) as *mut u8, 136);
				(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v86);
				(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v89);
				v100 = (fp as u64).wrapping_add(13568);
				core::ptr::copy((v93 as u64) as *const u8, (v100 as u64) as *mut u8, 152);
				core::ptr::copy((v93 as u64) as *const u8, (v53 as u64) as *mut u8, 152);
				v104 = (((v100.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v105 = if any(&v44) { v104 } else { v39 };
				v106 = (fp as u64).wrapping_add(4360);
				v107 = (((v106 as u64)) as *const u32).read_unaligned();
				v108 = v107.checked_div(32u32).unwrap_or(0);
				v110 = v108.wrapping_add(2u32.wrapping_mul(a5));
				if ((a6 >= v110)) {
					v281 = a6.wrapping_sub(v110);
					v282 = (fp as u64).wrapping_add(4356);
					v283 = (((v282 as u64)) as *const u32).read_unaligned();
					v284 = v281.wrapping_mul(32u32);
					if ((v284 < v283)) {
						'b29: {
							v288 = (fp as u64).wrapping_add(4436);
							v289 = (((v288 as u64)) as *const u32).read_unaligned();
							v292 = v105.wrapping_add(((((v289 as i32)) as u64)));
							v293 = v283.wrapping_sub(v284);
							if ((32u32 < v293)) {
								v299 = 32u32;
								break 'b29;
							} else {
								v299 = v293;
								break 'b29;
							}
						}
						b13_label_leaves_tail(cx, fp.wrapping_add(19968), v44[0], v44[1], v44[2], v44[3], v44[4], v44[5], v44[6], v44[7], v53, v292, v110, v281, v284, v299);
						(v35, v36, v37, v38, v39) = (v44, true, v86, v89, v105);
						continue 'l1;
					} else {
						(v35, v36, v37, v38, v39) = (v44, true, v86, v89, v105);
						continue 'l1;
					}
				} else {
					(v35, v36, v37, v38, v39) = (v44, true, v86, v89, v105);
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
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: u64;
	let mut v201: u32;
	let mut v206: bool;
	let mut v219: u64;
	let mut v220: u64;
	let mut v222: u32;
	let mut v224: u64;
	let mut v228: R<8>;
	let mut v229: u64;
	let mut v208: R<8>;
	let mut v209: u32;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: u32;
	let mut v214: u32;
	let mut v216: R<8>;
	let mut v230: bool;
	let mut v234: u64;
	let mut v264: u64;
	let mut v266: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v243: u64;
	let mut v244: u64;
	let mut v250: u64;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u32;
	let mut v257: u32;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v271: u64;
	let mut v272: u64;
	let mut v274: u32;
	let mut v277: u64;
	let mut v281: R<8>;
	let mut v282: u64;
	let mut v432: R<8>;
	let mut v433: u64;
	let mut v434: u32;
	let mut v435: R<8>;
	let mut v437: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: bool;
	let mut v283: bool;
	let mut v285: u64;
	let mut v444: u64;
	let mut v445: u64;
	let mut v446: u32;
	let mut v449: u64;
	let mut v452: R<8>;
	let mut v453: R<8>;
	let mut v454: R<8>;
	let mut v455: bool;
	let mut v288: u64;
	let mut v290: u32;
	let mut v458: u32;
	let mut v460: R<8>;
	let mut v463: R<8>;
	let mut v295: u64;
	let mut v296: u64;
	let mut v298: u32;
	let mut v301: u64;
	let mut v305: R<8>;
	let mut v306: u64;
	let mut v465: i32;
	let mut v307: bool;
	let mut v309: u64;
	let mut v469: R<8>;
	let mut v471: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v312: u64;
	let mut v314: u32;
	let mut v478: bool;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u32;
	let mut v325: u64;
	let mut v329: R<8>;
	let mut v330: u64;
	let mut v480: R<8>;
	let mut v481: u32;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v485: u32;
	let mut v486: u32;
	let mut v487: u32;
	let mut v489: R<8>;
	let mut v503: R<8>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v494: R<8>;
	let mut v495: u32;
	let mut v504: R<8>;
	let mut v505: bool;
	let mut v336: u64;
	let mut v338: u32;
	let mut v499: u32;
	let mut v500: u32;
	let mut v535: bool;
	let mut v343: u64;
	let mut v344: u64;
	let mut v346: u32;
	let mut v349: u64;
	let mut v353: R<8>;
	let mut v354: u64;
	let mut v538: R<8>;
	let mut v540: i32;
	let mut v541: bool;
	let mut v544: R<8>;
	let mut v355: bool;
	let mut v357: u64;
	let mut v512: R<8>;
	let mut v513: bool;
	let mut v555: u32;
	let mut v548: u64;
	let mut v553: u32;
	let mut v545: bool;
	let mut v360: u64;
	let mut v362: u32;
	let mut v527: u32;
	let mut v367: u64;
	let mut v368: u64;
	let mut v370: u32;
	let mut v373: u64;
	let mut v377: R<8>;
	let mut v378: u64;
	let mut v524: R<8>;
	let mut v565: u32;
	let mut v558: u64;
	let mut v563: u32;
	let mut v1502: R<8>;
	let mut v1503: u32;
	let mut v379: bool;
	let mut v381: u64;
	let mut v566: R<8>;
	let mut v567: bool;
	let mut v1507: u32;
	let mut v1508: u32;
	let mut v1509: u32;
	let mut v384: u64;
	let mut v386: u32;
	let mut v577: u32;
	let mut v570: u64;
	let mut v575: u32;
	let mut v1520: bool;
	let mut v391: u64;
	let mut v392: u64;
	let mut v394: u32;
	let mut v397: u64;
	let mut v401: R<8>;
	let mut v402: u64;
	let mut v578: R<8>;
	let mut v1528: R<8>;
	let mut v1529: u32;
	let mut v1530: R<8>;
	let mut v1545: R<8>;
	let mut v1612: bool;
	let mut v403: bool;
	let mut v405: u64;
	let mut v588: u32;
	let mut v581: u64;
	let mut v586: u32;
	let mut v1531: R<16>;
	let mut v1533: u64;
	let mut v2142: u64;
	let mut v1535: R<8>;
	let mut v1541: R<8>;
	let mut v1542: R<8>;
	let mut v1543: bool;
	let mut v1546: R<8>;
	let mut v1524: R<8>;
	let mut v1525: R<8>;
	let mut v1616: R<8>;
	let mut v1617: u32;
	let mut v1618: R<8>;
	let mut v1633: R<8>;
	let mut v1700: u32;
	let mut v1701: u32;
	let mut v1702: bool;
	let mut v408: u64;
	let mut v410: u32;
	let mut v589: R<8>;
	let mut v591: R<8>;
	let mut v1550: u32;
	let mut v1526: bool;
	let mut v1619: R<16>;
	let mut v1621: u64;
	let mut v2150: u64;
	let mut v1623: R<8>;
	let mut v1629: R<8>;
	let mut v1630: R<8>;
	let mut v1631: bool;
	let mut v1634: R<8>;
	let mut v1706: R<8>;
	let mut v1707: u32;
	let mut v1708: R<8>;
	let mut v1727: R<8>;
	let mut v1806: bool;
	let mut v415: u64;
	let mut v416: u64;
	let mut v418: u32;
	let mut v421: u64;
	let mut v425: R<8>;
	let mut v426: u64;
	let mut v593: R<8>;
	let mut v594: u32;
	let mut v2069: u32;
	let mut v1638: u32;
	let mut v1709: R<16>;
	let mut v1711: u64;
	let mut v2158: u64;
	let mut v1713: R<8>;
	let mut v1714: R<8>;
	let mut v1716: R<8>;
	let mut v1723: R<8>;
	let mut v1724: R<8>;
	let mut v1725: bool;
	let mut v1728: R<8>;
	let mut v1810: R<8>;
	let mut v1811: u32;
	let mut v1812: R<8>;
	let mut v1823: R<8>;
	let mut v1836: bool;
	let mut v427: u64;
	let mut v429: u64;
	let mut v595: u64;
	let mut v596: R<16>;
	let mut v597: u32;
	let mut v598: u64;
	let mut v599: R<16>;
	let mut v600: bool;
	let mut v602: R<8>;
	let mut v603: bool;
	let mut v1557: u64;
	let mut v2144: u64;
	let mut v1559: R<8>;
	let mut v1565: R<8>;
	let mut v1517: R<8>;
	let mut v1518: bool;
	let mut v1732: u32;
	let mut v1814: R<8>;
	let mut v1819: R<8>;
	let mut v1820: R<8>;
	let mut v1821: bool;
	let mut v1824: R<8>;
	let mut v1840: R<8>;
	let mut v1841: u32;
	let mut v1842: R<8>;
	let mut v1853: R<8>;
	let mut v1866: bool;
	let mut v609: R<8>;
	let mut v610: R<16>;
	let mut v613: R<16>;
	let mut v1388: R<8>;
	let mut v1389: u32;
	let mut v1568: u32;
	let mut v2077: u32;
	let mut v1645: u64;
	let mut v2152: u64;
	let mut v1647: R<8>;
	let mut v1653: R<8>;
	let mut v1828: u32;
	let mut v1844: R<8>;
	let mut v1849: R<8>;
	let mut v1850: R<8>;
	let mut v1851: bool;
	let mut v1854: R<8>;
	let mut v1870: R<8>;
	let mut v1871: u32;
	let mut v1872: R<8>;
	let mut v1877: R<8>;
	let mut v1925: bool;
	let mut v1927: bool;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v617: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v630: R<8>;
	let mut v631: R<8>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v636: bool;
	let mut v1390: R<16>;
	let mut v1392: u64;
	let mut v2118: u64;
	let mut v1394: R<8>;
	let mut v1399: R<16>;
	let mut v1400: R<16>;
	let mut v2120: u64;
	let mut v1401: R<16>;
	let mut v1404: R<16>;
	let mut v2122: u64;
	let mut v1405: R<16>;
	let mut v1409: R<8>;
	let mut v1410: bool;
	let mut v1412: R<8>;
	let mut v1656: u32;
	let mut v1739: u64;
	let mut v2160: u64;
	let mut v1741: R<8>;
	let mut v1742: R<8>;
	let mut v1744: R<8>;
	let mut v1751: R<8>;
	let mut v1858: u32;
	let mut v1873: R<8>;
	let mut v1874: R<8>;
	let mut v1875: R<8>;
	let mut v1882: R<8>;
	let mut v1883: R<8>;
	let mut v1884: R<8>;
	let mut v1885: R<8>;
	let mut v1878: R<8>;
	let mut v1929: R<8>;
	let mut v1930: u32;
	let mut v1931: R<8>;
	let mut v1936: R<8>;
	let mut v1984: R<8>;
	let mut v1985: u32;
	let mut v1986: R<8>;
	let mut v1999: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: bool;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v647: R<8>;
	let mut v1416: u32;
	let mut v1575: u64;
	let mut v2146: u64;
	let mut v1577: R<8>;
	let mut v1583: R<8>;
	let mut v1754: u32;
	let mut v1886: bool;
	let mut v1932: R<8>;
	let mut v1933: R<8>;
	let mut v1934: R<8>;
	let mut v1941: R<8>;
	let mut v1942: R<8>;
	let mut v1943: R<8>;
	let mut v1944: R<8>;
	let mut v1937: R<8>;
	let mut v1987: R<16>;
	let mut v1989: u64;
	let mut v2166: u64;
	let mut v1991: R<8>;
	let mut v1993: R<8>;
	let mut v1995: R<8>;
	let mut v1996: R<8>;
	let mut v1997: bool;
	let mut v2000: R<8>;
	let mut v687: R<8>;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v698: R<8>;
	let mut v690: R<8>;
	let mut v648: R<16>;
	let mut v650: u64;
	let mut v2086: u64;
	let mut v655: u64;
	let mut v2088: u64;
	let mut v660: u64;
	let mut v2090: u64;
	let mut v665: u64;
	let mut v2092: u64;
	let mut v684: R<8>;
	let mut v685: bool;
	let mut v1586: u32;
	let mut v1663: u64;
	let mut v2154: u64;
	let mut v1665: R<8>;
	let mut v1671: R<8>;
	let mut v1897: R<8>;
	let mut v1898: R<8>;
	let mut v1899: bool;
	let mut v1888: R<8>;
	let mut v1945: bool;
	let mut v2004: R<16>;
	let mut v2168: u64;
	let mut v2006: R<8>;
	let mut v2009: R<16>;
	let mut v2016: R<8>;
	let mut v2017: u32;
	let mut v2018: R<8>;
	let mut v2019: R<8>;
	let mut v2012: R<8>;
	let mut v699: bool;
	let mut v692: R<8>;
	let mut v693: R<8>;
	let mut v694: bool;
	let mut v792: u32;
	let mut v1423: u64;
	let mut v2124: u64;
	let mut v1425: R<8>;
	let mut v1430: R<16>;
	let mut v2126: u64;
	let mut v1431: R<16>;
	let mut v2128: u64;
	let mut v1434: R<16>;
	let mut v1438: R<8>;
	let mut v1439: bool;
	let mut v1674: u32;
	let mut v1761: u64;
	let mut v2162: u64;
	let mut v1763: R<8>;
	let mut v1764: R<8>;
	let mut v1766: R<8>;
	let mut v1773: R<8>;
	let mut v1902: R<8>;
	let mut v1905: R<8>;
	let mut v1906: R<8>;
	let mut v1907: R<8>;
	let mut v1908: R<8>;
	let mut v1909: R<8>;
	let mut v1910: R<8>;
	let mut v1911: bool;
	let mut v1889: R<8>;
	let mut v1893: R<8>;
	let mut v1894: bool;
	let mut v1956: R<8>;
	let mut v1957: R<8>;
	let mut v1958: bool;
	let mut v1947: R<8>;
	let mut v2020: bool;
	let mut v2013: R<8>;
	let mut v2014: bool;
	let mut v701: R<8>;
	let mut v702: u32;
	let mut v704: R<8>;
	let mut v705: R<8>;
	let mut v706: u32;
	let mut v707: u32;
	let mut v708: u32;
	let mut v709: R<8>;
	let mut v710: R<8>;
	let mut v712: R<8>;
	let mut v715: R<8>;
	let mut v724: R<8>;
	let mut v725: R<8>;
	let mut v726: R<8>;
	let mut v718: R<8>;
	let mut v1442: u32;
	let mut v1593: u64;
	let mut v2148: u64;
	let mut v1595: R<8>;
	let mut v1601: R<8>;
	let mut v1776: u32;
	let mut v1914: R<8>;
	let mut v1917: u32;
	let mut v1961: R<8>;
	let mut v1964: R<8>;
	let mut v1965: R<8>;
	let mut v1966: R<8>;
	let mut v1967: R<8>;
	let mut v1968: R<8>;
	let mut v1969: R<8>;
	let mut v1970: bool;
	let mut v1948: R<8>;
	let mut v1952: R<8>;
	let mut v1953: bool;
	let mut v2030: R<8>;
	let mut v2031: R<8>;
	let mut v2032: bool;
	let mut v2022: R<8>;
	let mut v2060: u32;
	let mut v727: bool;
	let mut v720: R<8>;
	let mut v721: R<8>;
	let mut v722: bool;
	let mut v798: u64;
	let mut v799: u32;
	let mut v800: u64;
	let mut v801: R<16>;
	let mut v1604: u32;
	let mut v1681: u64;
	let mut v2156: u64;
	let mut v1683: R<8>;
	let mut v1689: R<8>;
	let mut v1973: R<8>;
	let mut v1976: u32;
	let mut v2035: R<16>;
	let mut v2037: u64;
	let mut v2039: R<8>;
	let mut v2040: R<8>;
	let mut v2042: R<8>;
	let mut v2043: R<8>;
	let mut v2044: R<8>;
	let mut v2045: R<8>;
	let mut v2046: R<8>;
	let mut v2047: R<8>;
	let mut v2049: R<8>;
	let mut v2050: R<8>;
	let mut v2051: R<8>;
	let mut v2052: R<8>;
	let mut v2053: R<8>;
	let mut v2054: bool;
	let mut v2023: R<8>;
	let mut v2027: R<8>;
	let mut v729: R<8>;
	let mut v730: u32;
	let mut v732: R<8>;
	let mut v733: R<8>;
	let mut v734: u32;
	let mut v735: u32;
	let mut v736: u32;
	let mut v737: R<8>;
	let mut v738: R<8>;
	let mut v740: R<8>;
	let mut v743: R<8>;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: R<8>;
	let mut v746: R<8>;
	let mut v806: R<8>;
	let mut v807: R<16>;
	let mut v810: R<16>;
	let mut v1449: u64;
	let mut v2130: u64;
	let mut v1451: R<8>;
	let mut v1456: R<16>;
	let mut v2132: u64;
	let mut v1457: R<16>;
	let mut v2134: u64;
	let mut v1460: R<16>;
	let mut v1464: R<8>;
	let mut v1465: bool;
	let mut v1692: u32;
	let mut v1783: u64;
	let mut v2164: u64;
	let mut v1785: R<8>;
	let mut v1786: R<8>;
	let mut v1788: R<8>;
	let mut v1795: R<8>;
	let mut v2057: u32;
	let mut v755: bool;
	let mut v748: R<8>;
	let mut v749: R<8>;
	let mut v750: bool;
	let mut v811: R<8>;
	let mut v812: R<8>;
	let mut v814: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v819: R<8>;
	let mut v820: R<8>;
	let mut v821: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: R<8>;
	let mut v827: R<8>;
	let mut v828: R<8>;
	let mut v831: R<8>;
	let mut v832: R<8>;
	let mut v833: bool;
	let mut v1468: u32;
	let mut v1798: u32;
	let mut v757: R<8>;
	let mut v758: u32;
	let mut v760: R<8>;
	let mut v761: R<8>;
	let mut v762: u32;
	let mut v763: u32;
	let mut v764: u32;
	let mut v765: R<8>;
	let mut v766: R<8>;
	let mut v768: R<8>;
	let mut v771: R<8>;
	let mut v774: R<8>;
	let mut v775: R<8>;
	let mut v776: R<8>;
	let mut v836: R<8>;
	let mut v837: R<8>;
	let mut v838: bool;
	let mut v841: R<8>;
	let mut v842: R<8>;
	let mut v843: R<8>;
	let mut v844: R<8>;
	let mut v777: bool;
	let mut v883: R<8>;
	let mut v892: R<8>;
	let mut v893: R<8>;
	let mut v894: R<8>;
	let mut v886: R<8>;
	let mut v846: u64;
	let mut v2094: u64;
	let mut v851: u64;
	let mut v2096: u64;
	let mut v856: u64;
	let mut v2098: u64;
	let mut v861: u64;
	let mut v2100: u64;
	let mut v880: R<8>;
	let mut v881: bool;
	let mut v1475: u64;
	let mut v2136: u64;
	let mut v1477: R<8>;
	let mut v1482: R<16>;
	let mut v2138: u64;
	let mut v1483: R<16>;
	let mut v2140: u64;
	let mut v1486: R<16>;
	let mut v1490: R<8>;
	let mut v1491: bool;
	let mut v779: R<8>;
	let mut v780: u32;
	let mut v782: R<8>;
	let mut v783: R<8>;
	let mut v784: u32;
	let mut v785: u32;
	let mut v786: u32;
	let mut v787: R<8>;
	let mut v788: R<8>;
	let mut v790: R<8>;
	let mut v895: bool;
	let mut v888: R<8>;
	let mut v889: R<8>;
	let mut v890: bool;
	let mut v988: u32;
	let mut v1494: u32;
	let mut v897: R<8>;
	let mut v898: u32;
	let mut v900: R<8>;
	let mut v901: R<8>;
	let mut v902: u32;
	let mut v903: u32;
	let mut v904: u32;
	let mut v905: R<8>;
	let mut v906: R<8>;
	let mut v908: R<8>;
	let mut v911: R<8>;
	let mut v920: R<8>;
	let mut v921: R<8>;
	let mut v922: R<8>;
	let mut v914: R<8>;
	let mut v923: bool;
	let mut v916: R<8>;
	let mut v917: R<8>;
	let mut v918: bool;
	let mut v994: u64;
	let mut v995: u32;
	let mut v996: u64;
	let mut v997: R<16>;
	let mut v925: R<8>;
	let mut v926: u32;
	let mut v928: R<8>;
	let mut v929: R<8>;
	let mut v930: u32;
	let mut v931: u32;
	let mut v932: u32;
	let mut v933: R<8>;
	let mut v934: R<8>;
	let mut v936: R<8>;
	let mut v939: R<8>;
	let mut v948: R<8>;
	let mut v949: R<8>;
	let mut v950: R<8>;
	let mut v942: R<8>;
	let mut v1002: R<8>;
	let mut v1003: R<16>;
	let mut v1006: R<16>;
	let mut v951: bool;
	let mut v944: R<8>;
	let mut v945: R<8>;
	let mut v946: bool;
	let mut v1007: R<8>;
	let mut v1008: R<8>;
	let mut v1010: R<8>;
	let mut v1012: R<8>;
	let mut v1013: R<8>;
	let mut v1015: R<8>;
	let mut v1016: R<8>;
	let mut v1017: R<8>;
	let mut v1019: R<8>;
	let mut v1020: R<8>;
	let mut v1021: R<8>;
	let mut v1023: R<8>;
	let mut v1024: R<8>;
	let mut v1027: R<8>;
	let mut v1028: R<8>;
	let mut v1029: bool;
	let mut v953: R<8>;
	let mut v954: u32;
	let mut v956: R<8>;
	let mut v957: R<8>;
	let mut v958: u32;
	let mut v959: u32;
	let mut v960: u32;
	let mut v961: R<8>;
	let mut v962: R<8>;
	let mut v964: R<8>;
	let mut v967: R<8>;
	let mut v970: R<8>;
	let mut v971: R<8>;
	let mut v972: R<8>;
	let mut v1032: R<8>;
	let mut v1033: R<8>;
	let mut v1034: bool;
	let mut v1037: R<8>;
	let mut v1038: R<8>;
	let mut v1039: R<8>;
	let mut v1040: R<8>;
	let mut v973: bool;
	let mut v1079: R<8>;
	let mut v1088: R<8>;
	let mut v1089: R<8>;
	let mut v1090: R<8>;
	let mut v1082: R<8>;
	let mut v1042: u64;
	let mut v2102: u64;
	let mut v1047: u64;
	let mut v2104: u64;
	let mut v1052: u64;
	let mut v2106: u64;
	let mut v1057: u64;
	let mut v2108: u64;
	let mut v1076: R<8>;
	let mut v1077: bool;
	let mut v975: R<8>;
	let mut v976: u32;
	let mut v978: R<8>;
	let mut v979: R<8>;
	let mut v980: u32;
	let mut v981: u32;
	let mut v982: u32;
	let mut v983: R<8>;
	let mut v984: R<8>;
	let mut v986: R<8>;
	let mut v1091: bool;
	let mut v1084: R<8>;
	let mut v1085: R<8>;
	let mut v1086: bool;
	let mut v1184: u32;
	let mut v1093: R<8>;
	let mut v1094: u32;
	let mut v1096: R<8>;
	let mut v1097: R<8>;
	let mut v1098: u32;
	let mut v1099: u32;
	let mut v1100: u32;
	let mut v1101: R<8>;
	let mut v1102: R<8>;
	let mut v1104: R<8>;
	let mut v1107: R<8>;
	let mut v1116: R<8>;
	let mut v1117: R<8>;
	let mut v1118: R<8>;
	let mut v1110: R<8>;
	let mut v1119: bool;
	let mut v1112: R<8>;
	let mut v1113: R<8>;
	let mut v1114: bool;
	let mut v1190: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1193: R<16>;
	let mut v1121: R<8>;
	let mut v1122: u32;
	let mut v1124: R<8>;
	let mut v1125: R<8>;
	let mut v1126: u32;
	let mut v1127: u32;
	let mut v1128: u32;
	let mut v1129: R<8>;
	let mut v1130: R<8>;
	let mut v1132: R<8>;
	let mut v1135: R<8>;
	let mut v1144: R<8>;
	let mut v1145: R<8>;
	let mut v1146: R<8>;
	let mut v1138: R<8>;
	let mut v1198: R<8>;
	let mut v1199: R<16>;
	let mut v1202: R<16>;
	let mut v1147: bool;
	let mut v1140: R<8>;
	let mut v1141: R<8>;
	let mut v1142: bool;
	let mut v1203: R<8>;
	let mut v1204: R<8>;
	let mut v1206: R<8>;
	let mut v1208: R<8>;
	let mut v1209: R<8>;
	let mut v1211: R<8>;
	let mut v1212: R<8>;
	let mut v1213: R<8>;
	let mut v1215: R<8>;
	let mut v1216: R<8>;
	let mut v1217: R<8>;
	let mut v1219: R<8>;
	let mut v1220: R<8>;
	let mut v1223: R<8>;
	let mut v1224: R<8>;
	let mut v1225: bool;
	let mut v1149: R<8>;
	let mut v1150: u32;
	let mut v1152: R<8>;
	let mut v1153: R<8>;
	let mut v1154: u32;
	let mut v1155: u32;
	let mut v1156: u32;
	let mut v1157: R<8>;
	let mut v1158: R<8>;
	let mut v1160: R<8>;
	let mut v1163: R<8>;
	let mut v1166: R<8>;
	let mut v1167: R<8>;
	let mut v1168: R<8>;
	let mut v1228: R<8>;
	let mut v1229: R<8>;
	let mut v1230: bool;
	let mut v1233: R<8>;
	let mut v1234: R<8>;
	let mut v1235: R<8>;
	let mut v1236: R<8>;
	let mut v1169: bool;
	let mut v1275: R<8>;
	let mut v1284: R<8>;
	let mut v1285: R<8>;
	let mut v1286: R<8>;
	let mut v1278: R<8>;
	let mut v1238: u64;
	let mut v2110: u64;
	let mut v1243: u64;
	let mut v2112: u64;
	let mut v1248: u64;
	let mut v2114: u64;
	let mut v1253: u64;
	let mut v2116: u64;
	let mut v1272: R<8>;
	let mut v1273: bool;
	let mut v1171: R<8>;
	let mut v1172: u32;
	let mut v1174: R<8>;
	let mut v1175: R<8>;
	let mut v1176: u32;
	let mut v1177: u32;
	let mut v1178: u32;
	let mut v1179: R<8>;
	let mut v1180: R<8>;
	let mut v1182: R<8>;
	let mut v1287: bool;
	let mut v1280: R<8>;
	let mut v1281: R<8>;
	let mut v1282: bool;
	let mut v1380: u32;
	let mut v1289: R<8>;
	let mut v1290: u32;
	let mut v1292: R<8>;
	let mut v1293: R<8>;
	let mut v1294: u32;
	let mut v1295: u32;
	let mut v1296: u32;
	let mut v1297: R<8>;
	let mut v1298: R<8>;
	let mut v1300: R<8>;
	let mut v1303: R<8>;
	let mut v1312: R<8>;
	let mut v1313: R<8>;
	let mut v1314: R<8>;
	let mut v1306: R<8>;
	let mut v1315: bool;
	let mut v1308: R<8>;
	let mut v1309: R<8>;
	let mut v1310: bool;
	let mut v1317: R<8>;
	let mut v1318: u32;
	let mut v1320: R<8>;
	let mut v1321: R<8>;
	let mut v1322: u32;
	let mut v1323: u32;
	let mut v1324: u32;
	let mut v1325: R<8>;
	let mut v1326: R<8>;
	let mut v1328: R<8>;
	let mut v1331: R<8>;
	let mut v1340: R<8>;
	let mut v1341: R<8>;
	let mut v1342: R<8>;
	let mut v1334: R<8>;
	let mut v1343: bool;
	let mut v1336: R<8>;
	let mut v1337: R<8>;
	let mut v1338: bool;
	let mut v1345: R<8>;
	let mut v1346: u32;
	let mut v1348: R<8>;
	let mut v1349: R<8>;
	let mut v1350: u32;
	let mut v1351: u32;
	let mut v1352: u32;
	let mut v1353: R<8>;
	let mut v1354: R<8>;
	let mut v1356: R<8>;
	let mut v1359: R<8>;
	let mut v1362: R<8>;
	let mut v1363: R<8>;
	let mut v1364: R<8>;
	let mut v1365: bool;
	let mut v1367: R<8>;
	let mut v1368: u32;
	let mut v1370: R<8>;
	let mut v1371: R<8>;
	let mut v1372: u32;
	let mut v1373: u32;
	let mut v1374: u32;
	let mut v1375: R<8>;
	let mut v1376: R<8>;
	let mut v1378: R<8>;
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
				(v204, v205) = (v11, v11);
				'l20: loop {
					v206 = any(&v204);
					if v206 {
						v208 = iota(cx.lid0 % 32);
						v209 = (words8(v208)[first(&v204) & 31] as u32);
						v211 = ceq_r(v208, splat(v209 as u32));
						v212 = and_r(v204, v211);
						v213 = (words8(v153)[first(&v212) & 31] as u32);
						v214 = (words8(v104)[first(&v212) & 31] as u32);
						b12_label_leaves_mixed(cx, fp.wrapping_add(51712), v212[0], v212[1], v212[2], v212[3], v212[4], v212[5], v212[6], v212[7], v105, v213, v214);
						v216 = bic_r(v204, v212);
						(v204, v205) = (v216, v212);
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
						v191 = (fp as u64).wrapping_add(24576);
						v192 = (fp as u64).wrapping_add(51968);
						core::ptr::copy((v189 as u64) as *const u8, (v192 as u64) as *mut u8, 136);
						v194 = (fp as u64).wrapping_add(66816);
						core::ptr::copy((v189 as u64) as *const u8, (v194 as u64) as *mut u8, 136);
						v196 = (fp as u64).wrapping_add(66940);
						v197 = (((v196 as u64)) as *const u32).read_unaligned();
						v198 = v105.wrapping_add(64u64);
						v199 = (((v198 as u64)) as *const u64).read_unaligned();
						v201 = (((v199.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v201 == v197)) {
							v219 = (((v105 as u64)) as *const u64).read_unaligned();
							v220 = (((v198 as u64)) as *const u64).read_unaligned();
							v222 = (((v220.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v224 = v219.wrapping_sub(((v222 as u64)));
							(v228, v229) = (v30, v224);
							break 'b25;
						} else {
							if ((v201 == 0u32)) {
								v234 = 0u64;
								break 'b30;
							} else {
								(v228, v229) = (v11, v46);
								break 'b25;
							}
						}
					}
					v230 = any(&v228);
					if v230 {
						'b35: {
							v264 = (((v198 as u64)) as *const u64).read_unaligned();
							v266 = (((v264.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v266 == v197)) {
								v271 = (((v105.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v272 = (((v198 as u64)) as *const u64).read_unaligned();
								v274 = (((v272.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v277 = if any(&v228) { v271.wrapping_sub(((v274 as u64))) } else { v229 };
								(v281, v282) = (v30, v277);
								break 'b35;
							} else {
								if ((v266 == 0u32)) {
									v285 = if any(&v228) { 0u64 } else { v229 };
									v234 = v285;
									break 'b30;
								} else {
									(v281, v282) = (v228, v229);
									break 'b35;
								}
							}
						}
						v283 = any(&v281);
						if v283 {
							'b47: {
								v288 = (((v198 as u64)) as *const u64).read_unaligned();
								v290 = (((v288.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v290 == v197)) {
									v295 = (((v105.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v296 = (((v198 as u64)) as *const u64).read_unaligned();
									v298 = (((v296.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v301 = if any(&v281) { v295.wrapping_sub(((v298 as u64))) } else { v282 };
									(v305, v306) = (v30, v301);
									break 'b47;
								} else {
									if ((v290 == 0u32)) {
										v309 = if any(&v281) { 0u64 } else { v282 };
										v234 = v309;
										break 'b30;
									} else {
										(v305, v306) = (v281, v282);
										break 'b47;
									}
								}
							}
							v307 = any(&v305);
							if v307 {
								'b63: {
									v312 = (((v198 as u64)) as *const u64).read_unaligned();
									v314 = (((v312.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v314 == v197)) {
										v319 = (((v105.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v320 = (((v198 as u64)) as *const u64).read_unaligned();
										v322 = (((v320.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v325 = if any(&v305) { v319.wrapping_sub(((v322 as u64))) } else { v306 };
										(v329, v330) = (v30, v325);
										break 'b63;
									} else {
										if ((v314 == 0u32)) {
											v333 = if any(&v305) { 0u64 } else { v306 };
											v234 = v333;
											break 'b30;
										} else {
											(v329, v330) = (v305, v306);
											break 'b63;
										}
									}
								}
								v331 = any(&v329);
								if v331 {
									'b80: {
										v336 = (((v198 as u64)) as *const u64).read_unaligned();
										v338 = (((v336.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v338 == v197)) {
											v343 = (((v105.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v344 = (((v198 as u64)) as *const u64).read_unaligned();
											v346 = (((v344.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v349 = if any(&v329) { v343.wrapping_sub(((v346 as u64))) } else { v330 };
											(v353, v354) = (v30, v349);
											break 'b80;
										} else {
											if ((v338 == 0u32)) {
												v357 = if any(&v329) { 0u64 } else { v330 };
												v234 = v357;
												break 'b30;
											} else {
												(v353, v354) = (v329, v330);
												break 'b80;
											}
										}
									}
									v355 = any(&v353);
									if v355 {
										'b108: {
											v360 = (((v198 as u64)) as *const u64).read_unaligned();
											v362 = (((v360.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v362 == v197)) {
												v367 = (((v105.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v368 = (((v198 as u64)) as *const u64).read_unaligned();
												v370 = (((v368.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v373 = if any(&v353) { v367.wrapping_sub(((v370 as u64))) } else { v354 };
												(v377, v378) = (v30, v373);
												break 'b108;
											} else {
												if ((v362 == 0u32)) {
													v381 = if any(&v353) { 0u64 } else { v354 };
													v234 = v381;
													break 'b30;
												} else {
													(v377, v378) = (v353, v354);
													break 'b108;
												}
											}
										}
										v379 = any(&v377);
										if v379 {
											'b128: {
												v384 = (((v198 as u64)) as *const u64).read_unaligned();
												v386 = (((v384.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v386 == v197)) {
													v391 = (((v105.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v392 = (((v198 as u64)) as *const u64).read_unaligned();
													v394 = (((v392.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v397 = if any(&v377) { v391.wrapping_sub(((v394 as u64))) } else { v378 };
													(v401, v402) = (v30, v397);
													break 'b128;
												} else {
													if ((v386 == 0u32)) {
														v405 = if any(&v377) { 0u64 } else { v378 };
														v234 = v405;
														break 'b30;
													} else {
														(v401, v402) = (v377, v378);
														break 'b128;
													}
												}
											}
											v403 = any(&v401);
											if v403 {
												'b167: {
													v408 = (((v198 as u64)) as *const u64).read_unaligned();
													v410 = (((v408.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v410 == v197)) {
														v415 = (((v105.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v416 = (((v198 as u64)) as *const u64).read_unaligned();
														v418 = (((v416.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v421 = if any(&v401) { v415.wrapping_sub(((v418 as u64))) } else { v402 };
														(v425, v426) = (v30, v421);
														break 'b167;
													} else {
														if ((v410 == 0u32)) {
															v429 = if any(&v401) { 0u64 } else { v402 };
															v234 = v429;
															break 'b30;
														} else {
															(v425, v426) = (v401, v402);
															break 'b167;
														}
													}
												}
												v427 = if any(&v425) { 0u64 } else { v426 };
												v234 = v427;
												break 'b30;
											} else {
												v234 = v402;
												break 'b30;
											}
										} else {
											v234 = v378;
											break 'b30;
										}
									} else {
										v234 = v354;
										break 'b30;
									}
								} else {
									v234 = v330;
									break 'b30;
								}
							} else {
								v234 = v306;
								break 'b30;
							}
						} else {
							v234 = v282;
							break 'b30;
						}
					} else {
						v234 = v229;
						break 'b30;
					}
				}
				v235 = (((v194 as u64)) as *const u32).read_unaligned();
				v237 = v234.wrapping_add(((v235 as u64)));
				v239 = (((v105.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v240 = (fp as u64).wrapping_add(56320);
				v241 = v240.wrapping_add(16u64);
				core::ptr::copy((v192 as u64) as *const u8, (v241 as u64) as *mut u8, 136);
				v243 = (fp as u64).wrapping_add(61440);
				v244 = v243.wrapping_add(16u64);
				core::ptr::copy((v192 as u64) as *const u8, (v244 as u64) as *mut u8, 136);
				(((v243.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v237);
				(((v243.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v239);
				v250 = (fp as u64).wrapping_add(29440);
				core::ptr::copy((v243 as u64) as *const u8, (v191 as u64) as *mut u8, 152);
				v253 = (fp as u64).wrapping_add(20232);
				v254 = (((v253 as u64)) as *const u32).read_unaligned();
				v255 = v254.checked_div(32u32).unwrap_or(0);
				v257 = v255.wrapping_add(2u32.wrapping_mul(v185));
				v259 = clt_r(v104, splat(v257 as u32));
				v260 = and_r(v11, v259);
				v261 = bic_r(v11, v260);
				v262 = any(&v261);
				if v262 {
					v432 = sub_r(v104, splat(v257 as u32));
					v433 = (fp as u64).wrapping_add(20228);
					v434 = (((v433 as u64)) as *const u32).read_unaligned();
					v435 = mul_r(v432, splat(32u32 as u32));
					v437 = cge_r(v435, splat(v434 as u32));
					v438 = and_r(v261, v437);
					v439 = orr_r(v260, v438);
					v440 = bic_r(v261, v439);
					v441 = any(&v440);
					if v441 {
						'b46: {
							v444 = (((v191 as u64)) as *const u64).read_unaligned();
							v445 = (fp as u64).wrapping_add(20308);
							v446 = (((v445 as u64)) as *const u32).read_unaligned();
							v449 = v444.wrapping_add(((((v446 as i32)) as u64)));
							v452 = cle_r(add_r(v435, splat(32u32 as u32)), splat(v434 as u32));
							v453 = bic_r(v440, v452);
							v454 = bsl_r(v453, splat(0u32 as u32), splat(1u32 as u32));
							v455 = all_eq_r(&v454, &v440);
							if v455 {
								v458 = (words8(v454)[first(&v440) & 31] as u32);
								v460 = bsl_r(v440, splat(if ((v458 != 0u32)) { u32::MAX } else { 0 }), splat(if v455 { u32::MAX } else { 0 }));
								v463 = v460;
								break 'b46;
							} else {
								v463 = splat(if v455 { u32::MAX } else { 0 });
								break 'b46;
							}
						}
						v465 = (words8(and_r(v463, splat(1)))[first(&v440) & 31] as i32);
						if ((!((v465 != 0)))) {
							v469 = sub_r(splat(v434 as u32), v435);
							v471 = clt_r(splat(32u32 as u32), v469);
							v472 = bic_r(v440, v471);
							v473 = bsl_r(v472, v469, splat(32u32 as u32));
							(v476, v477) = (v440, v440);
							'l54: loop {
								v478 = any(&v476);
								if v478 {
									v480 = iota(cx.lid0 % 32);
									v481 = (words8(v480)[first(&v476) & 31] as u32);
									v483 = ceq_r(v480, splat(v481 as u32));
									v484 = and_r(v476, v483);
									v485 = (words8(v432)[first(&v484) & 31] as u32);
									v486 = (words8(v435)[first(&v484) & 31] as u32);
									v487 = (words8(v473)[first(&v484) & 31] as u32);
									b13_label_leaves_tail(cx, fp.wrapping_add(51712), v484[0], v484[1], v484[2], v484[3], v484[4], v484[5], v484[6], v484[7], v191, v449, v257, v485, v486, v487);
									v489 = bic_r(v476, v484);
									(v476, v477) = (v489, v484);
									continue 'l54;
								} else {
									return;
								}
							}
						} else {
							if v441 {
								'b68: {
									if v441 {
										if ((0u32 < v71)) {
											(v494, v495) = (v440, 0u32);
											'l71: loop {
												'b85: {
													v499 = (((base_on(&v494, (v13.wrapping_add((((v495 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v500 = (v499 & 255u32);
													if ((v500 != 18u32)) {
														if ((v500 != 19u32)) {
															if ((v500 != 21u32)) {
																if ((v500 != 22u32)) {
																	v524 = bsl_r(v494, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
																	v503 = v524;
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
												v512 = bic_r(v494, v439);
												v513 = any(&v512);
												if v513 {
													v527 = v495.wrapping_add(1u32);
													if v513 {
														if ((v527 < v71)) {
															(v494, v495) = (v512, v527);
															continue 'l71;
														} else {
															v503 = splat(if false { u32::MAX } else { 0 });
															break 'b68;
														}
													} else {
														v503 = splat(if false { u32::MAX } else { 0 });
														break 'b68;
													}
												} else {
													v503 = splat(if false { u32::MAX } else { 0 });
													break 'b68;
												}
											}
										} else {
											v503 = splat(if false { u32::MAX } else { 0 });
											break 'b68;
										}
									} else {
										v503 = splat(if false { u32::MAX } else { 0 });
										break 'b68;
									}
								}
								v504 = bic_r(v440, v439);
								v505 = any(&v504);
								if v505 {
									'b88: {
										v535 = (words8(v503)[first(&v504) & 31] != 0);
										if v535 {
											'b95: {
												v538 = bsl_r(v504, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
												v540 = (words8(and_r(v538, splat(1)))[first(&v504) & 31] as i32);
												v541 = (v540 != 0);
												if v541 {
													v555 = 16u32;
													break 'b95;
												} else {
													v548 = v191.wrapping_add(16u64);
													v553 = (((v548.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v555 = v553;
													break 'b95;
												}
											}
											'b113: {
												if v541 {
													v565 = 16u32;
													break 'b113;
												} else {
													v558 = v191.wrapping_add(16u64);
													v563 = (((v558.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v565 = v563;
													break 'b113;
												}
											}
											'b123: {
												v566 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v435.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v567 = false;
												if v567 {
													v577 = 16u32;
													break 'b123;
												} else {
													v570 = v191.wrapping_add(16u64);
													v575 = (((v570.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v577 = v575;
													break 'b123;
												}
											}
											'b141: {
												v578 = mul_r(v566, splat(v577 as u32));
												if v567 {
													v588 = 16u32;
													break 'b141;
												} else {
													v581 = v191.wrapping_add(16u64);
													v586 = (((v581.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v588 = v586;
													break 'b141;
												}
											}
											'b171: {
												v589 = add_r(v578, splat(v588 as u32));
												v591 = add_r(v589, and_r(v435, splat(1023u32 as u32)));
												if v505 {
													(v593, v594) = (v504, 0u32);
													'l170: loop {
														'b205: {
															v595 = (((base_on(&v593, (v191 as u64)) as u64)) as *const u64).read_unaligned();
															v596 = cat_w(v591, R([vdupq_n_u32(0); 8]));
															v597 = v594.wrapping_mul(4u32);
															v598 = (v597 as u64);
															v599 = add64(v596, splat64(v598 as u64));
															v600 = any(&v593);
															if v600 {
																v609 = ld_u32((0u64.wrapping_add((v598 as u64)).wrapping_add((v595 as u64))) as *const u8, ix_on(v593, v591), 1);
																v610 = cat_w(v609, R([vdupq_n_u32(0); 8]));
																v613 = v610;
																break 'b205;
															} else {
																v613 = splat64(v62 as u64);
																break 'b205;
															}
														}
														'b249: {
															v614 = lo::<8, 16>(v613);
															v615 = and_r(v614, splat(255u32 as u32));
															v617 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v614.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v619 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v614.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v620 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v614.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v622 = clt_r(v615, v617);
															v623 = bic_r(v593, v622);
															v624 = bsl_r(v623, v615, v617);
															v626 = clt_r(v619, v620);
															v627 = bic_r(v593, v626);
															v628 = bsl_r(v627, v619, v620);
															v630 = clt_r(v624, v628);
															v631 = bic_r(v593, v630);
															v634 = cge_r(bsl_r(v631, v624, v628), splat(v555 as u32));
															v635 = and_r(v593, v634);
															v636 = any(&v635);
															if v636 {
																'b266: {
																	v639 = cge_r(v615, splat(v555 as u32));
																	v640 = and_r(v635, v639);
																	v641 = any(&v640);
																	if v641 {
																		v687 = add_r(v435, splat(v597 as u32));
																		(v696, v697, v698) = (v640, v640, splat(v49 as u32));
																		'l265: loop {
																			v699 = any(&v696);
																			if v699 {
																				v701 = iota(cx.lid0 % 32);
																				v702 = (words8(v701)[first(&v696) & 31] as u32);
																				v704 = ceq_r(v701, splat(v702 as u32));
																				v705 = and_r(v696, v704);
																				v706 = (words8(v687)[first(&v705) & 31] as u32);
																				v707 = (words8(v615)[first(&v705) & 31] as u32);
																				v708 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v705[0], v705[1], v705[2], v705[3], v705[4], v705[5], v705[6], v705[7], v191, v706, v707, v555, v565);
																				v709 = bsl_r(v705, splat(v708 as u32), v698);
																				v710 = bic_r(v696, v705);
																				(v696, v697, v698) = (v710, v705, v709);
																				continue 'l265;
																			} else {
																				v712 = bsl_r(v640, v698, v615);
																				v690 = v712;
																				break 'b266;
																			}
																		}
																	} else {
																		v690 = v615;
																		break 'b266;
																	}
																}
																'b310: {
																	v692 = cge_r(v617, splat(v555 as u32));
																	v693 = and_r(v635, v692);
																	v694 = any(&v693);
																	if v694 {
																		v715 = add_r(add_r(v435, splat(v597 as u32)), splat(1u32 as u32));
																		(v724, v725, v726) = (v693, v693, splat(v49 as u32));
																		'l309: loop {
																			v727 = any(&v724);
																			if v727 {
																				v729 = iota(cx.lid0 % 32);
																				v730 = (words8(v729)[first(&v724) & 31] as u32);
																				v732 = ceq_r(v729, splat(v730 as u32));
																				v733 = and_r(v724, v732);
																				v734 = (words8(v715)[first(&v733) & 31] as u32);
																				v735 = (words8(v617)[first(&v733) & 31] as u32);
																				v736 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v733[0], v733[1], v733[2], v733[3], v733[4], v733[5], v733[6], v733[7], v191, v734, v735, v555, v565);
																				v737 = bsl_r(v733, splat(v736 as u32), v726);
																				v738 = bic_r(v724, v733);
																				(v724, v725, v726) = (v738, v733, v737);
																				continue 'l309;
																			} else {
																				v740 = bsl_r(v693, v726, v617);
																				v718 = v740;
																				break 'b310;
																			}
																		}
																	} else {
																		v718 = v617;
																		break 'b310;
																	}
																}
																'b355: {
																	v720 = cge_r(v619, splat(v555 as u32));
																	v721 = and_r(v635, v720);
																	v722 = any(&v721);
																	if v722 {
																		v743 = add_r(add_r(v435, splat(v597 as u32)), splat(2u32 as u32));
																		(v752, v753, v754) = (v721, v721, splat(v49 as u32));
																		'l354: loop {
																			v755 = any(&v752);
																			if v755 {
																				v757 = iota(cx.lid0 % 32);
																				v758 = (words8(v757)[first(&v752) & 31] as u32);
																				v760 = ceq_r(v757, splat(v758 as u32));
																				v761 = and_r(v752, v760);
																				v762 = (words8(v743)[first(&v761) & 31] as u32);
																				v763 = (words8(v619)[first(&v761) & 31] as u32);
																				v764 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v761[0], v761[1], v761[2], v761[3], v761[4], v761[5], v761[6], v761[7], v191, v762, v763, v555, v565);
																				v765 = bsl_r(v761, splat(v764 as u32), v754);
																				v766 = bic_r(v752, v761);
																				(v752, v753, v754) = (v766, v761, v765);
																				continue 'l354;
																			} else {
																				v768 = bsl_r(v721, v754, v619);
																				v746 = v768;
																				break 'b355;
																			}
																		}
																	} else {
																		v746 = v619;
																		break 'b355;
																	}
																}
																v748 = cge_r(v620, splat(v555 as u32));
																v749 = and_r(v635, v748);
																v750 = any(&v749);
																if v750 {
																	v771 = add_r(add_r(v435, splat(v597 as u32)), splat(3u32 as u32));
																	(v774, v775, v776) = (v749, v749, splat(v49 as u32));
																	'l379: loop {
																		v777 = any(&v774);
																		if v777 {
																			v779 = iota(cx.lid0 % 32);
																			v780 = (words8(v779)[first(&v774) & 31] as u32);
																			v782 = ceq_r(v779, splat(v780 as u32));
																			v783 = and_r(v774, v782);
																			v784 = (words8(v771)[first(&v783) & 31] as u32);
																			v785 = (words8(v620)[first(&v783) & 31] as u32);
																			v786 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v783[0], v783[1], v783[2], v783[3], v783[4], v783[5], v783[6], v783[7], v191, v784, v785, v555, v565);
																			v787 = bsl_r(v783, splat(v786 as u32), v776);
																			v788 = bic_r(v774, v783);
																			(v774, v775, v776) = (v788, v783, v787);
																			continue 'l379;
																		} else {
																			v790 = bsl_r(v749, v776, v620);
																			(v644, v645, v646, v647) = (v690, v718, v746, v790);
																			break 'b249;
																		}
																	}
																} else {
																	(v644, v645, v646, v647) = (v690, v718, v746, v620);
																	break 'b249;
																}
															} else {
																(v644, v645, v646, v647) = (v615, v617, v619, v620);
																break 'b249;
															}
														}
														v648 = fla((fp as u64).wrapping_add(35840), 4);
														v650 = ((v597 as u64)).wrapping_mul(4u64);
														v2086 = v650.wrapping_shl(5u64 as u32);
														{ let v = v644; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2086 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v593, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2086 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v655 = ((v597.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
														v2088 = v655.wrapping_shl(5u64 as u32);
														{ let v = v645; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2088 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v593, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2088 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v660 = ((v597.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
														v2090 = v660.wrapping_shl(5u64 as u32);
														{ let v = v646; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2090 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v593, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2090 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v665 = ((v597.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
														v2092 = v665.wrapping_shl(5u64 as u32);
														{ let v = v647; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2092 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v593, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2092 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v644, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v593);
														prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v645, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v593);
														prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v646, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v593);
														prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v647, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v593);
														v684 = bic_r(v593, v439);
														v685 = any(&v684);
														if v685 {
															v792 = v594.wrapping_add(1u32);
															if v685 {
																if ((v792 < 8u32)) {
																	'b356: {
																		v798 = (((v191 as u64)) as *const u64).read_unaligned();
																		v799 = v792.wrapping_mul(4u32);
																		v800 = (v799 as u64);
																		v801 = add64(v596, splat64(v800 as u64));
																		if v685 {
																			v806 = ld_u32((0u64.wrapping_add((v800 as u64)).wrapping_add((v798 as u64))) as *const u8, ix_on(v684, v591), 1);
																			v807 = cat_w(v806, R([vdupq_n_u32(0); 8]));
																			v810 = v807;
																			break 'b356;
																		} else {
																			v810 = splat64(v62 as u64);
																			break 'b356;
																		}
																	}
																	'b382: {
																		v811 = lo::<8, 16>(v810);
																		v812 = and_r(v811, splat(255u32 as u32));
																		v814 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v811.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v816 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v811.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v817 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v811.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																		v819 = clt_r(v812, v814);
																		v820 = bic_r(v684, v819);
																		v821 = bsl_r(v820, v812, v814);
																		v823 = clt_r(v816, v817);
																		v824 = bic_r(v684, v823);
																		v825 = bsl_r(v824, v816, v817);
																		v827 = clt_r(v821, v825);
																		v828 = bic_r(v684, v827);
																		v831 = cge_r(bsl_r(v828, v821, v825), splat(v555 as u32));
																		v832 = and_r(v684, v831);
																		v833 = any(&v832);
																		if v833 {
																			'b390: {
																				v836 = cge_r(v812, splat(v555 as u32));
																				v837 = and_r(v832, v836);
																				v838 = any(&v837);
																				if v838 {
																					v883 = add_r(v435, splat(v799 as u32));
																					(v892, v893, v894) = (v837, v837, splat(v49 as u32));
																					'l389: loop {
																						v895 = any(&v892);
																						if v895 {
																							v897 = iota(cx.lid0 % 32);
																							v898 = (words8(v897)[first(&v892) & 31] as u32);
																							v900 = ceq_r(v897, splat(v898 as u32));
																							v901 = and_r(v892, v900);
																							v902 = (words8(v883)[first(&v901) & 31] as u32);
																							v903 = (words8(v812)[first(&v901) & 31] as u32);
																							v904 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v901[0], v901[1], v901[2], v901[3], v901[4], v901[5], v901[6], v901[7], v191, v902, v903, v555, v565);
																							v905 = bsl_r(v901, splat(v904 as u32), v894);
																							v906 = bic_r(v892, v901);
																							(v892, v893, v894) = (v906, v901, v905);
																							continue 'l389;
																						} else {
																							v908 = bsl_r(v837, v894, v812);
																							v886 = v908;
																							break 'b390;
																						}
																					}
																				} else {
																					v886 = v812;
																					break 'b390;
																				}
																			}
																			'b404: {
																				v888 = cge_r(v814, splat(v555 as u32));
																				v889 = and_r(v832, v888);
																				v890 = any(&v889);
																				if v890 {
																					v911 = add_r(add_r(v435, splat(v799 as u32)), splat(1u32 as u32));
																					(v920, v921, v922) = (v889, v889, splat(v49 as u32));
																					'l403: loop {
																						v923 = any(&v920);
																						if v923 {
																							v925 = iota(cx.lid0 % 32);
																							v926 = (words8(v925)[first(&v920) & 31] as u32);
																							v928 = ceq_r(v925, splat(v926 as u32));
																							v929 = and_r(v920, v928);
																							v930 = (words8(v911)[first(&v929) & 31] as u32);
																							v931 = (words8(v814)[first(&v929) & 31] as u32);
																							v932 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v929[0], v929[1], v929[2], v929[3], v929[4], v929[5], v929[6], v929[7], v191, v930, v931, v555, v565);
																							v933 = bsl_r(v929, splat(v932 as u32), v922);
																							v934 = bic_r(v920, v929);
																							(v920, v921, v922) = (v934, v929, v933);
																							continue 'l403;
																						} else {
																							v936 = bsl_r(v889, v922, v814);
																							v914 = v936;
																							break 'b404;
																						}
																					}
																				} else {
																					v914 = v814;
																					break 'b404;
																				}
																			}
																			'b416: {
																				v916 = cge_r(v816, splat(v555 as u32));
																				v917 = and_r(v832, v916);
																				v918 = any(&v917);
																				if v918 {
																					v939 = add_r(add_r(v435, splat(v799 as u32)), splat(2u32 as u32));
																					(v948, v949, v950) = (v917, v917, splat(v49 as u32));
																					'l415: loop {
																						v951 = any(&v948);
																						if v951 {
																							v953 = iota(cx.lid0 % 32);
																							v954 = (words8(v953)[first(&v948) & 31] as u32);
																							v956 = ceq_r(v953, splat(v954 as u32));
																							v957 = and_r(v948, v956);
																							v958 = (words8(v939)[first(&v957) & 31] as u32);
																							v959 = (words8(v816)[first(&v957) & 31] as u32);
																							v960 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v957[0], v957[1], v957[2], v957[3], v957[4], v957[5], v957[6], v957[7], v191, v958, v959, v555, v565);
																							v961 = bsl_r(v957, splat(v960 as u32), v950);
																							v962 = bic_r(v948, v957);
																							(v948, v949, v950) = (v962, v957, v961);
																							continue 'l415;
																						} else {
																							v964 = bsl_r(v917, v950, v816);
																							v942 = v964;
																							break 'b416;
																						}
																					}
																				} else {
																					v942 = v816;
																					break 'b416;
																				}
																			}
																			v944 = cge_r(v817, splat(v555 as u32));
																			v945 = and_r(v832, v944);
																			v946 = any(&v945);
																			if v946 {
																				v967 = add_r(add_r(v435, splat(v799 as u32)), splat(3u32 as u32));
																				(v970, v971, v972) = (v945, v945, splat(v49 as u32));
																				'l424: loop {
																					v973 = any(&v970);
																					if v973 {
																						v975 = iota(cx.lid0 % 32);
																						v976 = (words8(v975)[first(&v970) & 31] as u32);
																						v978 = ceq_r(v975, splat(v976 as u32));
																						v979 = and_r(v970, v978);
																						v980 = (words8(v967)[first(&v979) & 31] as u32);
																						v981 = (words8(v817)[first(&v979) & 31] as u32);
																						v982 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v979[0], v979[1], v979[2], v979[3], v979[4], v979[5], v979[6], v979[7], v191, v980, v981, v555, v565);
																						v983 = bsl_r(v979, splat(v982 as u32), v972);
																						v984 = bic_r(v970, v979);
																						(v970, v971, v972) = (v984, v979, v983);
																						continue 'l424;
																					} else {
																						v986 = bsl_r(v945, v972, v817);
																						(v841, v842, v843, v844) = (v886, v914, v942, v986);
																						break 'b382;
																					}
																				}
																			} else {
																				(v841, v842, v843, v844) = (v886, v914, v942, v817);
																				break 'b382;
																			}
																		} else {
																			(v841, v842, v843, v844) = (v812, v814, v816, v817);
																			break 'b382;
																		}
																	}
																	v846 = ((v799 as u64)).wrapping_mul(4u64);
																	v2094 = v846.wrapping_shl(5u64 as u32);
																	{ let v = v841; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2094 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v684, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2094 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v851 = ((v799.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																	v2096 = v851.wrapping_shl(5u64 as u32);
																	{ let v = v842; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2096 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v684, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2096 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v856 = ((v799.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																	v2098 = v856.wrapping_shl(5u64 as u32);
																	{ let v = v843; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2098 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v684, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2098 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v861 = ((v799.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																	v2100 = v861.wrapping_shl(5u64 as u32);
																	{ let v = v844; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v684, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v841, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v684);
																	prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v842, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v684);
																	prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v843, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v684);
																	prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v844, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v684);
																	v880 = bic_r(v684, v439);
																	v881 = any(&v880);
																	if v881 {
																		v988 = v792.wrapping_add(1u32);
																		if v881 {
																			if ((v988 < 8u32)) {
																				'b417: {
																					v994 = (((v191 as u64)) as *const u64).read_unaligned();
																					v995 = v988.wrapping_mul(4u32);
																					v996 = (v995 as u64);
																					v997 = add64(v596, splat64(v996 as u64));
																					if v881 {
																						v1002 = ld_u32((0u64.wrapping_add((v996 as u64)).wrapping_add((v994 as u64))) as *const u8, ix_on(v880, v591), 1);
																						v1003 = cat_w(v1002, R([vdupq_n_u32(0); 8]));
																						v1006 = v1003;
																						break 'b417;
																					} else {
																						v1006 = splat64(v62 as u64);
																						break 'b417;
																					}
																				}
																				'b427: {
																					v1007 = lo::<8, 16>(v1006);
																					v1008 = and_r(v1007, splat(255u32 as u32));
																					v1010 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1007.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1012 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1007.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1013 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1007.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																					v1015 = clt_r(v1008, v1010);
																					v1016 = bic_r(v880, v1015);
																					v1017 = bsl_r(v1016, v1008, v1010);
																					v1019 = clt_r(v1012, v1013);
																					v1020 = bic_r(v880, v1019);
																					v1021 = bsl_r(v1020, v1012, v1013);
																					v1023 = clt_r(v1017, v1021);
																					v1024 = bic_r(v880, v1023);
																					v1027 = cge_r(bsl_r(v1024, v1017, v1021), splat(v555 as u32));
																					v1028 = and_r(v880, v1027);
																					v1029 = any(&v1028);
																					if v1029 {
																						'b431: {
																							v1032 = cge_r(v1008, splat(v555 as u32));
																							v1033 = and_r(v1028, v1032);
																							v1034 = any(&v1033);
																							if v1034 {
																								v1079 = add_r(v435, splat(v995 as u32));
																								(v1088, v1089, v1090) = (v1033, v1033, splat(v49 as u32));
																								'l430: loop {
																									v1091 = any(&v1088);
																									if v1091 {
																										v1093 = iota(cx.lid0 % 32);
																										v1094 = (words8(v1093)[first(&v1088) & 31] as u32);
																										v1096 = ceq_r(v1093, splat(v1094 as u32));
																										v1097 = and_r(v1088, v1096);
																										v1098 = (words8(v1079)[first(&v1097) & 31] as u32);
																										v1099 = (words8(v1008)[first(&v1097) & 31] as u32);
																										v1100 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1097[0], v1097[1], v1097[2], v1097[3], v1097[4], v1097[5], v1097[6], v1097[7], v191, v1098, v1099, v555, v565);
																										v1101 = bsl_r(v1097, splat(v1100 as u32), v1090);
																										v1102 = bic_r(v1088, v1097);
																										(v1088, v1089, v1090) = (v1102, v1097, v1101);
																										continue 'l430;
																									} else {
																										v1104 = bsl_r(v1033, v1090, v1008);
																										v1082 = v1104;
																										break 'b431;
																									}
																								}
																							} else {
																								v1082 = v1008;
																								break 'b431;
																							}
																						}
																						'b441: {
																							v1084 = cge_r(v1010, splat(v555 as u32));
																							v1085 = and_r(v1028, v1084);
																							v1086 = any(&v1085);
																							if v1086 {
																								v1107 = add_r(add_r(v435, splat(v995 as u32)), splat(1u32 as u32));
																								(v1116, v1117, v1118) = (v1085, v1085, splat(v49 as u32));
																								'l440: loop {
																									v1119 = any(&v1116);
																									if v1119 {
																										v1121 = iota(cx.lid0 % 32);
																										v1122 = (words8(v1121)[first(&v1116) & 31] as u32);
																										v1124 = ceq_r(v1121, splat(v1122 as u32));
																										v1125 = and_r(v1116, v1124);
																										v1126 = (words8(v1107)[first(&v1125) & 31] as u32);
																										v1127 = (words8(v1010)[first(&v1125) & 31] as u32);
																										v1128 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1125[0], v1125[1], v1125[2], v1125[3], v1125[4], v1125[5], v1125[6], v1125[7], v191, v1126, v1127, v555, v565);
																										v1129 = bsl_r(v1125, splat(v1128 as u32), v1118);
																										v1130 = bic_r(v1116, v1125);
																										(v1116, v1117, v1118) = (v1130, v1125, v1129);
																										continue 'l440;
																									} else {
																										v1132 = bsl_r(v1085, v1118, v1010);
																										v1110 = v1132;
																										break 'b441;
																									}
																								}
																							} else {
																								v1110 = v1010;
																								break 'b441;
																							}
																						}
																						'b451: {
																							v1112 = cge_r(v1012, splat(v555 as u32));
																							v1113 = and_r(v1028, v1112);
																							v1114 = any(&v1113);
																							if v1114 {
																								v1135 = add_r(add_r(v435, splat(v995 as u32)), splat(2u32 as u32));
																								(v1144, v1145, v1146) = (v1113, v1113, splat(v49 as u32));
																								'l450: loop {
																									v1147 = any(&v1144);
																									if v1147 {
																										v1149 = iota(cx.lid0 % 32);
																										v1150 = (words8(v1149)[first(&v1144) & 31] as u32);
																										v1152 = ceq_r(v1149, splat(v1150 as u32));
																										v1153 = and_r(v1144, v1152);
																										v1154 = (words8(v1135)[first(&v1153) & 31] as u32);
																										v1155 = (words8(v1012)[first(&v1153) & 31] as u32);
																										v1156 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1153[0], v1153[1], v1153[2], v1153[3], v1153[4], v1153[5], v1153[6], v1153[7], v191, v1154, v1155, v555, v565);
																										v1157 = bsl_r(v1153, splat(v1156 as u32), v1146);
																										v1158 = bic_r(v1144, v1153);
																										(v1144, v1145, v1146) = (v1158, v1153, v1157);
																										continue 'l450;
																									} else {
																										v1160 = bsl_r(v1113, v1146, v1012);
																										v1138 = v1160;
																										break 'b451;
																									}
																								}
																							} else {
																								v1138 = v1012;
																								break 'b451;
																							}
																						}
																						v1140 = cge_r(v1013, splat(v555 as u32));
																						v1141 = and_r(v1028, v1140);
																						v1142 = any(&v1141);
																						if v1142 {
																							v1163 = add_r(add_r(v435, splat(v995 as u32)), splat(3u32 as u32));
																							(v1166, v1167, v1168) = (v1141, v1141, splat(v49 as u32));
																							'l459: loop {
																								v1169 = any(&v1166);
																								if v1169 {
																									v1171 = iota(cx.lid0 % 32);
																									v1172 = (words8(v1171)[first(&v1166) & 31] as u32);
																									v1174 = ceq_r(v1171, splat(v1172 as u32));
																									v1175 = and_r(v1166, v1174);
																									v1176 = (words8(v1163)[first(&v1175) & 31] as u32);
																									v1177 = (words8(v1013)[first(&v1175) & 31] as u32);
																									v1178 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1175[0], v1175[1], v1175[2], v1175[3], v1175[4], v1175[5], v1175[6], v1175[7], v191, v1176, v1177, v555, v565);
																									v1179 = bsl_r(v1175, splat(v1178 as u32), v1168);
																									v1180 = bic_r(v1166, v1175);
																									(v1166, v1167, v1168) = (v1180, v1175, v1179);
																									continue 'l459;
																								} else {
																									v1182 = bsl_r(v1141, v1168, v1013);
																									(v1037, v1038, v1039, v1040) = (v1082, v1110, v1138, v1182);
																									break 'b427;
																								}
																							}
																						} else {
																							(v1037, v1038, v1039, v1040) = (v1082, v1110, v1138, v1013);
																							break 'b427;
																						}
																					} else {
																						(v1037, v1038, v1039, v1040) = (v1008, v1010, v1012, v1013);
																						break 'b427;
																					}
																				}
																				v1042 = ((v995 as u64)).wrapping_mul(4u64);
																				v2102 = v1042.wrapping_shl(5u64 as u32);
																				{ let v = v1037; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2102 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v880, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2102 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1047 = ((v995.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																				v2104 = v1047.wrapping_shl(5u64 as u32);
																				{ let v = v1038; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2104 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v880, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2104 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1052 = ((v995.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																				v2106 = v1052.wrapping_shl(5u64 as u32);
																				{ let v = v1039; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2106 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v880, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2106 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1057 = ((v995.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																				v2108 = v1057.wrapping_shl(5u64 as u32);
																				{ let v = v1040; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2108 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v880, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2108 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v1037, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v880);
																				prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v1038, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v880);
																				prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v1039, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v880);
																				prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v1040, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v880);
																				v1076 = bic_r(v880, v439);
																				v1077 = any(&v1076);
																				if v1077 {
																					v1184 = v988.wrapping_add(1u32);
																					if v1077 {
																						if ((v1184 < 8u32)) {
																							'b452: {
																								v1190 = (((v191 as u64)) as *const u64).read_unaligned();
																								v1191 = v1184.wrapping_mul(4u32);
																								v1192 = (v1191 as u64);
																								v1193 = add64(v596, splat64(v1192 as u64));
																								if v1077 {
																									v1198 = ld_u32((0u64.wrapping_add((v1192 as u64)).wrapping_add((v1190 as u64))) as *const u8, ix_on(v1076, v591), 1);
																									v1199 = cat_w(v1198, R([vdupq_n_u32(0); 8]));
																									v1202 = v1199;
																									break 'b452;
																								} else {
																									v1202 = splat64(v62 as u64);
																									break 'b452;
																								}
																							}
																							'b462: {
																								v1203 = lo::<8, 16>(v1202);
																								v1204 = and_r(v1203, splat(255u32 as u32));
																								v1206 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1203.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1208 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1203.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1209 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1203.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																								v1211 = clt_r(v1204, v1206);
																								v1212 = bic_r(v1076, v1211);
																								v1213 = bsl_r(v1212, v1204, v1206);
																								v1215 = clt_r(v1208, v1209);
																								v1216 = bic_r(v1076, v1215);
																								v1217 = bsl_r(v1216, v1208, v1209);
																								v1219 = clt_r(v1213, v1217);
																								v1220 = bic_r(v1076, v1219);
																								v1223 = cge_r(bsl_r(v1220, v1213, v1217), splat(v555 as u32));
																								v1224 = and_r(v1076, v1223);
																								v1225 = any(&v1224);
																								if v1225 {
																									'b466: {
																										v1228 = cge_r(v1204, splat(v555 as u32));
																										v1229 = and_r(v1224, v1228);
																										v1230 = any(&v1229);
																										if v1230 {
																											v1275 = add_r(v435, splat(v1191 as u32));
																											(v1284, v1285, v1286) = (v1229, v1229, splat(v49 as u32));
																											'l465: loop {
																												v1287 = any(&v1284);
																												if v1287 {
																													v1289 = iota(cx.lid0 % 32);
																													v1290 = (words8(v1289)[first(&v1284) & 31] as u32);
																													v1292 = ceq_r(v1289, splat(v1290 as u32));
																													v1293 = and_r(v1284, v1292);
																													v1294 = (words8(v1275)[first(&v1293) & 31] as u32);
																													v1295 = (words8(v1204)[first(&v1293) & 31] as u32);
																													v1296 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1293[0], v1293[1], v1293[2], v1293[3], v1293[4], v1293[5], v1293[6], v1293[7], v191, v1294, v1295, v555, v565);
																													v1297 = bsl_r(v1293, splat(v1296 as u32), v1286);
																													v1298 = bic_r(v1284, v1293);
																													(v1284, v1285, v1286) = (v1298, v1293, v1297);
																													continue 'l465;
																												} else {
																													v1300 = bsl_r(v1229, v1286, v1204);
																													v1278 = v1300;
																													break 'b466;
																												}
																											}
																										} else {
																											v1278 = v1204;
																											break 'b466;
																										}
																									}
																									'b476: {
																										v1280 = cge_r(v1206, splat(v555 as u32));
																										v1281 = and_r(v1224, v1280);
																										v1282 = any(&v1281);
																										if v1282 {
																											v1303 = add_r(add_r(v435, splat(v1191 as u32)), splat(1u32 as u32));
																											(v1312, v1313, v1314) = (v1281, v1281, splat(v49 as u32));
																											'l475: loop {
																												v1315 = any(&v1312);
																												if v1315 {
																													v1317 = iota(cx.lid0 % 32);
																													v1318 = (words8(v1317)[first(&v1312) & 31] as u32);
																													v1320 = ceq_r(v1317, splat(v1318 as u32));
																													v1321 = and_r(v1312, v1320);
																													v1322 = (words8(v1303)[first(&v1321) & 31] as u32);
																													v1323 = (words8(v1206)[first(&v1321) & 31] as u32);
																													v1324 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1321[0], v1321[1], v1321[2], v1321[3], v1321[4], v1321[5], v1321[6], v1321[7], v191, v1322, v1323, v555, v565);
																													v1325 = bsl_r(v1321, splat(v1324 as u32), v1314);
																													v1326 = bic_r(v1312, v1321);
																													(v1312, v1313, v1314) = (v1326, v1321, v1325);
																													continue 'l475;
																												} else {
																													v1328 = bsl_r(v1281, v1314, v1206);
																													v1306 = v1328;
																													break 'b476;
																												}
																											}
																										} else {
																											v1306 = v1206;
																											break 'b476;
																										}
																									}
																									'b484: {
																										v1308 = cge_r(v1208, splat(v555 as u32));
																										v1309 = and_r(v1224, v1308);
																										v1310 = any(&v1309);
																										if v1310 {
																											v1331 = add_r(add_r(v435, splat(v1191 as u32)), splat(2u32 as u32));
																											(v1340, v1341, v1342) = (v1309, v1309, splat(v49 as u32));
																											'l483: loop {
																												v1343 = any(&v1340);
																												if v1343 {
																													v1345 = iota(cx.lid0 % 32);
																													v1346 = (words8(v1345)[first(&v1340) & 31] as u32);
																													v1348 = ceq_r(v1345, splat(v1346 as u32));
																													v1349 = and_r(v1340, v1348);
																													v1350 = (words8(v1331)[first(&v1349) & 31] as u32);
																													v1351 = (words8(v1208)[first(&v1349) & 31] as u32);
																													v1352 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1349[0], v1349[1], v1349[2], v1349[3], v1349[4], v1349[5], v1349[6], v1349[7], v191, v1350, v1351, v555, v565);
																													v1353 = bsl_r(v1349, splat(v1352 as u32), v1342);
																													v1354 = bic_r(v1340, v1349);
																													(v1340, v1341, v1342) = (v1354, v1349, v1353);
																													continue 'l483;
																												} else {
																													v1356 = bsl_r(v1309, v1342, v1208);
																													v1334 = v1356;
																													break 'b484;
																												}
																											}
																										} else {
																											v1334 = v1208;
																											break 'b484;
																										}
																									}
																									v1336 = cge_r(v1209, splat(v555 as u32));
																									v1337 = and_r(v1224, v1336);
																									v1338 = any(&v1337);
																									if v1338 {
																										v1359 = add_r(add_r(v435, splat(v1191 as u32)), splat(3u32 as u32));
																										(v1362, v1363, v1364) = (v1337, v1337, splat(v49 as u32));
																										'l489: loop {
																											v1365 = any(&v1362);
																											if v1365 {
																												v1367 = iota(cx.lid0 % 32);
																												v1368 = (words8(v1367)[first(&v1362) & 31] as u32);
																												v1370 = ceq_r(v1367, splat(v1368 as u32));
																												v1371 = and_r(v1362, v1370);
																												v1372 = (words8(v1359)[first(&v1371) & 31] as u32);
																												v1373 = (words8(v1209)[first(&v1371) & 31] as u32);
																												v1374 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1371[0], v1371[1], v1371[2], v1371[3], v1371[4], v1371[5], v1371[6], v1371[7], v191, v1372, v1373, v555, v565);
																												v1375 = bsl_r(v1371, splat(v1374 as u32), v1364);
																												v1376 = bic_r(v1362, v1371);
																												(v1362, v1363, v1364) = (v1376, v1371, v1375);
																												continue 'l489;
																											} else {
																												v1378 = bsl_r(v1337, v1364, v1209);
																												(v1233, v1234, v1235, v1236) = (v1278, v1306, v1334, v1378);
																												break 'b462;
																											}
																										}
																									} else {
																										(v1233, v1234, v1235, v1236) = (v1278, v1306, v1334, v1209);
																										break 'b462;
																									}
																								} else {
																									(v1233, v1234, v1235, v1236) = (v1204, v1206, v1208, v1209);
																									break 'b462;
																								}
																							}
																							v1238 = ((v1191 as u64)).wrapping_mul(4u64);
																							v2110 = v1238.wrapping_shl(5u64 as u32);
																							{ let v = v1233; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2110 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1076, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2110 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1243 = ((v1191.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																							v2112 = v1243.wrapping_shl(5u64 as u32);
																							{ let v = v1234; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2112 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1076, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2112 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1248 = ((v1191.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																							v2114 = v1248.wrapping_shl(5u64 as u32);
																							{ let v = v1235; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1076, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2114 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1253 = ((v1191.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																							v2116 = v1253.wrapping_shl(5u64 as u32);
																							{ let v = v1236; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2116 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1076, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2116 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v1233, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1076);
																							prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v1234, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1076);
																							prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v1235, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1076);
																							prefetch_w(add64(splat64(v449 as u64), mul64(cat_w(v1236, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1076);
																							v1272 = bic_r(v1076, v439);
																							v1273 = any(&v1272);
																							if v1273 {
																								v1380 = v1184.wrapping_add(1u32);
																								if v1273 {
																									if ((v1380 < 8u32)) {
																										(v593, v594) = (v1272, v1380);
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
												v602 = bic_r(v504, v439);
												v603 = any(&v602);
												if v603 {
													(v1388, v1389) = (v602, 0u32);
													'l206: loop {
														v1390 = fla((fp as u64).wrapping_add(35840), 4);
														v1392 = ((v1389 as u64)).wrapping_mul(4u64);
														v2118 = v1392.wrapping_shl(5u64 as u32);
														v1394 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2118 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v1399 = ld_u64(base_on(&v1388, 0u64.wrapping_add((v449 as u64))), ix_on(v1388, v1394), 24);
														v1400 = fla((fp as u64).wrapping_add(39936), 4);
														v2120 = v1392.wrapping_shl(5u64 as u32);
														v1401 = add64(v1400, splat64(v2120 as u64));
														{ let v = (lo::<8, 16>(v1399)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2120 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1388, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2120 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1404 = fla((fp as u64).wrapping_add(44032), 4);
														v2122 = v1392.wrapping_shl(5u64 as u32);
														v1405 = add64(v1404, splat64(v2122 as u64));
														{ let v = (lo::<8, 16>(shr64(v1399, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2122 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1388, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2122 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1409 = bic_r(v1388, v439);
														v1410 = any(&v1409);
														if v1410 {
															v1416 = v1389.wrapping_add(1u32);
															if v1410 {
																if ((v1416 < 32u32)) {
																	v1423 = ((v1416 as u64)).wrapping_mul(4u64);
																	v2124 = v1423.wrapping_shl(5u64 as u32);
																	v1425 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2124 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1430 = ld_u64((0u64.wrapping_add((v449 as u64))) as *const u8, ix_on(v1409, v1425), 24);
																	v2126 = v1423.wrapping_shl(5u64 as u32);
																	v1431 = add64(v1400, splat64(v2126 as u64));
																	{ let v = (lo::<8, 16>(v1430)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2126 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1409, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2126 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v2128 = v1423.wrapping_shl(5u64 as u32);
																	v1434 = add64(v1404, splat64(v2128 as u64));
																	{ let v = (lo::<8, 16>(shr64(v1430, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2128 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1409, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2128 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v1438 = bic_r(v1409, v439);
																	v1439 = any(&v1438);
																	if v1439 {
																		v1442 = v1416.wrapping_add(1u32);
																		if v1439 {
																			if ((v1442 < 32u32)) {
																				v1449 = ((v1442 as u64)).wrapping_mul(4u64);
																				v2130 = v1449.wrapping_shl(5u64 as u32);
																				v1451 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2130 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1456 = ld_u64((0u64.wrapping_add((v449 as u64))) as *const u8, ix_on(v1438, v1451), 24);
																				v2132 = v1449.wrapping_shl(5u64 as u32);
																				v1457 = add64(v1400, splat64(v2132 as u64));
																				{ let v = (lo::<8, 16>(v1456)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2132 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1438, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2132 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v2134 = v1449.wrapping_shl(5u64 as u32);
																				v1460 = add64(v1404, splat64(v2134 as u64));
																				{ let v = (lo::<8, 16>(shr64(v1456, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2134 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1438, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2134 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1464 = bic_r(v1438, v439);
																				v1465 = any(&v1464);
																				if v1465 {
																					v1468 = v1442.wrapping_add(1u32);
																					if v1465 {
																						if ((v1468 < 32u32)) {
																							v1475 = ((v1468 as u64)).wrapping_mul(4u64);
																							v2136 = v1475.wrapping_shl(5u64 as u32);
																							v1477 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2136 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1482 = ld_u64((0u64.wrapping_add((v449 as u64))) as *const u8, ix_on(v1464, v1477), 24);
																							v2138 = v1475.wrapping_shl(5u64 as u32);
																							v1483 = add64(v1400, splat64(v2138 as u64));
																							{ let v = (lo::<8, 16>(v1482)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2138 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1464, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2138 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v2140 = v1475.wrapping_shl(5u64 as u32);
																							v1486 = add64(v1404, splat64(v2140 as u64));
																							{ let v = (lo::<8, 16>(shr64(v1482, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2140 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1464, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2140 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1490 = bic_r(v1464, v439);
																							v1491 = any(&v1490);
																							if v1491 {
																								v1494 = v1468.wrapping_add(1u32);
																								if v1491 {
																									if ((v1494 < 32u32)) {
																										(v1388, v1389) = (v1490, v1494);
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
											v1412 = bic_r(v602, v439);
											v544 = v1412;
											break 'b88;
										} else {
											v544 = v504;
											break 'b88;
										}
									}
									v545 = any(&v544);
									if v545 {
										if ((0u32 < v71)) {
											(v1502, v1503) = (v544, 0u32);
											'l114: loop {
												'b144: {
													v1507 = (((base_on(&v1502, (v13.wrapping_add((((v1503 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v1508 = (v1507 & 255u32);
													v1509 = v1507.wrapping_shr(8u32 as u32);
													if ((v1508 == 1u32)) {
														'b134: {
															v1520 = any(&v1502);
															if v1520 {
																(v1528, v1529, v1530) = (v1502, 0u32, splat(0u32 as u32));
																'l133: loop {
																	v1531 = fla((fp as u64).wrapping_add(39936), 4);
																	v1533 = ((v1529 as u64)).wrapping_mul(4u64);
																	v2142 = v1533.wrapping_shl(5u64 as u32);
																	v1535 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1541 = bsl_r(v1528, orr_r(v1530, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1535, splat(65535u32 as u32)), splat(v1509 as u32)), splat(1)).0[r], vdupq_n_s32((((v1529 as u32) % 32) as i32))); r += 1; } R(_o) })), v1530);
																	v1542 = bic_r(v1528, v439);
																	v1543 = any(&v1542);
																	if v1543 {
																		v1550 = v1529.wrapping_add(1u32);
																		if v1543 {
																			if ((v1550 < 32u32)) {
																				v1557 = ((v1550 as u64)).wrapping_mul(4u64);
																				v2144 = v1557.wrapping_shl(5u64 as u32);
																				v1559 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2144 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1565 = bsl_r(v1542, orr_r(v1541, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1559, splat(65535u32 as u32)), splat(v1509 as u32)), splat(1)).0[r], vdupq_n_s32((((v1550 as u32) % 32) as i32))); r += 1; } R(_o) })), v1541);
																				if v1543 {
																					v1568 = v1550.wrapping_add(1u32);
																					if v1543 {
																						if ((v1568 < 32u32)) {
																							v1575 = ((v1568 as u64)).wrapping_mul(4u64);
																							v2146 = v1575.wrapping_shl(5u64 as u32);
																							v1577 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2146 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1583 = bsl_r(v1542, orr_r(v1565, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1577, splat(65535u32 as u32)), splat(v1509 as u32)), splat(1)).0[r], vdupq_n_s32((((v1568 as u32) % 32) as i32))); r += 1; } R(_o) })), v1541);
																							if v1543 {
																								v1586 = v1568.wrapping_add(1u32);
																								if v1543 {
																									if ((v1586 < 32u32)) {
																										v1593 = ((v1586 as u64)).wrapping_mul(4u64);
																										v2148 = v1593.wrapping_shl(5u64 as u32);
																										v1595 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2148 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																										v1601 = bsl_r(v1542, orr_r(v1583, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1595, splat(65535u32 as u32)), splat(v1509 as u32)), splat(1)).0[r], vdupq_n_s32((((v1586 as u32) % 32) as i32))); r += 1; } R(_o) })), v1541);
																										if v1543 {
																											v1604 = v1586.wrapping_add(1u32);
																											if v1543 {
																												if ((v1604 < 32u32)) {
																													(v1528, v1529, v1530) = (v1542, v1604, v1601);
																													continue 'l133;
																												} else {
																													v1545 = v1601;
																													break 'b134;
																												}
																											} else {
																												v1545 = v1601;
																												break 'b134;
																											}
																										} else {
																											v1545 = v1601;
																											break 'b134;
																										}
																									} else {
																										v1545 = v1583;
																										break 'b134;
																									}
																								} else {
																									v1545 = v1583;
																									break 'b134;
																								}
																							} else {
																								v1545 = v1583;
																								break 'b134;
																							}
																						} else {
																							v1545 = v1565;
																							break 'b134;
																						}
																					} else {
																						v1545 = v1565;
																						break 'b134;
																					}
																				} else {
																					v1545 = v1565;
																					break 'b134;
																				}
																			} else {
																				v1545 = v1541;
																				break 'b134;
																			}
																		} else {
																			v1545 = v1541;
																			break 'b134;
																		}
																	} else {
																		v1545 = v1541;
																		break 'b134;
																	}
																}
															} else {
																v1545 = splat(0u32 as u32);
																break 'b134;
															}
														}
														v1546 = bic_r(v1502, v439);
														(v1524, v1525) = (v1546, v1545);
														break 'b144;
													} else {
														if ((v1508 == 2u32)) {
															'b146: {
																v1612 = any(&v1502);
																if v1612 {
																	(v1616, v1617, v1618) = (v1502, 0u32, splat(0u32 as u32));
																	'l145: loop {
																		v1619 = fla((fp as u64).wrapping_add(39936), 4);
																		v1621 = ((v1617 as u64)).wrapping_mul(4u64);
																		v2150 = v1621.wrapping_shl(5u64 as u32);
																		v1623 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2150 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v1629 = bsl_r(v1616, orr_r(v1618, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1623.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1509 as u32)), splat(1)).0[r], vdupq_n_s32((((v1617 as u32) % 32) as i32))); r += 1; } R(_o) })), v1618);
																		v1630 = bic_r(v1616, v439);
																		v1631 = any(&v1630);
																		if v1631 {
																			v1638 = v1617.wrapping_add(1u32);
																			if v1631 {
																				if ((v1638 < 32u32)) {
																					v1645 = ((v1638 as u64)).wrapping_mul(4u64);
																					v2152 = v1645.wrapping_shl(5u64 as u32);
																					v1647 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2152 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																					v1653 = bsl_r(v1630, orr_r(v1629, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1647.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1509 as u32)), splat(1)).0[r], vdupq_n_s32((((v1638 as u32) % 32) as i32))); r += 1; } R(_o) })), v1629);
																					if v1631 {
																						v1656 = v1638.wrapping_add(1u32);
																						if v1631 {
																							if ((v1656 < 32u32)) {
																								v1663 = ((v1656 as u64)).wrapping_mul(4u64);
																								v2154 = v1663.wrapping_shl(5u64 as u32);
																								v1665 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2154 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1671 = bsl_r(v1630, orr_r(v1653, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1665.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1509 as u32)), splat(1)).0[r], vdupq_n_s32((((v1656 as u32) % 32) as i32))); r += 1; } R(_o) })), v1629);
																								if v1631 {
																									v1674 = v1656.wrapping_add(1u32);
																									if v1631 {
																										if ((v1674 < 32u32)) {
																											v1681 = ((v1674 as u64)).wrapping_mul(4u64);
																											v2156 = v1681.wrapping_shl(5u64 as u32);
																											v1683 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2156 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																											v1689 = bsl_r(v1630, orr_r(v1671, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1683.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1509 as u32)), splat(1)).0[r], vdupq_n_s32((((v1674 as u32) % 32) as i32))); r += 1; } R(_o) })), v1629);
																											if v1631 {
																												v1692 = v1674.wrapping_add(1u32);
																												if v1631 {
																													if ((v1692 < 32u32)) {
																														(v1616, v1617, v1618) = (v1630, v1692, v1689);
																														continue 'l145;
																													} else {
																														v1633 = v1689;
																														break 'b146;
																													}
																												} else {
																													v1633 = v1689;
																													break 'b146;
																												}
																											} else {
																												v1633 = v1689;
																												break 'b146;
																											}
																										} else {
																											v1633 = v1671;
																											break 'b146;
																										}
																									} else {
																										v1633 = v1671;
																										break 'b146;
																									}
																								} else {
																									v1633 = v1671;
																									break 'b146;
																								}
																							} else {
																								v1633 = v1653;
																								break 'b146;
																							}
																						} else {
																							v1633 = v1653;
																							break 'b146;
																						}
																					} else {
																						v1633 = v1653;
																						break 'b146;
																					}
																				} else {
																					v1633 = v1629;
																					break 'b146;
																				}
																			} else {
																				v1633 = v1629;
																				break 'b146;
																			}
																		} else {
																			v1633 = v1629;
																			break 'b146;
																		}
																	}
																} else {
																	v1633 = splat(0u32 as u32);
																	break 'b146;
																}
															}
															v1634 = bic_r(v1502, v439);
															(v1524, v1525) = (v1634, v1633);
															break 'b144;
														} else {
															if ((v1508 == 3u32)) {
																'b162: {
																	v1700 = (v1509 & 255u32);
																	v1701 = v1509.wrapping_shr(8u32 as u32);
																	v1702 = any(&v1502);
																	if v1702 {
																		(v1706, v1707, v1708) = (v1502, 0u32, splat(0u32 as u32));
																		'l161: loop {
																			v1709 = fla((fp as u64).wrapping_add(44032), 4);
																			v1711 = ((v1707 as u64)).wrapping_mul(4u64);
																			v2158 = v1711.wrapping_shl(5u64 as u32);
																			v1713 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2158 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			v1714 = and_r(v1713, splat(255u32 as u32));
																			v1716 = ceq_r(and_r(v1714, splat(v1700 as u32)), splat(v1700 as u32));
																			v1723 = bsl_r(v1706, orr_r(v1708, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1716, ceq_r(and_r(v1714, splat(v1701 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1707 as u32) % 32) as i32))); r += 1; } R(_o) })), v1708);
																			v1724 = bic_r(v1706, v439);
																			v1725 = any(&v1724);
																			if v1725 {
																				v1732 = v1707.wrapping_add(1u32);
																				if v1725 {
																					if ((v1732 < 32u32)) {
																						v1739 = ((v1732 as u64)).wrapping_mul(4u64);
																						v2160 = v1739.wrapping_shl(5u64 as u32);
																						v1741 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2160 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v1742 = and_r(v1741, splat(255u32 as u32));
																						v1744 = ceq_r(and_r(v1742, splat(v1700 as u32)), splat(v1700 as u32));
																						v1751 = bsl_r(v1724, orr_r(v1723, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1744, ceq_r(and_r(v1742, splat(v1701 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1732 as u32) % 32) as i32))); r += 1; } R(_o) })), v1723);
																						if v1725 {
																							v1754 = v1732.wrapping_add(1u32);
																							if v1725 {
																								if ((v1754 < 32u32)) {
																									v1761 = ((v1754 as u64)).wrapping_mul(4u64);
																									v2162 = v1761.wrapping_shl(5u64 as u32);
																									v1763 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2162 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v1764 = and_r(v1763, splat(255u32 as u32));
																									v1766 = ceq_r(and_r(v1764, splat(v1700 as u32)), splat(v1700 as u32));
																									v1773 = bsl_r(v1724, orr_r(v1751, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1766, ceq_r(and_r(v1764, splat(v1701 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1754 as u32) % 32) as i32))); r += 1; } R(_o) })), v1723);
																									if v1725 {
																										v1776 = v1754.wrapping_add(1u32);
																										if v1725 {
																											if ((v1776 < 32u32)) {
																												v1783 = ((v1776 as u64)).wrapping_mul(4u64);
																												v2164 = v1783.wrapping_shl(5u64 as u32);
																												v1785 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																												v1786 = and_r(v1785, splat(255u32 as u32));
																												v1788 = ceq_r(and_r(v1786, splat(v1700 as u32)), splat(v1700 as u32));
																												v1795 = bsl_r(v1724, orr_r(v1773, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1788, ceq_r(and_r(v1786, splat(v1701 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1776 as u32) % 32) as i32))); r += 1; } R(_o) })), v1723);
																												if v1725 {
																													v1798 = v1776.wrapping_add(1u32);
																													if v1725 {
																														if ((v1798 < 32u32)) {
																															(v1706, v1707, v1708) = (v1724, v1798, v1795);
																															continue 'l161;
																														} else {
																															v1727 = v1795;
																															break 'b162;
																														}
																													} else {
																														v1727 = v1795;
																														break 'b162;
																													}
																												} else {
																													v1727 = v1795;
																													break 'b162;
																												}
																											} else {
																												v1727 = v1773;
																												break 'b162;
																											}
																										} else {
																											v1727 = v1773;
																											break 'b162;
																										}
																									} else {
																										v1727 = v1773;
																										break 'b162;
																									}
																								} else {
																									v1727 = v1751;
																									break 'b162;
																								}
																							} else {
																								v1727 = v1751;
																								break 'b162;
																							}
																						} else {
																							v1727 = v1751;
																							break 'b162;
																						}
																					} else {
																						v1727 = v1723;
																						break 'b162;
																					}
																				} else {
																					v1727 = v1723;
																					break 'b162;
																				}
																			} else {
																				v1727 = v1723;
																				break 'b162;
																			}
																		}
																	} else {
																		v1727 = splat(0u32 as u32);
																		break 'b162;
																	}
																}
																v1728 = bic_r(v1502, v439);
																(v1524, v1525) = (v1728, v1727);
																break 'b144;
															} else {
																if ((v1508 == 18u32)) {
																	'b180: {
																		v1806 = any(&v1502);
																		if v1806 {
																			(v1810, v1811, v1812) = (v1502, 0u32, splat(0u32 as u32));
																			'l179: loop {
																				v1814 = { let c0: R<8> = add_r(v435, splat(v1811 as u32)); b2_tape_next(cx, fp.wrapping_add(51712), v1810[0], v1810[1], v1810[2], v1810[3], v1810[4], v1810[5], v1810[6], v1810[7], v191, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																				v1819 = bsl_r(v1810, orr_r(v1812, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cne_r(v1814, splat(4294967295u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1811 as u32) % 32) as i32))); r += 1; } R(_o) })), v1812);
																				v1820 = bic_r(v1810, v439);
																				v1821 = any(&v1820);
																				if v1821 {
																					v1828 = v1811.wrapping_add(1u32);
																					if v1821 {
																						if ((v1828 < 32u32)) {
																							(v1810, v1811, v1812) = (v1820, v1828, v1819);
																							continue 'l179;
																						} else {
																							v1823 = v1819;
																							break 'b180;
																						}
																					} else {
																						v1823 = v1819;
																						break 'b180;
																					}
																				} else {
																					v1823 = v1819;
																					break 'b180;
																				}
																			}
																		} else {
																			v1823 = splat(0u32 as u32);
																			break 'b180;
																		}
																	}
																	v1824 = bic_r(v1502, v439);
																	(v1524, v1525) = (v1824, v1823);
																	break 'b144;
																} else {
																	if ((v1508 == 19u32)) {
																		'b200: {
																			v1836 = any(&v1502);
																			if v1836 {
																				(v1840, v1841, v1842) = (v1502, 0u32, splat(0u32 as u32));
																				'l199: loop {
																					v1844 = { let c0: R<8> = add_r(v435, splat(v1841 as u32)); b3_tape_size(cx, fp.wrapping_add(51712), v1840[0], v1840[1], v1840[2], v1840[3], v1840[4], v1840[5], v1840[6], v1840[7], v191, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																					v1849 = bsl_r(v1840, orr_r(v1842, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cgt_r(v1844, splat(1u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1841 as u32) % 32) as i32))); r += 1; } R(_o) })), v1842);
																					v1850 = bic_r(v1840, v439);
																					v1851 = any(&v1850);
																					if v1851 {
																						v1858 = v1841.wrapping_add(1u32);
																						if v1851 {
																							if ((v1858 < 32u32)) {
																								(v1840, v1841, v1842) = (v1850, v1858, v1849);
																								continue 'l199;
																							} else {
																								v1853 = v1849;
																								break 'b200;
																							}
																						} else {
																							v1853 = v1849;
																							break 'b200;
																						}
																					} else {
																						v1853 = v1849;
																						break 'b200;
																					}
																				}
																			} else {
																				v1853 = splat(0u32 as u32);
																				break 'b200;
																			}
																		}
																		v1854 = bic_r(v1502, v439);
																		(v1524, v1525) = (v1854, v1853);
																		break 'b144;
																	} else {
																		if ((v1508 == 21u32)) {
																			'b221: {
																				v1866 = any(&v1502);
																				if v1866 {
																					(v1870, v1871, v1872) = (v1502, 0u32, splat(0u32 as u32));
																					'l220: loop {
																						v1873 = add_r(v435, splat(v1871 as u32));
																						v1874 = b4_tape_end_of(cx, fp.wrapping_add(51712), v1870[0], v1870[1], v1870[2], v1870[3], v1870[4], v1870[5], v1870[6], v1870[7], v191, v1873[0], v1873[1], v1873[2], v1873[3], v1873[4], v1873[5], v1873[6], v1873[7]);
																						v1875 = b5_tape_first_child(cx, fp.wrapping_add(51712), v1870[0], v1870[1], v1870[2], v1870[3], v1870[4], v1870[5], v1870[6], v1870[7], v191, v1873[0], v1873[1], v1873[2], v1873[3], v1873[4], v1873[5], v1873[6], v1873[7]);
																						(v1882, v1883, v1884, v1885) = (v1870, v1875, splat(if false { u32::MAX } else { 0 }), v30);
																						'l242: loop {
																							'b279: {
																								v1886 = any(&v1882);
																								if v1886 {
																									v1897 = cne_r(v1883, splat(4294967295u32 as u32));
																									v1898 = and_r(v1882, v1897);
																									v1899 = any(&v1898);
																									if v1899 {
																										v1902 = b6_tape_flags(cx, fp.wrapping_add(51712), v1898[0], v1898[1], v1898[2], v1898[3], v1898[4], v1898[5], v1898[6], v1898[7], v191, v1883[0], v1883[1], v1883[2], v1883[3], v1883[4], v1883[5], v1883[6], v1883[7]);
																										v1905 = cne_r(and_r(v1902, splat(1u32 as u32)), splat(0u32 as u32));
																										v1906 = and_r(v1898, v1905);
																										v1907 = bsl_r(v1906, splat(if true { u32::MAX } else { 0 }), v1884);
																										v1908 = orr_r(v1885, v1906);
																										v1909 = bic_r(v1898, v1908);
																										v1910 = bic_r(v1909, v439);
																										v1911 = any(&v1910);
																										if v1911 {
																											v1914 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1910[0], v1910[1], v1910[2], v1910[3], v1910[4], v1910[5], v1910[6], v1910[7], v191, v1883[0], v1883[1], v1883[2], v1883[3], v1883[4], v1883[5], v1883[6], v1883[7], v1874[0], v1874[1], v1874[2], v1874[3], v1874[4], v1874[5], v1874[6], v1874[7]);
																											(v1882, v1883, v1884, v1885) = (v1910, v1914, v1907, v1908);
																											continue 'l242;
																										} else {
																											v1888 = v1907;
																											break 'b279;
																										}
																									} else {
																										v1888 = v1884;
																										break 'b279;
																									}
																								} else {
																									v1888 = v1884;
																									break 'b279;
																								}
																							}
																							v1889 = bic_r(v1870, v439);
																							v1893 = bsl_r(v1889, orr_r(v1872, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1888, splat(1)).0[r], vdupq_n_s32((((v1871 as u32) % 32) as i32))); r += 1; } R(_o) })), v1872);
																							v1894 = any(&v1889);
																							if v1894 {
																								v1917 = v1871.wrapping_add(1u32);
																								if v1894 {
																									if ((v1917 < 32u32)) {
																										(v1870, v1871, v1872) = (v1889, v1917, v1893);
																										continue 'l220;
																									} else {
																										v1877 = v1893;
																										break 'b221;
																									}
																								} else {
																									v1877 = v1893;
																									break 'b221;
																								}
																							} else {
																								v1877 = v1893;
																								break 'b221;
																							}
																						}
																					}
																				} else {
																					v1877 = splat(0u32 as u32);
																					break 'b221;
																				}
																			}
																			v1878 = bic_r(v1502, v439);
																			(v1524, v1525) = (v1878, v1877);
																			break 'b144;
																		} else {
																			if ((v1508 == 22u32)) {
																				'b244: {
																					v1925 = any(&v1502);
																					if v1925 {
																						(v1929, v1930, v1931) = (v1502, 0u32, splat(0u32 as u32));
																						'l243: loop {
																							v1932 = add_r(v435, splat(v1930 as u32));
																							v1933 = b8_tape_siblings_end(cx, fp.wrapping_add(51712), v1929[0], v1929[1], v1929[2], v1929[3], v1929[4], v1929[5], v1929[6], v1929[7], v191, v1932[0], v1932[1], v1932[2], v1932[3], v1932[4], v1932[5], v1932[6], v1932[7]);
																							v1934 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1929[0], v1929[1], v1929[2], v1929[3], v1929[4], v1929[5], v1929[6], v1929[7], v191, v1932[0], v1932[1], v1932[2], v1932[3], v1932[4], v1932[5], v1932[6], v1932[7], v1933[0], v1933[1], v1933[2], v1933[3], v1933[4], v1933[5], v1933[6], v1933[7]);
																							(v1941, v1942, v1943, v1944) = (v1929, v1934, splat(if false { u32::MAX } else { 0 }), v30);
																							'l262: loop {
																								'b304: {
																									v1945 = any(&v1941);
																									if v1945 {
																										v1956 = cne_r(v1942, splat(4294967295u32 as u32));
																										v1957 = and_r(v1941, v1956);
																										v1958 = any(&v1957);
																										if v1958 {
																											v1961 = b6_tape_flags(cx, fp.wrapping_add(51712), v1957[0], v1957[1], v1957[2], v1957[3], v1957[4], v1957[5], v1957[6], v1957[7], v191, v1942[0], v1942[1], v1942[2], v1942[3], v1942[4], v1942[5], v1942[6], v1942[7]);
																											v1964 = cne_r(and_r(v1961, splat(1u32 as u32)), splat(0u32 as u32));
																											v1965 = and_r(v1957, v1964);
																											v1966 = bsl_r(v1965, splat(if true { u32::MAX } else { 0 }), v1943);
																											v1967 = orr_r(v1944, v1965);
																											v1968 = bic_r(v1957, v1967);
																											v1969 = bic_r(v1968, v439);
																											v1970 = any(&v1969);
																											if v1970 {
																												v1973 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1969[0], v1969[1], v1969[2], v1969[3], v1969[4], v1969[5], v1969[6], v1969[7], v191, v1942[0], v1942[1], v1942[2], v1942[3], v1942[4], v1942[5], v1942[6], v1942[7], v1933[0], v1933[1], v1933[2], v1933[3], v1933[4], v1933[5], v1933[6], v1933[7]);
																												(v1941, v1942, v1943, v1944) = (v1969, v1973, v1966, v1967);
																												continue 'l262;
																											} else {
																												v1947 = v1966;
																												break 'b304;
																											}
																										} else {
																											v1947 = v1943;
																											break 'b304;
																										}
																									} else {
																										v1947 = v1943;
																										break 'b304;
																									}
																								}
																								v1948 = bic_r(v1929, v439);
																								v1952 = bsl_r(v1948, orr_r(v1931, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1947, splat(1)).0[r], vdupq_n_s32((((v1930 as u32) % 32) as i32))); r += 1; } R(_o) })), v1931);
																								v1953 = any(&v1948);
																								if v1953 {
																									v1976 = v1930.wrapping_add(1u32);
																									if v1953 {
																										if ((v1976 < 32u32)) {
																											(v1929, v1930, v1931) = (v1948, v1976, v1952);
																											continue 'l243;
																										} else {
																											v1936 = v1952;
																											break 'b244;
																										}
																									} else {
																										v1936 = v1952;
																										break 'b244;
																									}
																								} else {
																									v1936 = v1952;
																									break 'b244;
																								}
																							}
																						}
																					} else {
																						v1936 = splat(0u32 as u32);
																						break 'b244;
																					}
																				}
																				v1937 = bic_r(v1502, v439);
																				(v1524, v1525) = (v1937, v1936);
																				break 'b144;
																			} else {
																				'b246: {
																					v1927 = any(&v1502);
																					if v1927 {
																						(v1984, v1985, v1986) = (v1502, 0u32, splat(0u32 as u32));
																						'l245: loop {
																							'b283: {
																								v1987 = fla((fp as u64).wrapping_add(44032), 4);
																								v1989 = ((v1985 as u64)).wrapping_mul(4u64);
																								v2166 = v1989.wrapping_shl(5u64 as u32);
																								v1991 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2166 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1993 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1991.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1995 = cne_r(v1993, splat(0u32 as u32));
																								v1996 = and_r(v1984, v1995);
																								v1997 = any(&v1996);
																								if v1997 {
																									v2004 = fla((fp as u64).wrapping_add(35840), 4);
																									v2168 = v1989.wrapping_shl(5u64 as u32);
																									v2006 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2168 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v2009 = add64(splat64(v449 as u64), mul64(cat_w(v2006, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
																									(v2016, v2017, v2018, v2019) = (v1996, 0u32, splat(if false { u32::MAX } else { 0 }), v30);
																									'l282: loop {
																										'b329: {
																											v2020 = any(&v2016);
																											if v2020 {
																												v2030 = clt_r(splat(v2017 as u32), v1993);
																												v2031 = and_r(v2016, v2030);
																												v2032 = any(&v2031);
																												if v2032 {
																													v2035 = add64(v2009, splat64(8u64 as u64));
																													v2037 = ((v2017 as u64)).wrapping_mul(2u64);
																													v2039 = ld_u16((0u64.wrapping_add((v449 as u64)).wrapping_add(8u64).wrapping_add((v2037 as u64))) as *const u8, ix_on(v2031, v2006), 24);
																													v2040 = v2039;
																													v2042 = ceq_r(v2040, splat(v1509 as u32));
																													v2043 = and_r(v2031, v2042);
																													v2044 = bsl_r(v2043, splat(if true { u32::MAX } else { 0 }), v2018);
																													v2045 = orr_r(v2019, v2043);
																													v2046 = bic_r(v2031, v2045);
																													v2047 = bic_r(v2046, v439);
																													v2049 = cgt_r(v2040, splat(v1509 as u32));
																													v2050 = and_r(v2047, v2049);
																													v2051 = orr_r(v2045, v2050);
																													v2052 = bic_r(v2031, v2051);
																													v2053 = bic_r(v2052, v439);
																													v2054 = any(&v2053);
																													if v2054 {
																														v2057 = v2017.wrapping_add(1u32);
																														(v2016, v2017, v2018, v2019) = (v2053, v2057, v2044, v2051);
																														continue 'l282;
																													} else {
																														v2022 = v2044;
																														break 'b329;
																													}
																												} else {
																													v2022 = v2018;
																													break 'b329;
																												}
																											} else {
																												v2022 = v2018;
																												break 'b329;
																											}
																										}
																										v2023 = bic_r(v1996, v439);
																										v2027 = bsl_r(v2023, orr_r(v1986, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v2022, splat(1)).0[r], vdupq_n_s32((((v1985 as u32) % 32) as i32))); r += 1; } R(_o) })), v1986);
																										v2012 = v2027;
																										break 'b283;
																									}
																								} else {
																									v2012 = v1986;
																									break 'b283;
																								}
																							}
																							v2013 = bic_r(v1984, v439);
																							v2014 = any(&v2013);
																							if v2014 {
																								v2060 = v1985.wrapping_add(1u32);
																								if v2014 {
																									if ((v2060 < 32u32)) {
																										(v1984, v1985, v1986) = (v2013, v2060, v2012);
																										continue 'l245;
																									} else {
																										v1999 = v2012;
																										break 'b246;
																									}
																								} else {
																									v1999 = v2012;
																									break 'b246;
																								}
																							} else {
																								v1999 = v2012;
																								break 'b246;
																							}
																						}
																					} else {
																						v1999 = splat(0u32 as u32);
																						break 'b246;
																					}
																				}
																				v2000 = bic_r(v1502, v439);
																				(v1524, v1525) = (v2000, v1999);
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
													v1526 = any(&v1524);
													if v1526 {
														v2069 = v1503.wrapping_mul(v73).wrapping_add(v257);
														stj_u32(v1524, v1525, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((v2069 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_sub((v257 as u64)))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
														break 'b174;
													} else {
														break 'b174;
													}
												}
												v1517 = bic_r(v1502, v439);
												v1518 = any(&v1517);
												if v1518 {
													v2077 = v1503.wrapping_add(1u32);
													if v1518 {
														if ((v2077 < v71)) {
															(v1502, v1503) = (v1517, v2077);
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
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: u64;
	let mut v197: u32;
	let mut v202: bool;
	let mut v215: u64;
	let mut v216: u64;
	let mut v218: u32;
	let mut v220: u64;
	let mut v224: R<8>;
	let mut v225: u64;
	let mut v204: R<8>;
	let mut v205: u32;
	let mut v207: R<8>;
	let mut v208: R<8>;
	let mut v209: u32;
	let mut v210: u32;
	let mut v212: R<8>;
	let mut v226: bool;
	let mut v230: u64;
	let mut v257: u64;
	let mut v259: u32;
	let mut v231: u32;
	let mut v233: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v239: u64;
	let mut v240: u64;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u32;
	let mut v251: u32;
	let mut v253: R<8>;
	let mut v254: R<8>;
	let mut v255: bool;
	let mut v264: u64;
	let mut v265: u64;
	let mut v267: u32;
	let mut v270: u64;
	let mut v274: R<8>;
	let mut v275: u64;
	let mut v425: R<8>;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: R<8>;
	let mut v430: R<8>;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v433: R<8>;
	let mut v434: bool;
	let mut v276: bool;
	let mut v278: u64;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u32;
	let mut v442: u64;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v447: R<8>;
	let mut v448: bool;
	let mut v281: u64;
	let mut v283: u32;
	let mut v451: u32;
	let mut v453: R<8>;
	let mut v456: R<8>;
	let mut v288: u64;
	let mut v289: u64;
	let mut v291: u32;
	let mut v294: u64;
	let mut v298: R<8>;
	let mut v299: u64;
	let mut v458: i32;
	let mut v300: bool;
	let mut v302: u64;
	let mut v462: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v469: R<8>;
	let mut v470: R<8>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v471: bool;
	let mut v312: u64;
	let mut v313: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v322: R<8>;
	let mut v323: u64;
	let mut v473: R<8>;
	let mut v474: u32;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v478: u32;
	let mut v479: u32;
	let mut v480: u32;
	let mut v482: R<8>;
	let mut v496: R<8>;
	let mut v324: bool;
	let mut v326: u64;
	let mut v487: R<8>;
	let mut v488: u32;
	let mut v497: R<8>;
	let mut v498: bool;
	let mut v329: u64;
	let mut v331: u32;
	let mut v492: u32;
	let mut v493: u32;
	let mut v528: bool;
	let mut v336: u64;
	let mut v337: u64;
	let mut v339: u32;
	let mut v342: u64;
	let mut v346: R<8>;
	let mut v347: u64;
	let mut v531: R<8>;
	let mut v533: i32;
	let mut v534: bool;
	let mut v537: R<8>;
	let mut v348: bool;
	let mut v350: u64;
	let mut v505: R<8>;
	let mut v506: bool;
	let mut v548: u32;
	let mut v541: u64;
	let mut v546: u32;
	let mut v538: bool;
	let mut v353: u64;
	let mut v355: u32;
	let mut v520: u32;
	let mut v360: u64;
	let mut v361: u64;
	let mut v363: u32;
	let mut v366: u64;
	let mut v370: R<8>;
	let mut v371: u64;
	let mut v517: R<8>;
	let mut v558: u32;
	let mut v551: u64;
	let mut v556: u32;
	let mut v1495: R<8>;
	let mut v1496: u32;
	let mut v372: bool;
	let mut v374: u64;
	let mut v559: R<8>;
	let mut v560: bool;
	let mut v1500: u32;
	let mut v1501: u32;
	let mut v1502: u32;
	let mut v377: u64;
	let mut v379: u32;
	let mut v570: u32;
	let mut v563: u64;
	let mut v568: u32;
	let mut v1513: bool;
	let mut v384: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v390: u64;
	let mut v394: R<8>;
	let mut v395: u64;
	let mut v571: R<8>;
	let mut v1521: R<8>;
	let mut v1522: u32;
	let mut v1523: R<8>;
	let mut v1538: R<8>;
	let mut v1605: bool;
	let mut v396: bool;
	let mut v398: u64;
	let mut v581: u32;
	let mut v574: u64;
	let mut v579: u32;
	let mut v1524: R<16>;
	let mut v1526: u64;
	let mut v2135: u64;
	let mut v1528: R<8>;
	let mut v1534: R<8>;
	let mut v1535: R<8>;
	let mut v1536: bool;
	let mut v1539: R<8>;
	let mut v1517: R<8>;
	let mut v1518: R<8>;
	let mut v1609: R<8>;
	let mut v1610: u32;
	let mut v1611: R<8>;
	let mut v1626: R<8>;
	let mut v1693: u32;
	let mut v1694: u32;
	let mut v1695: bool;
	let mut v401: u64;
	let mut v403: u32;
	let mut v582: R<8>;
	let mut v584: R<8>;
	let mut v1543: u32;
	let mut v1519: bool;
	let mut v1612: R<16>;
	let mut v1614: u64;
	let mut v2143: u64;
	let mut v1616: R<8>;
	let mut v1622: R<8>;
	let mut v1623: R<8>;
	let mut v1624: bool;
	let mut v1627: R<8>;
	let mut v1699: R<8>;
	let mut v1700: u32;
	let mut v1701: R<8>;
	let mut v1720: R<8>;
	let mut v1799: bool;
	let mut v408: u64;
	let mut v409: u64;
	let mut v411: u32;
	let mut v414: u64;
	let mut v418: R<8>;
	let mut v419: u64;
	let mut v586: R<8>;
	let mut v587: u32;
	let mut v2062: u32;
	let mut v1631: u32;
	let mut v1702: R<16>;
	let mut v1704: u64;
	let mut v2151: u64;
	let mut v1706: R<8>;
	let mut v1707: R<8>;
	let mut v1709: R<8>;
	let mut v1716: R<8>;
	let mut v1717: R<8>;
	let mut v1718: bool;
	let mut v1721: R<8>;
	let mut v1803: R<8>;
	let mut v1804: u32;
	let mut v1805: R<8>;
	let mut v1816: R<8>;
	let mut v1829: bool;
	let mut v420: u64;
	let mut v422: u64;
	let mut v588: u64;
	let mut v589: R<16>;
	let mut v590: u32;
	let mut v591: u64;
	let mut v592: R<16>;
	let mut v593: bool;
	let mut v595: R<8>;
	let mut v596: bool;
	let mut v1550: u64;
	let mut v2137: u64;
	let mut v1552: R<8>;
	let mut v1558: R<8>;
	let mut v1510: R<8>;
	let mut v1511: bool;
	let mut v1725: u32;
	let mut v1807: R<8>;
	let mut v1812: R<8>;
	let mut v1813: R<8>;
	let mut v1814: bool;
	let mut v1817: R<8>;
	let mut v1833: R<8>;
	let mut v1834: u32;
	let mut v1835: R<8>;
	let mut v1846: R<8>;
	let mut v1859: bool;
	let mut v602: R<8>;
	let mut v603: R<16>;
	let mut v606: R<16>;
	let mut v1381: R<8>;
	let mut v1382: u32;
	let mut v1561: u32;
	let mut v2070: u32;
	let mut v1638: u64;
	let mut v2145: u64;
	let mut v1640: R<8>;
	let mut v1646: R<8>;
	let mut v1821: u32;
	let mut v1837: R<8>;
	let mut v1842: R<8>;
	let mut v1843: R<8>;
	let mut v1844: bool;
	let mut v1847: R<8>;
	let mut v1863: R<8>;
	let mut v1864: u32;
	let mut v1865: R<8>;
	let mut v1870: R<8>;
	let mut v1918: bool;
	let mut v1920: bool;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v610: R<8>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v615: R<8>;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v621: R<8>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v629: bool;
	let mut v1383: R<16>;
	let mut v1385: u64;
	let mut v2111: u64;
	let mut v1387: R<8>;
	let mut v1392: R<16>;
	let mut v1393: R<16>;
	let mut v2113: u64;
	let mut v1394: R<16>;
	let mut v1397: R<16>;
	let mut v2115: u64;
	let mut v1398: R<16>;
	let mut v1402: R<8>;
	let mut v1403: bool;
	let mut v1405: R<8>;
	let mut v1649: u32;
	let mut v1732: u64;
	let mut v2153: u64;
	let mut v1734: R<8>;
	let mut v1735: R<8>;
	let mut v1737: R<8>;
	let mut v1744: R<8>;
	let mut v1851: u32;
	let mut v1866: R<8>;
	let mut v1867: R<8>;
	let mut v1868: R<8>;
	let mut v1875: R<8>;
	let mut v1876: R<8>;
	let mut v1877: R<8>;
	let mut v1878: R<8>;
	let mut v1871: R<8>;
	let mut v1922: R<8>;
	let mut v1923: u32;
	let mut v1924: R<8>;
	let mut v1929: R<8>;
	let mut v1977: R<8>;
	let mut v1978: u32;
	let mut v1979: R<8>;
	let mut v1992: R<8>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: bool;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v1409: u32;
	let mut v1568: u64;
	let mut v2139: u64;
	let mut v1570: R<8>;
	let mut v1576: R<8>;
	let mut v1747: u32;
	let mut v1879: bool;
	let mut v1925: R<8>;
	let mut v1926: R<8>;
	let mut v1927: R<8>;
	let mut v1934: R<8>;
	let mut v1935: R<8>;
	let mut v1936: R<8>;
	let mut v1937: R<8>;
	let mut v1930: R<8>;
	let mut v1980: R<16>;
	let mut v1982: u64;
	let mut v2159: u64;
	let mut v1984: R<8>;
	let mut v1986: R<8>;
	let mut v1988: R<8>;
	let mut v1989: R<8>;
	let mut v1990: bool;
	let mut v1993: R<8>;
	let mut v680: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v691: R<8>;
	let mut v683: R<8>;
	let mut v641: R<16>;
	let mut v643: u64;
	let mut v2079: u64;
	let mut v648: u64;
	let mut v2081: u64;
	let mut v653: u64;
	let mut v2083: u64;
	let mut v658: u64;
	let mut v2085: u64;
	let mut v677: R<8>;
	let mut v678: bool;
	let mut v1579: u32;
	let mut v1656: u64;
	let mut v2147: u64;
	let mut v1658: R<8>;
	let mut v1664: R<8>;
	let mut v1890: R<8>;
	let mut v1891: R<8>;
	let mut v1892: bool;
	let mut v1881: R<8>;
	let mut v1938: bool;
	let mut v1997: R<16>;
	let mut v2161: u64;
	let mut v1999: R<8>;
	let mut v2002: R<16>;
	let mut v2009: R<8>;
	let mut v2010: u32;
	let mut v2011: R<8>;
	let mut v2012: R<8>;
	let mut v2005: R<8>;
	let mut v692: bool;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v687: bool;
	let mut v785: u32;
	let mut v1416: u64;
	let mut v2117: u64;
	let mut v1418: R<8>;
	let mut v1423: R<16>;
	let mut v2119: u64;
	let mut v1424: R<16>;
	let mut v2121: u64;
	let mut v1427: R<16>;
	let mut v1431: R<8>;
	let mut v1432: bool;
	let mut v1667: u32;
	let mut v1754: u64;
	let mut v2155: u64;
	let mut v1756: R<8>;
	let mut v1757: R<8>;
	let mut v1759: R<8>;
	let mut v1766: R<8>;
	let mut v1895: R<8>;
	let mut v1898: R<8>;
	let mut v1899: R<8>;
	let mut v1900: R<8>;
	let mut v1901: R<8>;
	let mut v1902: R<8>;
	let mut v1903: R<8>;
	let mut v1904: bool;
	let mut v1882: R<8>;
	let mut v1886: R<8>;
	let mut v1887: bool;
	let mut v1949: R<8>;
	let mut v1950: R<8>;
	let mut v1951: bool;
	let mut v1940: R<8>;
	let mut v2013: bool;
	let mut v2006: R<8>;
	let mut v2007: bool;
	let mut v694: R<8>;
	let mut v695: u32;
	let mut v697: R<8>;
	let mut v698: R<8>;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: u32;
	let mut v702: R<8>;
	let mut v703: R<8>;
	let mut v705: R<8>;
	let mut v708: R<8>;
	let mut v717: R<8>;
	let mut v718: R<8>;
	let mut v719: R<8>;
	let mut v711: R<8>;
	let mut v1435: u32;
	let mut v1586: u64;
	let mut v2141: u64;
	let mut v1588: R<8>;
	let mut v1594: R<8>;
	let mut v1769: u32;
	let mut v1907: R<8>;
	let mut v1910: u32;
	let mut v1954: R<8>;
	let mut v1957: R<8>;
	let mut v1958: R<8>;
	let mut v1959: R<8>;
	let mut v1960: R<8>;
	let mut v1961: R<8>;
	let mut v1962: R<8>;
	let mut v1963: bool;
	let mut v1941: R<8>;
	let mut v1945: R<8>;
	let mut v1946: bool;
	let mut v2023: R<8>;
	let mut v2024: R<8>;
	let mut v2025: bool;
	let mut v2015: R<8>;
	let mut v2053: u32;
	let mut v720: bool;
	let mut v713: R<8>;
	let mut v714: R<8>;
	let mut v715: bool;
	let mut v791: u64;
	let mut v792: u32;
	let mut v793: u64;
	let mut v794: R<16>;
	let mut v1597: u32;
	let mut v1674: u64;
	let mut v2149: u64;
	let mut v1676: R<8>;
	let mut v1682: R<8>;
	let mut v1966: R<8>;
	let mut v1969: u32;
	let mut v2028: R<16>;
	let mut v2030: u64;
	let mut v2032: R<8>;
	let mut v2033: R<8>;
	let mut v2035: R<8>;
	let mut v2036: R<8>;
	let mut v2037: R<8>;
	let mut v2038: R<8>;
	let mut v2039: R<8>;
	let mut v2040: R<8>;
	let mut v2042: R<8>;
	let mut v2043: R<8>;
	let mut v2044: R<8>;
	let mut v2045: R<8>;
	let mut v2046: R<8>;
	let mut v2047: bool;
	let mut v2016: R<8>;
	let mut v2020: R<8>;
	let mut v722: R<8>;
	let mut v723: u32;
	let mut v725: R<8>;
	let mut v726: R<8>;
	let mut v727: u32;
	let mut v728: u32;
	let mut v729: u32;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v733: R<8>;
	let mut v736: R<8>;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v747: R<8>;
	let mut v739: R<8>;
	let mut v799: R<8>;
	let mut v800: R<16>;
	let mut v803: R<16>;
	let mut v1442: u64;
	let mut v2123: u64;
	let mut v1444: R<8>;
	let mut v1449: R<16>;
	let mut v2125: u64;
	let mut v1450: R<16>;
	let mut v2127: u64;
	let mut v1453: R<16>;
	let mut v1457: R<8>;
	let mut v1458: bool;
	let mut v1685: u32;
	let mut v1776: u64;
	let mut v2157: u64;
	let mut v1778: R<8>;
	let mut v1779: R<8>;
	let mut v1781: R<8>;
	let mut v1788: R<8>;
	let mut v2050: u32;
	let mut v748: bool;
	let mut v741: R<8>;
	let mut v742: R<8>;
	let mut v743: bool;
	let mut v804: R<8>;
	let mut v805: R<8>;
	let mut v807: R<8>;
	let mut v809: R<8>;
	let mut v810: R<8>;
	let mut v812: R<8>;
	let mut v813: R<8>;
	let mut v814: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v818: R<8>;
	let mut v820: R<8>;
	let mut v821: R<8>;
	let mut v824: R<8>;
	let mut v825: R<8>;
	let mut v826: bool;
	let mut v1461: u32;
	let mut v1791: u32;
	let mut v750: R<8>;
	let mut v751: u32;
	let mut v753: R<8>;
	let mut v754: R<8>;
	let mut v755: u32;
	let mut v756: u32;
	let mut v757: u32;
	let mut v758: R<8>;
	let mut v759: R<8>;
	let mut v761: R<8>;
	let mut v764: R<8>;
	let mut v767: R<8>;
	let mut v768: R<8>;
	let mut v769: R<8>;
	let mut v829: R<8>;
	let mut v830: R<8>;
	let mut v831: bool;
	let mut v834: R<8>;
	let mut v835: R<8>;
	let mut v836: R<8>;
	let mut v837: R<8>;
	let mut v770: bool;
	let mut v876: R<8>;
	let mut v885: R<8>;
	let mut v886: R<8>;
	let mut v887: R<8>;
	let mut v879: R<8>;
	let mut v839: u64;
	let mut v2087: u64;
	let mut v844: u64;
	let mut v2089: u64;
	let mut v849: u64;
	let mut v2091: u64;
	let mut v854: u64;
	let mut v2093: u64;
	let mut v873: R<8>;
	let mut v874: bool;
	let mut v1468: u64;
	let mut v2129: u64;
	let mut v1470: R<8>;
	let mut v1475: R<16>;
	let mut v2131: u64;
	let mut v1476: R<16>;
	let mut v2133: u64;
	let mut v1479: R<16>;
	let mut v1483: R<8>;
	let mut v1484: bool;
	let mut v772: R<8>;
	let mut v773: u32;
	let mut v775: R<8>;
	let mut v776: R<8>;
	let mut v777: u32;
	let mut v778: u32;
	let mut v779: u32;
	let mut v780: R<8>;
	let mut v781: R<8>;
	let mut v783: R<8>;
	let mut v888: bool;
	let mut v881: R<8>;
	let mut v882: R<8>;
	let mut v883: bool;
	let mut v981: u32;
	let mut v1487: u32;
	let mut v890: R<8>;
	let mut v891: u32;
	let mut v893: R<8>;
	let mut v894: R<8>;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: u32;
	let mut v898: R<8>;
	let mut v899: R<8>;
	let mut v901: R<8>;
	let mut v904: R<8>;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v915: R<8>;
	let mut v907: R<8>;
	let mut v916: bool;
	let mut v909: R<8>;
	let mut v910: R<8>;
	let mut v911: bool;
	let mut v987: u64;
	let mut v988: u32;
	let mut v989: u64;
	let mut v990: R<16>;
	let mut v918: R<8>;
	let mut v919: u32;
	let mut v921: R<8>;
	let mut v922: R<8>;
	let mut v923: u32;
	let mut v924: u32;
	let mut v925: u32;
	let mut v926: R<8>;
	let mut v927: R<8>;
	let mut v929: R<8>;
	let mut v932: R<8>;
	let mut v941: R<8>;
	let mut v942: R<8>;
	let mut v943: R<8>;
	let mut v935: R<8>;
	let mut v995: R<8>;
	let mut v996: R<16>;
	let mut v999: R<16>;
	let mut v944: bool;
	let mut v937: R<8>;
	let mut v938: R<8>;
	let mut v939: bool;
	let mut v1000: R<8>;
	let mut v1001: R<8>;
	let mut v1003: R<8>;
	let mut v1005: R<8>;
	let mut v1006: R<8>;
	let mut v1008: R<8>;
	let mut v1009: R<8>;
	let mut v1010: R<8>;
	let mut v1012: R<8>;
	let mut v1013: R<8>;
	let mut v1014: R<8>;
	let mut v1016: R<8>;
	let mut v1017: R<8>;
	let mut v1020: R<8>;
	let mut v1021: R<8>;
	let mut v1022: bool;
	let mut v946: R<8>;
	let mut v947: u32;
	let mut v949: R<8>;
	let mut v950: R<8>;
	let mut v951: u32;
	let mut v952: u32;
	let mut v953: u32;
	let mut v954: R<8>;
	let mut v955: R<8>;
	let mut v957: R<8>;
	let mut v960: R<8>;
	let mut v963: R<8>;
	let mut v964: R<8>;
	let mut v965: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v1027: bool;
	let mut v1030: R<8>;
	let mut v1031: R<8>;
	let mut v1032: R<8>;
	let mut v1033: R<8>;
	let mut v966: bool;
	let mut v1072: R<8>;
	let mut v1081: R<8>;
	let mut v1082: R<8>;
	let mut v1083: R<8>;
	let mut v1075: R<8>;
	let mut v1035: u64;
	let mut v2095: u64;
	let mut v1040: u64;
	let mut v2097: u64;
	let mut v1045: u64;
	let mut v2099: u64;
	let mut v1050: u64;
	let mut v2101: u64;
	let mut v1069: R<8>;
	let mut v1070: bool;
	let mut v968: R<8>;
	let mut v969: u32;
	let mut v971: R<8>;
	let mut v972: R<8>;
	let mut v973: u32;
	let mut v974: u32;
	let mut v975: u32;
	let mut v976: R<8>;
	let mut v977: R<8>;
	let mut v979: R<8>;
	let mut v1084: bool;
	let mut v1077: R<8>;
	let mut v1078: R<8>;
	let mut v1079: bool;
	let mut v1177: u32;
	let mut v1086: R<8>;
	let mut v1087: u32;
	let mut v1089: R<8>;
	let mut v1090: R<8>;
	let mut v1091: u32;
	let mut v1092: u32;
	let mut v1093: u32;
	let mut v1094: R<8>;
	let mut v1095: R<8>;
	let mut v1097: R<8>;
	let mut v1100: R<8>;
	let mut v1109: R<8>;
	let mut v1110: R<8>;
	let mut v1111: R<8>;
	let mut v1103: R<8>;
	let mut v1112: bool;
	let mut v1105: R<8>;
	let mut v1106: R<8>;
	let mut v1107: bool;
	let mut v1183: u64;
	let mut v1184: u32;
	let mut v1185: u64;
	let mut v1186: R<16>;
	let mut v1114: R<8>;
	let mut v1115: u32;
	let mut v1117: R<8>;
	let mut v1118: R<8>;
	let mut v1119: u32;
	let mut v1120: u32;
	let mut v1121: u32;
	let mut v1122: R<8>;
	let mut v1123: R<8>;
	let mut v1125: R<8>;
	let mut v1128: R<8>;
	let mut v1137: R<8>;
	let mut v1138: R<8>;
	let mut v1139: R<8>;
	let mut v1131: R<8>;
	let mut v1191: R<8>;
	let mut v1192: R<16>;
	let mut v1195: R<16>;
	let mut v1140: bool;
	let mut v1133: R<8>;
	let mut v1134: R<8>;
	let mut v1135: bool;
	let mut v1196: R<8>;
	let mut v1197: R<8>;
	let mut v1199: R<8>;
	let mut v1201: R<8>;
	let mut v1202: R<8>;
	let mut v1204: R<8>;
	let mut v1205: R<8>;
	let mut v1206: R<8>;
	let mut v1208: R<8>;
	let mut v1209: R<8>;
	let mut v1210: R<8>;
	let mut v1212: R<8>;
	let mut v1213: R<8>;
	let mut v1216: R<8>;
	let mut v1217: R<8>;
	let mut v1218: bool;
	let mut v1142: R<8>;
	let mut v1143: u32;
	let mut v1145: R<8>;
	let mut v1146: R<8>;
	let mut v1147: u32;
	let mut v1148: u32;
	let mut v1149: u32;
	let mut v1150: R<8>;
	let mut v1151: R<8>;
	let mut v1153: R<8>;
	let mut v1156: R<8>;
	let mut v1159: R<8>;
	let mut v1160: R<8>;
	let mut v1161: R<8>;
	let mut v1221: R<8>;
	let mut v1222: R<8>;
	let mut v1223: bool;
	let mut v1226: R<8>;
	let mut v1227: R<8>;
	let mut v1228: R<8>;
	let mut v1229: R<8>;
	let mut v1162: bool;
	let mut v1268: R<8>;
	let mut v1277: R<8>;
	let mut v1278: R<8>;
	let mut v1279: R<8>;
	let mut v1271: R<8>;
	let mut v1231: u64;
	let mut v2103: u64;
	let mut v1236: u64;
	let mut v2105: u64;
	let mut v1241: u64;
	let mut v2107: u64;
	let mut v1246: u64;
	let mut v2109: u64;
	let mut v1265: R<8>;
	let mut v1266: bool;
	let mut v1164: R<8>;
	let mut v1165: u32;
	let mut v1167: R<8>;
	let mut v1168: R<8>;
	let mut v1169: u32;
	let mut v1170: u32;
	let mut v1171: u32;
	let mut v1172: R<8>;
	let mut v1173: R<8>;
	let mut v1175: R<8>;
	let mut v1280: bool;
	let mut v1273: R<8>;
	let mut v1274: R<8>;
	let mut v1275: bool;
	let mut v1373: u32;
	let mut v1282: R<8>;
	let mut v1283: u32;
	let mut v1285: R<8>;
	let mut v1286: R<8>;
	let mut v1287: u32;
	let mut v1288: u32;
	let mut v1289: u32;
	let mut v1290: R<8>;
	let mut v1291: R<8>;
	let mut v1293: R<8>;
	let mut v1296: R<8>;
	let mut v1305: R<8>;
	let mut v1306: R<8>;
	let mut v1307: R<8>;
	let mut v1299: R<8>;
	let mut v1308: bool;
	let mut v1301: R<8>;
	let mut v1302: R<8>;
	let mut v1303: bool;
	let mut v1310: R<8>;
	let mut v1311: u32;
	let mut v1313: R<8>;
	let mut v1314: R<8>;
	let mut v1315: u32;
	let mut v1316: u32;
	let mut v1317: u32;
	let mut v1318: R<8>;
	let mut v1319: R<8>;
	let mut v1321: R<8>;
	let mut v1324: R<8>;
	let mut v1333: R<8>;
	let mut v1334: R<8>;
	let mut v1335: R<8>;
	let mut v1327: R<8>;
	let mut v1336: bool;
	let mut v1329: R<8>;
	let mut v1330: R<8>;
	let mut v1331: bool;
	let mut v1338: R<8>;
	let mut v1339: u32;
	let mut v1341: R<8>;
	let mut v1342: R<8>;
	let mut v1343: u32;
	let mut v1344: u32;
	let mut v1345: u32;
	let mut v1346: R<8>;
	let mut v1347: R<8>;
	let mut v1349: R<8>;
	let mut v1352: R<8>;
	let mut v1355: R<8>;
	let mut v1356: R<8>;
	let mut v1357: R<8>;
	let mut v1358: bool;
	let mut v1360: R<8>;
	let mut v1361: u32;
	let mut v1363: R<8>;
	let mut v1364: R<8>;
	let mut v1365: u32;
	let mut v1366: u32;
	let mut v1367: u32;
	let mut v1368: R<8>;
	let mut v1369: R<8>;
	let mut v1371: R<8>;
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
				(v200, v201) = (v11, v11);
				'l20: loop {
					v202 = any(&v200);
					if v202 {
						v204 = iota(cx.lid0 % 32);
						v205 = (words8(v204)[first(&v200) & 31] as u32);
						v207 = ceq_r(v204, splat(v205 as u32));
						v208 = and_r(v200, v207);
						v209 = (words8(v149)[first(&v208) & 31] as u32);
						v210 = (words8(v104)[first(&v208) & 31] as u32);
						b12_label_leaves_mixed(cx, fp.wrapping_add(51712), v208[0], v208[1], v208[2], v208[3], v208[4], v208[5], v208[6], v208[7], v105, v209, v210);
						v212 = bic_r(v200, v208);
						(v200, v201) = (v212, v208);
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
						v187 = (fp as u64).wrapping_add(24576);
						v188 = (fp as u64).wrapping_add(51968);
						core::ptr::copy((v185 as u64) as *const u8, (v188 as u64) as *mut u8, 136);
						v190 = (fp as u64).wrapping_add(66816);
						core::ptr::copy((v185 as u64) as *const u8, (v190 as u64) as *mut u8, 136);
						v192 = (fp as u64).wrapping_add(66940);
						v193 = (((v192 as u64)) as *const u32).read_unaligned();
						v194 = v105.wrapping_add(64u64);
						v195 = (((v194 as u64)) as *const u64).read_unaligned();
						v197 = (((v195.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v197 == v193)) {
							v215 = (((v105 as u64)) as *const u64).read_unaligned();
							v216 = (((v194 as u64)) as *const u64).read_unaligned();
							v218 = (((v216.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v220 = v215.wrapping_sub(((v218 as u64)));
							(v224, v225) = (v30, v220);
							break 'b25;
						} else {
							if ((v197 == 0u32)) {
								v230 = 0u64;
								break 'b30;
							} else {
								(v224, v225) = (v11, v46);
								break 'b25;
							}
						}
					}
					v226 = any(&v224);
					if v226 {
						'b35: {
							v257 = (((v194 as u64)) as *const u64).read_unaligned();
							v259 = (((v257.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v259 == v193)) {
								v264 = (((v105.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v265 = (((v194 as u64)) as *const u64).read_unaligned();
								v267 = (((v265.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v270 = if any(&v224) { v264.wrapping_sub(((v267 as u64))) } else { v225 };
								(v274, v275) = (v30, v270);
								break 'b35;
							} else {
								if ((v259 == 0u32)) {
									v278 = if any(&v224) { 0u64 } else { v225 };
									v230 = v278;
									break 'b30;
								} else {
									(v274, v275) = (v224, v225);
									break 'b35;
								}
							}
						}
						v276 = any(&v274);
						if v276 {
							'b47: {
								v281 = (((v194 as u64)) as *const u64).read_unaligned();
								v283 = (((v281.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v283 == v193)) {
									v288 = (((v105.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v289 = (((v194 as u64)) as *const u64).read_unaligned();
									v291 = (((v289.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v294 = if any(&v274) { v288.wrapping_sub(((v291 as u64))) } else { v275 };
									(v298, v299) = (v30, v294);
									break 'b47;
								} else {
									if ((v283 == 0u32)) {
										v302 = if any(&v274) { 0u64 } else { v275 };
										v230 = v302;
										break 'b30;
									} else {
										(v298, v299) = (v274, v275);
										break 'b47;
									}
								}
							}
							v300 = any(&v298);
							if v300 {
								'b63: {
									v305 = (((v194 as u64)) as *const u64).read_unaligned();
									v307 = (((v305.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v307 == v193)) {
										v312 = (((v105.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v313 = (((v194 as u64)) as *const u64).read_unaligned();
										v315 = (((v313.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v318 = if any(&v298) { v312.wrapping_sub(((v315 as u64))) } else { v299 };
										(v322, v323) = (v30, v318);
										break 'b63;
									} else {
										if ((v307 == 0u32)) {
											v326 = if any(&v298) { 0u64 } else { v299 };
											v230 = v326;
											break 'b30;
										} else {
											(v322, v323) = (v298, v299);
											break 'b63;
										}
									}
								}
								v324 = any(&v322);
								if v324 {
									'b80: {
										v329 = (((v194 as u64)) as *const u64).read_unaligned();
										v331 = (((v329.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v331 == v193)) {
											v336 = (((v105.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v337 = (((v194 as u64)) as *const u64).read_unaligned();
											v339 = (((v337.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v342 = if any(&v322) { v336.wrapping_sub(((v339 as u64))) } else { v323 };
											(v346, v347) = (v30, v342);
											break 'b80;
										} else {
											if ((v331 == 0u32)) {
												v350 = if any(&v322) { 0u64 } else { v323 };
												v230 = v350;
												break 'b30;
											} else {
												(v346, v347) = (v322, v323);
												break 'b80;
											}
										}
									}
									v348 = any(&v346);
									if v348 {
										'b108: {
											v353 = (((v194 as u64)) as *const u64).read_unaligned();
											v355 = (((v353.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v355 == v193)) {
												v360 = (((v105.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v361 = (((v194 as u64)) as *const u64).read_unaligned();
												v363 = (((v361.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v366 = if any(&v346) { v360.wrapping_sub(((v363 as u64))) } else { v347 };
												(v370, v371) = (v30, v366);
												break 'b108;
											} else {
												if ((v355 == 0u32)) {
													v374 = if any(&v346) { 0u64 } else { v347 };
													v230 = v374;
													break 'b30;
												} else {
													(v370, v371) = (v346, v347);
													break 'b108;
												}
											}
										}
										v372 = any(&v370);
										if v372 {
											'b128: {
												v377 = (((v194 as u64)) as *const u64).read_unaligned();
												v379 = (((v377.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v379 == v193)) {
													v384 = (((v105.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v385 = (((v194 as u64)) as *const u64).read_unaligned();
													v387 = (((v385.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v390 = if any(&v370) { v384.wrapping_sub(((v387 as u64))) } else { v371 };
													(v394, v395) = (v30, v390);
													break 'b128;
												} else {
													if ((v379 == 0u32)) {
														v398 = if any(&v370) { 0u64 } else { v371 };
														v230 = v398;
														break 'b30;
													} else {
														(v394, v395) = (v370, v371);
														break 'b128;
													}
												}
											}
											v396 = any(&v394);
											if v396 {
												'b167: {
													v401 = (((v194 as u64)) as *const u64).read_unaligned();
													v403 = (((v401.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v403 == v193)) {
														v408 = (((v105.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v409 = (((v194 as u64)) as *const u64).read_unaligned();
														v411 = (((v409.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v414 = if any(&v394) { v408.wrapping_sub(((v411 as u64))) } else { v395 };
														(v418, v419) = (v30, v414);
														break 'b167;
													} else {
														if ((v403 == 0u32)) {
															v422 = if any(&v394) { 0u64 } else { v395 };
															v230 = v422;
															break 'b30;
														} else {
															(v418, v419) = (v394, v395);
															break 'b167;
														}
													}
												}
												v420 = if any(&v418) { 0u64 } else { v419 };
												v230 = v420;
												break 'b30;
											} else {
												v230 = v395;
												break 'b30;
											}
										} else {
											v230 = v371;
											break 'b30;
										}
									} else {
										v230 = v347;
										break 'b30;
									}
								} else {
									v230 = v323;
									break 'b30;
								}
							} else {
								v230 = v299;
								break 'b30;
							}
						} else {
							v230 = v275;
							break 'b30;
						}
					} else {
						v230 = v225;
						break 'b30;
					}
				}
				v231 = (((v190 as u64)) as *const u32).read_unaligned();
				v233 = v230.wrapping_add(((v231 as u64)));
				v235 = (((v105.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v236 = (fp as u64).wrapping_add(56320);
				v237 = v236.wrapping_add(16u64);
				core::ptr::copy((v188 as u64) as *const u8, (v237 as u64) as *mut u8, 136);
				v239 = (fp as u64).wrapping_add(61440);
				v240 = v239.wrapping_add(16u64);
				core::ptr::copy((v188 as u64) as *const u8, (v240 as u64) as *mut u8, 136);
				(((v239.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v233);
				(((v239.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v235);
				core::ptr::copy((v239 as u64) as *const u8, (v187 as u64) as *mut u8, 152);
				v247 = (fp as u64).wrapping_add(20232);
				v248 = (((v247 as u64)) as *const u32).read_unaligned();
				v249 = v248.checked_div(32u32).unwrap_or(0);
				v251 = v249.wrapping_add(2u32.wrapping_mul(v181));
				v253 = clt_r(v104, splat(v251 as u32));
				v254 = bic_r(v11, v253);
				v255 = any(&v254);
				if v255 {
					v425 = sub_r(v104, splat(v251 as u32));
					v426 = (fp as u64).wrapping_add(20228);
					v427 = (((v426 as u64)) as *const u32).read_unaligned();
					v428 = mul_r(v425, splat(32u32 as u32));
					v430 = cge_r(v428, splat(v427 as u32));
					v431 = and_r(v254, v430);
					v432 = orr_r(v253, v431);
					v433 = bic_r(v254, v432);
					v434 = any(&v433);
					if v434 {
						'b46: {
							v437 = (((v187 as u64)) as *const u64).read_unaligned();
							v438 = (fp as u64).wrapping_add(20308);
							v439 = (((v438 as u64)) as *const u32).read_unaligned();
							v442 = v437.wrapping_add(((((v439 as i32)) as u64)));
							v445 = cle_r(add_r(v428, splat(32u32 as u32)), splat(v427 as u32));
							v446 = bic_r(v433, v445);
							v447 = bsl_r(v446, splat(0u32 as u32), splat(1u32 as u32));
							v448 = all_eq_r(&v447, &v433);
							if v448 {
								v451 = (words8(v447)[first(&v433) & 31] as u32);
								v453 = bsl_r(v433, splat(if ((v451 != 0u32)) { u32::MAX } else { 0 }), splat(if v448 { u32::MAX } else { 0 }));
								v456 = v453;
								break 'b46;
							} else {
								v456 = splat(if v448 { u32::MAX } else { 0 });
								break 'b46;
							}
						}
						v458 = (words8(and_r(v456, splat(1)))[first(&v433) & 31] as i32);
						if ((!((v458 != 0)))) {
							v462 = sub_r(splat(v427 as u32), v428);
							v464 = clt_r(splat(32u32 as u32), v462);
							v465 = bic_r(v433, v464);
							v466 = bsl_r(v465, v462, splat(32u32 as u32));
							(v469, v470) = (v433, v433);
							'l54: loop {
								v471 = any(&v469);
								if v471 {
									v473 = iota(cx.lid0 % 32);
									v474 = (words8(v473)[first(&v469) & 31] as u32);
									v476 = ceq_r(v473, splat(v474 as u32));
									v477 = and_r(v469, v476);
									v478 = (words8(v425)[first(&v477) & 31] as u32);
									v479 = (words8(v428)[first(&v477) & 31] as u32);
									v480 = (words8(v466)[first(&v477) & 31] as u32);
									b13_label_leaves_tail(cx, fp.wrapping_add(51712), v477[0], v477[1], v477[2], v477[3], v477[4], v477[5], v477[6], v477[7], v187, v442, v251, v478, v479, v480);
									v482 = bic_r(v469, v477);
									(v469, v470) = (v482, v477);
									continue 'l54;
								} else {
									return;
								}
							}
						} else {
							if v434 {
								'b68: {
									if v434 {
										if ((0u32 < v71)) {
											(v487, v488) = (v433, 0u32);
											'l71: loop {
												'b85: {
													v492 = (((base_on(&v487, (v13.wrapping_add((((v488 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v493 = (v492 & 255u32);
													if ((v493 != 18u32)) {
														if ((v493 != 19u32)) {
															if ((v493 != 21u32)) {
																if ((v493 != 22u32)) {
																	v517 = bsl_r(v487, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
																	v496 = v517;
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
												v505 = bic_r(v487, v432);
												v506 = any(&v505);
												if v506 {
													v520 = v488.wrapping_add(1u32);
													if v506 {
														if ((v520 < v71)) {
															(v487, v488) = (v505, v520);
															continue 'l71;
														} else {
															v496 = splat(if false { u32::MAX } else { 0 });
															break 'b68;
														}
													} else {
														v496 = splat(if false { u32::MAX } else { 0 });
														break 'b68;
													}
												} else {
													v496 = splat(if false { u32::MAX } else { 0 });
													break 'b68;
												}
											}
										} else {
											v496 = splat(if false { u32::MAX } else { 0 });
											break 'b68;
										}
									} else {
										v496 = splat(if false { u32::MAX } else { 0 });
										break 'b68;
									}
								}
								v497 = bic_r(v433, v432);
								v498 = any(&v497);
								if v498 {
									'b88: {
										v528 = (words8(v496)[first(&v497) & 31] != 0);
										if v528 {
											'b95: {
												v531 = bsl_r(v497, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
												v533 = (words8(and_r(v531, splat(1)))[first(&v497) & 31] as i32);
												v534 = (v533 != 0);
												if v534 {
													v548 = 16u32;
													break 'b95;
												} else {
													v541 = v187.wrapping_add(16u64);
													v546 = (((v541.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v548 = v546;
													break 'b95;
												}
											}
											'b113: {
												if v534 {
													v558 = 16u32;
													break 'b113;
												} else {
													v551 = v187.wrapping_add(16u64);
													v556 = (((v551.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v558 = v556;
													break 'b113;
												}
											}
											'b123: {
												v559 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v428.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v560 = false;
												if v560 {
													v570 = 16u32;
													break 'b123;
												} else {
													v563 = v187.wrapping_add(16u64);
													v568 = (((v563.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v570 = v568;
													break 'b123;
												}
											}
											'b141: {
												v571 = mul_r(v559, splat(v570 as u32));
												if v560 {
													v581 = 16u32;
													break 'b141;
												} else {
													v574 = v187.wrapping_add(16u64);
													v579 = (((v574.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v581 = v579;
													break 'b141;
												}
											}
											'b171: {
												v582 = add_r(v571, splat(v581 as u32));
												v584 = add_r(v582, and_r(v428, splat(1023u32 as u32)));
												if v498 {
													(v586, v587) = (v497, 0u32);
													'l170: loop {
														'b205: {
															v588 = (((base_on(&v586, (v187 as u64)) as u64)) as *const u64).read_unaligned();
															v589 = cat_w(v584, R([vdupq_n_u32(0); 8]));
															v590 = v587.wrapping_mul(4u32);
															v591 = (v590 as u64);
															v592 = add64(v589, splat64(v591 as u64));
															v593 = any(&v586);
															if v593 {
																v602 = ld_u32((0u64.wrapping_add((v591 as u64)).wrapping_add((v588 as u64))) as *const u8, ix_on(v586, v584), 1);
																v603 = cat_w(v602, R([vdupq_n_u32(0); 8]));
																v606 = v603;
																break 'b205;
															} else {
																v606 = splat64(v62 as u64);
																break 'b205;
															}
														}
														'b249: {
															v607 = lo::<8, 16>(v606);
															v608 = and_r(v607, splat(255u32 as u32));
															v610 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v607.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v612 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v607.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v613 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v607.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v615 = clt_r(v608, v610);
															v616 = bic_r(v586, v615);
															v617 = bsl_r(v616, v608, v610);
															v619 = clt_r(v612, v613);
															v620 = bic_r(v586, v619);
															v621 = bsl_r(v620, v612, v613);
															v623 = clt_r(v617, v621);
															v624 = bic_r(v586, v623);
															v627 = cge_r(bsl_r(v624, v617, v621), splat(v548 as u32));
															v628 = and_r(v586, v627);
															v629 = any(&v628);
															if v629 {
																'b266: {
																	v632 = cge_r(v608, splat(v548 as u32));
																	v633 = and_r(v628, v632);
																	v634 = any(&v633);
																	if v634 {
																		v680 = add_r(v428, splat(v590 as u32));
																		(v689, v690, v691) = (v633, v633, splat(v49 as u32));
																		'l265: loop {
																			v692 = any(&v689);
																			if v692 {
																				v694 = iota(cx.lid0 % 32);
																				v695 = (words8(v694)[first(&v689) & 31] as u32);
																				v697 = ceq_r(v694, splat(v695 as u32));
																				v698 = and_r(v689, v697);
																				v699 = (words8(v680)[first(&v698) & 31] as u32);
																				v700 = (words8(v608)[first(&v698) & 31] as u32);
																				v701 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v698[0], v698[1], v698[2], v698[3], v698[4], v698[5], v698[6], v698[7], v187, v699, v700, v548, v558);
																				v702 = bsl_r(v698, splat(v701 as u32), v691);
																				v703 = bic_r(v689, v698);
																				(v689, v690, v691) = (v703, v698, v702);
																				continue 'l265;
																			} else {
																				v705 = bsl_r(v633, v691, v608);
																				v683 = v705;
																				break 'b266;
																			}
																		}
																	} else {
																		v683 = v608;
																		break 'b266;
																	}
																}
																'b310: {
																	v685 = cge_r(v610, splat(v548 as u32));
																	v686 = and_r(v628, v685);
																	v687 = any(&v686);
																	if v687 {
																		v708 = add_r(add_r(v428, splat(v590 as u32)), splat(1u32 as u32));
																		(v717, v718, v719) = (v686, v686, splat(v49 as u32));
																		'l309: loop {
																			v720 = any(&v717);
																			if v720 {
																				v722 = iota(cx.lid0 % 32);
																				v723 = (words8(v722)[first(&v717) & 31] as u32);
																				v725 = ceq_r(v722, splat(v723 as u32));
																				v726 = and_r(v717, v725);
																				v727 = (words8(v708)[first(&v726) & 31] as u32);
																				v728 = (words8(v610)[first(&v726) & 31] as u32);
																				v729 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v726[0], v726[1], v726[2], v726[3], v726[4], v726[5], v726[6], v726[7], v187, v727, v728, v548, v558);
																				v730 = bsl_r(v726, splat(v729 as u32), v719);
																				v731 = bic_r(v717, v726);
																				(v717, v718, v719) = (v731, v726, v730);
																				continue 'l309;
																			} else {
																				v733 = bsl_r(v686, v719, v610);
																				v711 = v733;
																				break 'b310;
																			}
																		}
																	} else {
																		v711 = v610;
																		break 'b310;
																	}
																}
																'b355: {
																	v713 = cge_r(v612, splat(v548 as u32));
																	v714 = and_r(v628, v713);
																	v715 = any(&v714);
																	if v715 {
																		v736 = add_r(add_r(v428, splat(v590 as u32)), splat(2u32 as u32));
																		(v745, v746, v747) = (v714, v714, splat(v49 as u32));
																		'l354: loop {
																			v748 = any(&v745);
																			if v748 {
																				v750 = iota(cx.lid0 % 32);
																				v751 = (words8(v750)[first(&v745) & 31] as u32);
																				v753 = ceq_r(v750, splat(v751 as u32));
																				v754 = and_r(v745, v753);
																				v755 = (words8(v736)[first(&v754) & 31] as u32);
																				v756 = (words8(v612)[first(&v754) & 31] as u32);
																				v757 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v754[0], v754[1], v754[2], v754[3], v754[4], v754[5], v754[6], v754[7], v187, v755, v756, v548, v558);
																				v758 = bsl_r(v754, splat(v757 as u32), v747);
																				v759 = bic_r(v745, v754);
																				(v745, v746, v747) = (v759, v754, v758);
																				continue 'l354;
																			} else {
																				v761 = bsl_r(v714, v747, v612);
																				v739 = v761;
																				break 'b355;
																			}
																		}
																	} else {
																		v739 = v612;
																		break 'b355;
																	}
																}
																v741 = cge_r(v613, splat(v548 as u32));
																v742 = and_r(v628, v741);
																v743 = any(&v742);
																if v743 {
																	v764 = add_r(add_r(v428, splat(v590 as u32)), splat(3u32 as u32));
																	(v767, v768, v769) = (v742, v742, splat(v49 as u32));
																	'l379: loop {
																		v770 = any(&v767);
																		if v770 {
																			v772 = iota(cx.lid0 % 32);
																			v773 = (words8(v772)[first(&v767) & 31] as u32);
																			v775 = ceq_r(v772, splat(v773 as u32));
																			v776 = and_r(v767, v775);
																			v777 = (words8(v764)[first(&v776) & 31] as u32);
																			v778 = (words8(v613)[first(&v776) & 31] as u32);
																			v779 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v776[0], v776[1], v776[2], v776[3], v776[4], v776[5], v776[6], v776[7], v187, v777, v778, v548, v558);
																			v780 = bsl_r(v776, splat(v779 as u32), v769);
																			v781 = bic_r(v767, v776);
																			(v767, v768, v769) = (v781, v776, v780);
																			continue 'l379;
																		} else {
																			v783 = bsl_r(v742, v769, v613);
																			(v637, v638, v639, v640) = (v683, v711, v739, v783);
																			break 'b249;
																		}
																	}
																} else {
																	(v637, v638, v639, v640) = (v683, v711, v739, v613);
																	break 'b249;
																}
															} else {
																(v637, v638, v639, v640) = (v608, v610, v612, v613);
																break 'b249;
															}
														}
														v641 = fla((fp as u64).wrapping_add(35840), 4);
														v643 = ((v590 as u64)).wrapping_mul(4u64);
														v2079 = v643.wrapping_shl(5u64 as u32);
														{ let v = v637; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2079 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v586, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2079 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v648 = ((v590.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
														v2081 = v648.wrapping_shl(5u64 as u32);
														{ let v = v638; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2081 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v586, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2081 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v653 = ((v590.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
														v2083 = v653.wrapping_shl(5u64 as u32);
														{ let v = v639; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2083 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v586, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2083 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v658 = ((v590.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
														v2085 = v658.wrapping_shl(5u64 as u32);
														{ let v = v640; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2085 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v586, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2085 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v637, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v586);
														prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v638, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v586);
														prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v639, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v586);
														prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v640, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v586);
														v677 = bic_r(v586, v432);
														v678 = any(&v677);
														if v678 {
															v785 = v587.wrapping_add(1u32);
															if v678 {
																if ((v785 < 8u32)) {
																	'b356: {
																		v791 = (((v187 as u64)) as *const u64).read_unaligned();
																		v792 = v785.wrapping_mul(4u32);
																		v793 = (v792 as u64);
																		v794 = add64(v589, splat64(v793 as u64));
																		if v678 {
																			v799 = ld_u32((0u64.wrapping_add((v793 as u64)).wrapping_add((v791 as u64))) as *const u8, ix_on(v677, v584), 1);
																			v800 = cat_w(v799, R([vdupq_n_u32(0); 8]));
																			v803 = v800;
																			break 'b356;
																		} else {
																			v803 = splat64(v62 as u64);
																			break 'b356;
																		}
																	}
																	'b382: {
																		v804 = lo::<8, 16>(v803);
																		v805 = and_r(v804, splat(255u32 as u32));
																		v807 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v804.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v809 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v804.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v810 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v804.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																		v812 = clt_r(v805, v807);
																		v813 = bic_r(v677, v812);
																		v814 = bsl_r(v813, v805, v807);
																		v816 = clt_r(v809, v810);
																		v817 = bic_r(v677, v816);
																		v818 = bsl_r(v817, v809, v810);
																		v820 = clt_r(v814, v818);
																		v821 = bic_r(v677, v820);
																		v824 = cge_r(bsl_r(v821, v814, v818), splat(v548 as u32));
																		v825 = and_r(v677, v824);
																		v826 = any(&v825);
																		if v826 {
																			'b390: {
																				v829 = cge_r(v805, splat(v548 as u32));
																				v830 = and_r(v825, v829);
																				v831 = any(&v830);
																				if v831 {
																					v876 = add_r(v428, splat(v792 as u32));
																					(v885, v886, v887) = (v830, v830, splat(v49 as u32));
																					'l389: loop {
																						v888 = any(&v885);
																						if v888 {
																							v890 = iota(cx.lid0 % 32);
																							v891 = (words8(v890)[first(&v885) & 31] as u32);
																							v893 = ceq_r(v890, splat(v891 as u32));
																							v894 = and_r(v885, v893);
																							v895 = (words8(v876)[first(&v894) & 31] as u32);
																							v896 = (words8(v805)[first(&v894) & 31] as u32);
																							v897 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v894[0], v894[1], v894[2], v894[3], v894[4], v894[5], v894[6], v894[7], v187, v895, v896, v548, v558);
																							v898 = bsl_r(v894, splat(v897 as u32), v887);
																							v899 = bic_r(v885, v894);
																							(v885, v886, v887) = (v899, v894, v898);
																							continue 'l389;
																						} else {
																							v901 = bsl_r(v830, v887, v805);
																							v879 = v901;
																							break 'b390;
																						}
																					}
																				} else {
																					v879 = v805;
																					break 'b390;
																				}
																			}
																			'b404: {
																				v881 = cge_r(v807, splat(v548 as u32));
																				v882 = and_r(v825, v881);
																				v883 = any(&v882);
																				if v883 {
																					v904 = add_r(add_r(v428, splat(v792 as u32)), splat(1u32 as u32));
																					(v913, v914, v915) = (v882, v882, splat(v49 as u32));
																					'l403: loop {
																						v916 = any(&v913);
																						if v916 {
																							v918 = iota(cx.lid0 % 32);
																							v919 = (words8(v918)[first(&v913) & 31] as u32);
																							v921 = ceq_r(v918, splat(v919 as u32));
																							v922 = and_r(v913, v921);
																							v923 = (words8(v904)[first(&v922) & 31] as u32);
																							v924 = (words8(v807)[first(&v922) & 31] as u32);
																							v925 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v922[0], v922[1], v922[2], v922[3], v922[4], v922[5], v922[6], v922[7], v187, v923, v924, v548, v558);
																							v926 = bsl_r(v922, splat(v925 as u32), v915);
																							v927 = bic_r(v913, v922);
																							(v913, v914, v915) = (v927, v922, v926);
																							continue 'l403;
																						} else {
																							v929 = bsl_r(v882, v915, v807);
																							v907 = v929;
																							break 'b404;
																						}
																					}
																				} else {
																					v907 = v807;
																					break 'b404;
																				}
																			}
																			'b416: {
																				v909 = cge_r(v809, splat(v548 as u32));
																				v910 = and_r(v825, v909);
																				v911 = any(&v910);
																				if v911 {
																					v932 = add_r(add_r(v428, splat(v792 as u32)), splat(2u32 as u32));
																					(v941, v942, v943) = (v910, v910, splat(v49 as u32));
																					'l415: loop {
																						v944 = any(&v941);
																						if v944 {
																							v946 = iota(cx.lid0 % 32);
																							v947 = (words8(v946)[first(&v941) & 31] as u32);
																							v949 = ceq_r(v946, splat(v947 as u32));
																							v950 = and_r(v941, v949);
																							v951 = (words8(v932)[first(&v950) & 31] as u32);
																							v952 = (words8(v809)[first(&v950) & 31] as u32);
																							v953 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v950[0], v950[1], v950[2], v950[3], v950[4], v950[5], v950[6], v950[7], v187, v951, v952, v548, v558);
																							v954 = bsl_r(v950, splat(v953 as u32), v943);
																							v955 = bic_r(v941, v950);
																							(v941, v942, v943) = (v955, v950, v954);
																							continue 'l415;
																						} else {
																							v957 = bsl_r(v910, v943, v809);
																							v935 = v957;
																							break 'b416;
																						}
																					}
																				} else {
																					v935 = v809;
																					break 'b416;
																				}
																			}
																			v937 = cge_r(v810, splat(v548 as u32));
																			v938 = and_r(v825, v937);
																			v939 = any(&v938);
																			if v939 {
																				v960 = add_r(add_r(v428, splat(v792 as u32)), splat(3u32 as u32));
																				(v963, v964, v965) = (v938, v938, splat(v49 as u32));
																				'l424: loop {
																					v966 = any(&v963);
																					if v966 {
																						v968 = iota(cx.lid0 % 32);
																						v969 = (words8(v968)[first(&v963) & 31] as u32);
																						v971 = ceq_r(v968, splat(v969 as u32));
																						v972 = and_r(v963, v971);
																						v973 = (words8(v960)[first(&v972) & 31] as u32);
																						v974 = (words8(v810)[first(&v972) & 31] as u32);
																						v975 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v972[0], v972[1], v972[2], v972[3], v972[4], v972[5], v972[6], v972[7], v187, v973, v974, v548, v558);
																						v976 = bsl_r(v972, splat(v975 as u32), v965);
																						v977 = bic_r(v963, v972);
																						(v963, v964, v965) = (v977, v972, v976);
																						continue 'l424;
																					} else {
																						v979 = bsl_r(v938, v965, v810);
																						(v834, v835, v836, v837) = (v879, v907, v935, v979);
																						break 'b382;
																					}
																				}
																			} else {
																				(v834, v835, v836, v837) = (v879, v907, v935, v810);
																				break 'b382;
																			}
																		} else {
																			(v834, v835, v836, v837) = (v805, v807, v809, v810);
																			break 'b382;
																		}
																	}
																	v839 = ((v792 as u64)).wrapping_mul(4u64);
																	v2087 = v839.wrapping_shl(5u64 as u32);
																	{ let v = v834; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2087 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v677, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2087 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v844 = ((v792.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																	v2089 = v844.wrapping_shl(5u64 as u32);
																	{ let v = v835; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2089 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v677, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2089 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v849 = ((v792.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																	v2091 = v849.wrapping_shl(5u64 as u32);
																	{ let v = v836; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2091 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v677, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2091 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v854 = ((v792.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																	v2093 = v854.wrapping_shl(5u64 as u32);
																	{ let v = v837; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2093 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v677, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2093 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v834, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v677);
																	prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v835, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v677);
																	prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v836, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v677);
																	prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v837, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v677);
																	v873 = bic_r(v677, v432);
																	v874 = any(&v873);
																	if v874 {
																		v981 = v785.wrapping_add(1u32);
																		if v874 {
																			if ((v981 < 8u32)) {
																				'b417: {
																					v987 = (((v187 as u64)) as *const u64).read_unaligned();
																					v988 = v981.wrapping_mul(4u32);
																					v989 = (v988 as u64);
																					v990 = add64(v589, splat64(v989 as u64));
																					if v874 {
																						v995 = ld_u32((0u64.wrapping_add((v989 as u64)).wrapping_add((v987 as u64))) as *const u8, ix_on(v873, v584), 1);
																						v996 = cat_w(v995, R([vdupq_n_u32(0); 8]));
																						v999 = v996;
																						break 'b417;
																					} else {
																						v999 = splat64(v62 as u64);
																						break 'b417;
																					}
																				}
																				'b427: {
																					v1000 = lo::<8, 16>(v999);
																					v1001 = and_r(v1000, splat(255u32 as u32));
																					v1003 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1000.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1005 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1000.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1006 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1000.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																					v1008 = clt_r(v1001, v1003);
																					v1009 = bic_r(v873, v1008);
																					v1010 = bsl_r(v1009, v1001, v1003);
																					v1012 = clt_r(v1005, v1006);
																					v1013 = bic_r(v873, v1012);
																					v1014 = bsl_r(v1013, v1005, v1006);
																					v1016 = clt_r(v1010, v1014);
																					v1017 = bic_r(v873, v1016);
																					v1020 = cge_r(bsl_r(v1017, v1010, v1014), splat(v548 as u32));
																					v1021 = and_r(v873, v1020);
																					v1022 = any(&v1021);
																					if v1022 {
																						'b431: {
																							v1025 = cge_r(v1001, splat(v548 as u32));
																							v1026 = and_r(v1021, v1025);
																							v1027 = any(&v1026);
																							if v1027 {
																								v1072 = add_r(v428, splat(v988 as u32));
																								(v1081, v1082, v1083) = (v1026, v1026, splat(v49 as u32));
																								'l430: loop {
																									v1084 = any(&v1081);
																									if v1084 {
																										v1086 = iota(cx.lid0 % 32);
																										v1087 = (words8(v1086)[first(&v1081) & 31] as u32);
																										v1089 = ceq_r(v1086, splat(v1087 as u32));
																										v1090 = and_r(v1081, v1089);
																										v1091 = (words8(v1072)[first(&v1090) & 31] as u32);
																										v1092 = (words8(v1001)[first(&v1090) & 31] as u32);
																										v1093 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1090[0], v1090[1], v1090[2], v1090[3], v1090[4], v1090[5], v1090[6], v1090[7], v187, v1091, v1092, v548, v558);
																										v1094 = bsl_r(v1090, splat(v1093 as u32), v1083);
																										v1095 = bic_r(v1081, v1090);
																										(v1081, v1082, v1083) = (v1095, v1090, v1094);
																										continue 'l430;
																									} else {
																										v1097 = bsl_r(v1026, v1083, v1001);
																										v1075 = v1097;
																										break 'b431;
																									}
																								}
																							} else {
																								v1075 = v1001;
																								break 'b431;
																							}
																						}
																						'b441: {
																							v1077 = cge_r(v1003, splat(v548 as u32));
																							v1078 = and_r(v1021, v1077);
																							v1079 = any(&v1078);
																							if v1079 {
																								v1100 = add_r(add_r(v428, splat(v988 as u32)), splat(1u32 as u32));
																								(v1109, v1110, v1111) = (v1078, v1078, splat(v49 as u32));
																								'l440: loop {
																									v1112 = any(&v1109);
																									if v1112 {
																										v1114 = iota(cx.lid0 % 32);
																										v1115 = (words8(v1114)[first(&v1109) & 31] as u32);
																										v1117 = ceq_r(v1114, splat(v1115 as u32));
																										v1118 = and_r(v1109, v1117);
																										v1119 = (words8(v1100)[first(&v1118) & 31] as u32);
																										v1120 = (words8(v1003)[first(&v1118) & 31] as u32);
																										v1121 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1118[0], v1118[1], v1118[2], v1118[3], v1118[4], v1118[5], v1118[6], v1118[7], v187, v1119, v1120, v548, v558);
																										v1122 = bsl_r(v1118, splat(v1121 as u32), v1111);
																										v1123 = bic_r(v1109, v1118);
																										(v1109, v1110, v1111) = (v1123, v1118, v1122);
																										continue 'l440;
																									} else {
																										v1125 = bsl_r(v1078, v1111, v1003);
																										v1103 = v1125;
																										break 'b441;
																									}
																								}
																							} else {
																								v1103 = v1003;
																								break 'b441;
																							}
																						}
																						'b451: {
																							v1105 = cge_r(v1005, splat(v548 as u32));
																							v1106 = and_r(v1021, v1105);
																							v1107 = any(&v1106);
																							if v1107 {
																								v1128 = add_r(add_r(v428, splat(v988 as u32)), splat(2u32 as u32));
																								(v1137, v1138, v1139) = (v1106, v1106, splat(v49 as u32));
																								'l450: loop {
																									v1140 = any(&v1137);
																									if v1140 {
																										v1142 = iota(cx.lid0 % 32);
																										v1143 = (words8(v1142)[first(&v1137) & 31] as u32);
																										v1145 = ceq_r(v1142, splat(v1143 as u32));
																										v1146 = and_r(v1137, v1145);
																										v1147 = (words8(v1128)[first(&v1146) & 31] as u32);
																										v1148 = (words8(v1005)[first(&v1146) & 31] as u32);
																										v1149 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1146[0], v1146[1], v1146[2], v1146[3], v1146[4], v1146[5], v1146[6], v1146[7], v187, v1147, v1148, v548, v558);
																										v1150 = bsl_r(v1146, splat(v1149 as u32), v1139);
																										v1151 = bic_r(v1137, v1146);
																										(v1137, v1138, v1139) = (v1151, v1146, v1150);
																										continue 'l450;
																									} else {
																										v1153 = bsl_r(v1106, v1139, v1005);
																										v1131 = v1153;
																										break 'b451;
																									}
																								}
																							} else {
																								v1131 = v1005;
																								break 'b451;
																							}
																						}
																						v1133 = cge_r(v1006, splat(v548 as u32));
																						v1134 = and_r(v1021, v1133);
																						v1135 = any(&v1134);
																						if v1135 {
																							v1156 = add_r(add_r(v428, splat(v988 as u32)), splat(3u32 as u32));
																							(v1159, v1160, v1161) = (v1134, v1134, splat(v49 as u32));
																							'l459: loop {
																								v1162 = any(&v1159);
																								if v1162 {
																									v1164 = iota(cx.lid0 % 32);
																									v1165 = (words8(v1164)[first(&v1159) & 31] as u32);
																									v1167 = ceq_r(v1164, splat(v1165 as u32));
																									v1168 = and_r(v1159, v1167);
																									v1169 = (words8(v1156)[first(&v1168) & 31] as u32);
																									v1170 = (words8(v1006)[first(&v1168) & 31] as u32);
																									v1171 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1168[0], v1168[1], v1168[2], v1168[3], v1168[4], v1168[5], v1168[6], v1168[7], v187, v1169, v1170, v548, v558);
																									v1172 = bsl_r(v1168, splat(v1171 as u32), v1161);
																									v1173 = bic_r(v1159, v1168);
																									(v1159, v1160, v1161) = (v1173, v1168, v1172);
																									continue 'l459;
																								} else {
																									v1175 = bsl_r(v1134, v1161, v1006);
																									(v1030, v1031, v1032, v1033) = (v1075, v1103, v1131, v1175);
																									break 'b427;
																								}
																							}
																						} else {
																							(v1030, v1031, v1032, v1033) = (v1075, v1103, v1131, v1006);
																							break 'b427;
																						}
																					} else {
																						(v1030, v1031, v1032, v1033) = (v1001, v1003, v1005, v1006);
																						break 'b427;
																					}
																				}
																				v1035 = ((v988 as u64)).wrapping_mul(4u64);
																				v2095 = v1035.wrapping_shl(5u64 as u32);
																				{ let v = v1030; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2095 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v873, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2095 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1040 = ((v988.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																				v2097 = v1040.wrapping_shl(5u64 as u32);
																				{ let v = v1031; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2097 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v873, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2097 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1045 = ((v988.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																				v2099 = v1045.wrapping_shl(5u64 as u32);
																				{ let v = v1032; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2099 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v873, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2099 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1050 = ((v988.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																				v2101 = v1050.wrapping_shl(5u64 as u32);
																				{ let v = v1033; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2101 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v873, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2101 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v1030, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v873);
																				prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v1031, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v873);
																				prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v1032, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v873);
																				prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v1033, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v873);
																				v1069 = bic_r(v873, v432);
																				v1070 = any(&v1069);
																				if v1070 {
																					v1177 = v981.wrapping_add(1u32);
																					if v1070 {
																						if ((v1177 < 8u32)) {
																							'b452: {
																								v1183 = (((v187 as u64)) as *const u64).read_unaligned();
																								v1184 = v1177.wrapping_mul(4u32);
																								v1185 = (v1184 as u64);
																								v1186 = add64(v589, splat64(v1185 as u64));
																								if v1070 {
																									v1191 = ld_u32((0u64.wrapping_add((v1185 as u64)).wrapping_add((v1183 as u64))) as *const u8, ix_on(v1069, v584), 1);
																									v1192 = cat_w(v1191, R([vdupq_n_u32(0); 8]));
																									v1195 = v1192;
																									break 'b452;
																								} else {
																									v1195 = splat64(v62 as u64);
																									break 'b452;
																								}
																							}
																							'b462: {
																								v1196 = lo::<8, 16>(v1195);
																								v1197 = and_r(v1196, splat(255u32 as u32));
																								v1199 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1196.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1201 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1196.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1202 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1196.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																								v1204 = clt_r(v1197, v1199);
																								v1205 = bic_r(v1069, v1204);
																								v1206 = bsl_r(v1205, v1197, v1199);
																								v1208 = clt_r(v1201, v1202);
																								v1209 = bic_r(v1069, v1208);
																								v1210 = bsl_r(v1209, v1201, v1202);
																								v1212 = clt_r(v1206, v1210);
																								v1213 = bic_r(v1069, v1212);
																								v1216 = cge_r(bsl_r(v1213, v1206, v1210), splat(v548 as u32));
																								v1217 = and_r(v1069, v1216);
																								v1218 = any(&v1217);
																								if v1218 {
																									'b466: {
																										v1221 = cge_r(v1197, splat(v548 as u32));
																										v1222 = and_r(v1217, v1221);
																										v1223 = any(&v1222);
																										if v1223 {
																											v1268 = add_r(v428, splat(v1184 as u32));
																											(v1277, v1278, v1279) = (v1222, v1222, splat(v49 as u32));
																											'l465: loop {
																												v1280 = any(&v1277);
																												if v1280 {
																													v1282 = iota(cx.lid0 % 32);
																													v1283 = (words8(v1282)[first(&v1277) & 31] as u32);
																													v1285 = ceq_r(v1282, splat(v1283 as u32));
																													v1286 = and_r(v1277, v1285);
																													v1287 = (words8(v1268)[first(&v1286) & 31] as u32);
																													v1288 = (words8(v1197)[first(&v1286) & 31] as u32);
																													v1289 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1286[0], v1286[1], v1286[2], v1286[3], v1286[4], v1286[5], v1286[6], v1286[7], v187, v1287, v1288, v548, v558);
																													v1290 = bsl_r(v1286, splat(v1289 as u32), v1279);
																													v1291 = bic_r(v1277, v1286);
																													(v1277, v1278, v1279) = (v1291, v1286, v1290);
																													continue 'l465;
																												} else {
																													v1293 = bsl_r(v1222, v1279, v1197);
																													v1271 = v1293;
																													break 'b466;
																												}
																											}
																										} else {
																											v1271 = v1197;
																											break 'b466;
																										}
																									}
																									'b476: {
																										v1273 = cge_r(v1199, splat(v548 as u32));
																										v1274 = and_r(v1217, v1273);
																										v1275 = any(&v1274);
																										if v1275 {
																											v1296 = add_r(add_r(v428, splat(v1184 as u32)), splat(1u32 as u32));
																											(v1305, v1306, v1307) = (v1274, v1274, splat(v49 as u32));
																											'l475: loop {
																												v1308 = any(&v1305);
																												if v1308 {
																													v1310 = iota(cx.lid0 % 32);
																													v1311 = (words8(v1310)[first(&v1305) & 31] as u32);
																													v1313 = ceq_r(v1310, splat(v1311 as u32));
																													v1314 = and_r(v1305, v1313);
																													v1315 = (words8(v1296)[first(&v1314) & 31] as u32);
																													v1316 = (words8(v1199)[first(&v1314) & 31] as u32);
																													v1317 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1314[0], v1314[1], v1314[2], v1314[3], v1314[4], v1314[5], v1314[6], v1314[7], v187, v1315, v1316, v548, v558);
																													v1318 = bsl_r(v1314, splat(v1317 as u32), v1307);
																													v1319 = bic_r(v1305, v1314);
																													(v1305, v1306, v1307) = (v1319, v1314, v1318);
																													continue 'l475;
																												} else {
																													v1321 = bsl_r(v1274, v1307, v1199);
																													v1299 = v1321;
																													break 'b476;
																												}
																											}
																										} else {
																											v1299 = v1199;
																											break 'b476;
																										}
																									}
																									'b484: {
																										v1301 = cge_r(v1201, splat(v548 as u32));
																										v1302 = and_r(v1217, v1301);
																										v1303 = any(&v1302);
																										if v1303 {
																											v1324 = add_r(add_r(v428, splat(v1184 as u32)), splat(2u32 as u32));
																											(v1333, v1334, v1335) = (v1302, v1302, splat(v49 as u32));
																											'l483: loop {
																												v1336 = any(&v1333);
																												if v1336 {
																													v1338 = iota(cx.lid0 % 32);
																													v1339 = (words8(v1338)[first(&v1333) & 31] as u32);
																													v1341 = ceq_r(v1338, splat(v1339 as u32));
																													v1342 = and_r(v1333, v1341);
																													v1343 = (words8(v1324)[first(&v1342) & 31] as u32);
																													v1344 = (words8(v1201)[first(&v1342) & 31] as u32);
																													v1345 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1342[0], v1342[1], v1342[2], v1342[3], v1342[4], v1342[5], v1342[6], v1342[7], v187, v1343, v1344, v548, v558);
																													v1346 = bsl_r(v1342, splat(v1345 as u32), v1335);
																													v1347 = bic_r(v1333, v1342);
																													(v1333, v1334, v1335) = (v1347, v1342, v1346);
																													continue 'l483;
																												} else {
																													v1349 = bsl_r(v1302, v1335, v1201);
																													v1327 = v1349;
																													break 'b484;
																												}
																											}
																										} else {
																											v1327 = v1201;
																											break 'b484;
																										}
																									}
																									v1329 = cge_r(v1202, splat(v548 as u32));
																									v1330 = and_r(v1217, v1329);
																									v1331 = any(&v1330);
																									if v1331 {
																										v1352 = add_r(add_r(v428, splat(v1184 as u32)), splat(3u32 as u32));
																										(v1355, v1356, v1357) = (v1330, v1330, splat(v49 as u32));
																										'l489: loop {
																											v1358 = any(&v1355);
																											if v1358 {
																												v1360 = iota(cx.lid0 % 32);
																												v1361 = (words8(v1360)[first(&v1355) & 31] as u32);
																												v1363 = ceq_r(v1360, splat(v1361 as u32));
																												v1364 = and_r(v1355, v1363);
																												v1365 = (words8(v1352)[first(&v1364) & 31] as u32);
																												v1366 = (words8(v1202)[first(&v1364) & 31] as u32);
																												v1367 = b17_label_f16_escape(cx, fp.wrapping_add(51712), v1364[0], v1364[1], v1364[2], v1364[3], v1364[4], v1364[5], v1364[6], v1364[7], v187, v1365, v1366, v548, v558);
																												v1368 = bsl_r(v1364, splat(v1367 as u32), v1357);
																												v1369 = bic_r(v1355, v1364);
																												(v1355, v1356, v1357) = (v1369, v1364, v1368);
																												continue 'l489;
																											} else {
																												v1371 = bsl_r(v1330, v1357, v1202);
																												(v1226, v1227, v1228, v1229) = (v1271, v1299, v1327, v1371);
																												break 'b462;
																											}
																										}
																									} else {
																										(v1226, v1227, v1228, v1229) = (v1271, v1299, v1327, v1202);
																										break 'b462;
																									}
																								} else {
																									(v1226, v1227, v1228, v1229) = (v1197, v1199, v1201, v1202);
																									break 'b462;
																								}
																							}
																							v1231 = ((v1184 as u64)).wrapping_mul(4u64);
																							v2103 = v1231.wrapping_shl(5u64 as u32);
																							{ let v = v1226; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2103 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1069, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2103 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1236 = ((v1184.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																							v2105 = v1236.wrapping_shl(5u64 as u32);
																							{ let v = v1227; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2105 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1069, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2105 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1241 = ((v1184.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																							v2107 = v1241.wrapping_shl(5u64 as u32);
																							{ let v = v1228; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2107 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1069, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2107 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1246 = ((v1184.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																							v2109 = v1246.wrapping_shl(5u64 as u32);
																							{ let v = v1229; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2109 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1069, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2109 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v1226, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1069);
																							prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v1227, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1069);
																							prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v1228, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1069);
																							prefetch_w(add64(splat64(v442 as u64), mul64(cat_w(v1229, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1069);
																							v1265 = bic_r(v1069, v432);
																							v1266 = any(&v1265);
																							if v1266 {
																								v1373 = v1177.wrapping_add(1u32);
																								if v1266 {
																									if ((v1373 < 8u32)) {
																										(v586, v587) = (v1265, v1373);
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
												v595 = bic_r(v497, v432);
												v596 = any(&v595);
												if v596 {
													(v1381, v1382) = (v595, 0u32);
													'l206: loop {
														v1383 = fla((fp as u64).wrapping_add(35840), 4);
														v1385 = ((v1382 as u64)).wrapping_mul(4u64);
														v2111 = v1385.wrapping_shl(5u64 as u32);
														v1387 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2111 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v1392 = ld_u64(base_on(&v1381, 0u64.wrapping_add((v442 as u64))), ix_on(v1381, v1387), 24);
														v1393 = fla((fp as u64).wrapping_add(39936), 4);
														v2113 = v1385.wrapping_shl(5u64 as u32);
														v1394 = add64(v1393, splat64(v2113 as u64));
														{ let v = (lo::<8, 16>(v1392)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2113 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1381, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2113 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1397 = fla((fp as u64).wrapping_add(44032), 4);
														v2115 = v1385.wrapping_shl(5u64 as u32);
														v1398 = add64(v1397, splat64(v2115 as u64));
														{ let v = (lo::<8, 16>(shr64(v1392, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2115 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1381, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2115 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1402 = bic_r(v1381, v432);
														v1403 = any(&v1402);
														if v1403 {
															v1409 = v1382.wrapping_add(1u32);
															if v1403 {
																if ((v1409 < 32u32)) {
																	v1416 = ((v1409 as u64)).wrapping_mul(4u64);
																	v2117 = v1416.wrapping_shl(5u64 as u32);
																	v1418 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2117 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1423 = ld_u64((0u64.wrapping_add((v442 as u64))) as *const u8, ix_on(v1402, v1418), 24);
																	v2119 = v1416.wrapping_shl(5u64 as u32);
																	v1424 = add64(v1393, splat64(v2119 as u64));
																	{ let v = (lo::<8, 16>(v1423)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2119 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1402, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2119 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v2121 = v1416.wrapping_shl(5u64 as u32);
																	v1427 = add64(v1397, splat64(v2121 as u64));
																	{ let v = (lo::<8, 16>(shr64(v1423, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2121 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1402, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2121 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v1431 = bic_r(v1402, v432);
																	v1432 = any(&v1431);
																	if v1432 {
																		v1435 = v1409.wrapping_add(1u32);
																		if v1432 {
																			if ((v1435 < 32u32)) {
																				v1442 = ((v1435 as u64)).wrapping_mul(4u64);
																				v2123 = v1442.wrapping_shl(5u64 as u32);
																				v1444 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2123 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1449 = ld_u64((0u64.wrapping_add((v442 as u64))) as *const u8, ix_on(v1431, v1444), 24);
																				v2125 = v1442.wrapping_shl(5u64 as u32);
																				v1450 = add64(v1393, splat64(v2125 as u64));
																				{ let v = (lo::<8, 16>(v1449)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2125 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1431, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2125 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v2127 = v1442.wrapping_shl(5u64 as u32);
																				v1453 = add64(v1397, splat64(v2127 as u64));
																				{ let v = (lo::<8, 16>(shr64(v1449, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1431, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2127 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1457 = bic_r(v1431, v432);
																				v1458 = any(&v1457);
																				if v1458 {
																					v1461 = v1435.wrapping_add(1u32);
																					if v1458 {
																						if ((v1461 < 32u32)) {
																							v1468 = ((v1461 as u64)).wrapping_mul(4u64);
																							v2129 = v1468.wrapping_shl(5u64 as u32);
																							v1470 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2129 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1475 = ld_u64((0u64.wrapping_add((v442 as u64))) as *const u8, ix_on(v1457, v1470), 24);
																							v2131 = v1468.wrapping_shl(5u64 as u32);
																							v1476 = add64(v1393, splat64(v2131 as u64));
																							{ let v = (lo::<8, 16>(v1475)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1457, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2131 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v2133 = v1468.wrapping_shl(5u64 as u32);
																							v1479 = add64(v1397, splat64(v2133 as u64));
																							{ let v = (lo::<8, 16>(shr64(v1475, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2133 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1457, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2133 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1483 = bic_r(v1457, v432);
																							v1484 = any(&v1483);
																							if v1484 {
																								v1487 = v1461.wrapping_add(1u32);
																								if v1484 {
																									if ((v1487 < 32u32)) {
																										(v1381, v1382) = (v1483, v1487);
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
											v1405 = bic_r(v595, v432);
											v537 = v1405;
											break 'b88;
										} else {
											v537 = v497;
											break 'b88;
										}
									}
									v538 = any(&v537);
									if v538 {
										if ((0u32 < v71)) {
											(v1495, v1496) = (v537, 0u32);
											'l114: loop {
												'b144: {
													v1500 = (((base_on(&v1495, (v13.wrapping_add((((v1496 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v1501 = (v1500 & 255u32);
													v1502 = v1500.wrapping_shr(8u32 as u32);
													if ((v1501 == 1u32)) {
														'b134: {
															v1513 = any(&v1495);
															if v1513 {
																(v1521, v1522, v1523) = (v1495, 0u32, splat(0u32 as u32));
																'l133: loop {
																	v1524 = fla((fp as u64).wrapping_add(39936), 4);
																	v1526 = ((v1522 as u64)).wrapping_mul(4u64);
																	v2135 = v1526.wrapping_shl(5u64 as u32);
																	v1528 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2135 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1534 = bsl_r(v1521, orr_r(v1523, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1528, splat(65535u32 as u32)), splat(v1502 as u32)), splat(1)).0[r], vdupq_n_s32((((v1522 as u32) % 32) as i32))); r += 1; } R(_o) })), v1523);
																	v1535 = bic_r(v1521, v432);
																	v1536 = any(&v1535);
																	if v1536 {
																		v1543 = v1522.wrapping_add(1u32);
																		if v1536 {
																			if ((v1543 < 32u32)) {
																				v1550 = ((v1543 as u64)).wrapping_mul(4u64);
																				v2137 = v1550.wrapping_shl(5u64 as u32);
																				v1552 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2137 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1558 = bsl_r(v1535, orr_r(v1534, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1552, splat(65535u32 as u32)), splat(v1502 as u32)), splat(1)).0[r], vdupq_n_s32((((v1543 as u32) % 32) as i32))); r += 1; } R(_o) })), v1534);
																				if v1536 {
																					v1561 = v1543.wrapping_add(1u32);
																					if v1536 {
																						if ((v1561 < 32u32)) {
																							v1568 = ((v1561 as u64)).wrapping_mul(4u64);
																							v2139 = v1568.wrapping_shl(5u64 as u32);
																							v1570 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2139 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1576 = bsl_r(v1535, orr_r(v1558, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1570, splat(65535u32 as u32)), splat(v1502 as u32)), splat(1)).0[r], vdupq_n_s32((((v1561 as u32) % 32) as i32))); r += 1; } R(_o) })), v1534);
																							if v1536 {
																								v1579 = v1561.wrapping_add(1u32);
																								if v1536 {
																									if ((v1579 < 32u32)) {
																										v1586 = ((v1579 as u64)).wrapping_mul(4u64);
																										v2141 = v1586.wrapping_shl(5u64 as u32);
																										v1588 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2141 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																										v1594 = bsl_r(v1535, orr_r(v1576, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1588, splat(65535u32 as u32)), splat(v1502 as u32)), splat(1)).0[r], vdupq_n_s32((((v1579 as u32) % 32) as i32))); r += 1; } R(_o) })), v1534);
																										if v1536 {
																											v1597 = v1579.wrapping_add(1u32);
																											if v1536 {
																												if ((v1597 < 32u32)) {
																													(v1521, v1522, v1523) = (v1535, v1597, v1594);
																													continue 'l133;
																												} else {
																													v1538 = v1594;
																													break 'b134;
																												}
																											} else {
																												v1538 = v1594;
																												break 'b134;
																											}
																										} else {
																											v1538 = v1594;
																											break 'b134;
																										}
																									} else {
																										v1538 = v1576;
																										break 'b134;
																									}
																								} else {
																									v1538 = v1576;
																									break 'b134;
																								}
																							} else {
																								v1538 = v1576;
																								break 'b134;
																							}
																						} else {
																							v1538 = v1558;
																							break 'b134;
																						}
																					} else {
																						v1538 = v1558;
																						break 'b134;
																					}
																				} else {
																					v1538 = v1558;
																					break 'b134;
																				}
																			} else {
																				v1538 = v1534;
																				break 'b134;
																			}
																		} else {
																			v1538 = v1534;
																			break 'b134;
																		}
																	} else {
																		v1538 = v1534;
																		break 'b134;
																	}
																}
															} else {
																v1538 = splat(0u32 as u32);
																break 'b134;
															}
														}
														v1539 = bic_r(v1495, v432);
														(v1517, v1518) = (v1539, v1538);
														break 'b144;
													} else {
														if ((v1501 == 2u32)) {
															'b146: {
																v1605 = any(&v1495);
																if v1605 {
																	(v1609, v1610, v1611) = (v1495, 0u32, splat(0u32 as u32));
																	'l145: loop {
																		v1612 = fla((fp as u64).wrapping_add(39936), 4);
																		v1614 = ((v1610 as u64)).wrapping_mul(4u64);
																		v2143 = v1614.wrapping_shl(5u64 as u32);
																		v1616 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2143 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v1622 = bsl_r(v1609, orr_r(v1611, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1616.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1502 as u32)), splat(1)).0[r], vdupq_n_s32((((v1610 as u32) % 32) as i32))); r += 1; } R(_o) })), v1611);
																		v1623 = bic_r(v1609, v432);
																		v1624 = any(&v1623);
																		if v1624 {
																			v1631 = v1610.wrapping_add(1u32);
																			if v1624 {
																				if ((v1631 < 32u32)) {
																					v1638 = ((v1631 as u64)).wrapping_mul(4u64);
																					v2145 = v1638.wrapping_shl(5u64 as u32);
																					v1640 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2145 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																					v1646 = bsl_r(v1623, orr_r(v1622, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1640.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1502 as u32)), splat(1)).0[r], vdupq_n_s32((((v1631 as u32) % 32) as i32))); r += 1; } R(_o) })), v1622);
																					if v1624 {
																						v1649 = v1631.wrapping_add(1u32);
																						if v1624 {
																							if ((v1649 < 32u32)) {
																								v1656 = ((v1649 as u64)).wrapping_mul(4u64);
																								v2147 = v1656.wrapping_shl(5u64 as u32);
																								v1658 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2147 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1664 = bsl_r(v1623, orr_r(v1646, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1658.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1502 as u32)), splat(1)).0[r], vdupq_n_s32((((v1649 as u32) % 32) as i32))); r += 1; } R(_o) })), v1622);
																								if v1624 {
																									v1667 = v1649.wrapping_add(1u32);
																									if v1624 {
																										if ((v1667 < 32u32)) {
																											v1674 = ((v1667 as u64)).wrapping_mul(4u64);
																											v2149 = v1674.wrapping_shl(5u64 as u32);
																											v1676 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(39936).wrapping_add((v2149 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																											v1682 = bsl_r(v1623, orr_r(v1664, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1676.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1502 as u32)), splat(1)).0[r], vdupq_n_s32((((v1667 as u32) % 32) as i32))); r += 1; } R(_o) })), v1622);
																											if v1624 {
																												v1685 = v1667.wrapping_add(1u32);
																												if v1624 {
																													if ((v1685 < 32u32)) {
																														(v1609, v1610, v1611) = (v1623, v1685, v1682);
																														continue 'l145;
																													} else {
																														v1626 = v1682;
																														break 'b146;
																													}
																												} else {
																													v1626 = v1682;
																													break 'b146;
																												}
																											} else {
																												v1626 = v1682;
																												break 'b146;
																											}
																										} else {
																											v1626 = v1664;
																											break 'b146;
																										}
																									} else {
																										v1626 = v1664;
																										break 'b146;
																									}
																								} else {
																									v1626 = v1664;
																									break 'b146;
																								}
																							} else {
																								v1626 = v1646;
																								break 'b146;
																							}
																						} else {
																							v1626 = v1646;
																							break 'b146;
																						}
																					} else {
																						v1626 = v1646;
																						break 'b146;
																					}
																				} else {
																					v1626 = v1622;
																					break 'b146;
																				}
																			} else {
																				v1626 = v1622;
																				break 'b146;
																			}
																		} else {
																			v1626 = v1622;
																			break 'b146;
																		}
																	}
																} else {
																	v1626 = splat(0u32 as u32);
																	break 'b146;
																}
															}
															v1627 = bic_r(v1495, v432);
															(v1517, v1518) = (v1627, v1626);
															break 'b144;
														} else {
															if ((v1501 == 3u32)) {
																'b162: {
																	v1693 = (v1502 & 255u32);
																	v1694 = v1502.wrapping_shr(8u32 as u32);
																	v1695 = any(&v1495);
																	if v1695 {
																		(v1699, v1700, v1701) = (v1495, 0u32, splat(0u32 as u32));
																		'l161: loop {
																			v1702 = fla((fp as u64).wrapping_add(44032), 4);
																			v1704 = ((v1700 as u64)).wrapping_mul(4u64);
																			v2151 = v1704.wrapping_shl(5u64 as u32);
																			v1706 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2151 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			v1707 = and_r(v1706, splat(255u32 as u32));
																			v1709 = ceq_r(and_r(v1707, splat(v1693 as u32)), splat(v1693 as u32));
																			v1716 = bsl_r(v1699, orr_r(v1701, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1709, ceq_r(and_r(v1707, splat(v1694 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1700 as u32) % 32) as i32))); r += 1; } R(_o) })), v1701);
																			v1717 = bic_r(v1699, v432);
																			v1718 = any(&v1717);
																			if v1718 {
																				v1725 = v1700.wrapping_add(1u32);
																				if v1718 {
																					if ((v1725 < 32u32)) {
																						v1732 = ((v1725 as u64)).wrapping_mul(4u64);
																						v2153 = v1732.wrapping_shl(5u64 as u32);
																						v1734 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2153 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v1735 = and_r(v1734, splat(255u32 as u32));
																						v1737 = ceq_r(and_r(v1735, splat(v1693 as u32)), splat(v1693 as u32));
																						v1744 = bsl_r(v1717, orr_r(v1716, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1737, ceq_r(and_r(v1735, splat(v1694 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1725 as u32) % 32) as i32))); r += 1; } R(_o) })), v1716);
																						if v1718 {
																							v1747 = v1725.wrapping_add(1u32);
																							if v1718 {
																								if ((v1747 < 32u32)) {
																									v1754 = ((v1747 as u64)).wrapping_mul(4u64);
																									v2155 = v1754.wrapping_shl(5u64 as u32);
																									v1756 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2155 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v1757 = and_r(v1756, splat(255u32 as u32));
																									v1759 = ceq_r(and_r(v1757, splat(v1693 as u32)), splat(v1693 as u32));
																									v1766 = bsl_r(v1717, orr_r(v1744, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1759, ceq_r(and_r(v1757, splat(v1694 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1747 as u32) % 32) as i32))); r += 1; } R(_o) })), v1716);
																									if v1718 {
																										v1769 = v1747.wrapping_add(1u32);
																										if v1718 {
																											if ((v1769 < 32u32)) {
																												v1776 = ((v1769 as u64)).wrapping_mul(4u64);
																												v2157 = v1776.wrapping_shl(5u64 as u32);
																												v1778 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2157 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																												v1779 = and_r(v1778, splat(255u32 as u32));
																												v1781 = ceq_r(and_r(v1779, splat(v1693 as u32)), splat(v1693 as u32));
																												v1788 = bsl_r(v1717, orr_r(v1766, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1781, ceq_r(and_r(v1779, splat(v1694 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1769 as u32) % 32) as i32))); r += 1; } R(_o) })), v1716);
																												if v1718 {
																													v1791 = v1769.wrapping_add(1u32);
																													if v1718 {
																														if ((v1791 < 32u32)) {
																															(v1699, v1700, v1701) = (v1717, v1791, v1788);
																															continue 'l161;
																														} else {
																															v1720 = v1788;
																															break 'b162;
																														}
																													} else {
																														v1720 = v1788;
																														break 'b162;
																													}
																												} else {
																													v1720 = v1788;
																													break 'b162;
																												}
																											} else {
																												v1720 = v1766;
																												break 'b162;
																											}
																										} else {
																											v1720 = v1766;
																											break 'b162;
																										}
																									} else {
																										v1720 = v1766;
																										break 'b162;
																									}
																								} else {
																									v1720 = v1744;
																									break 'b162;
																								}
																							} else {
																								v1720 = v1744;
																								break 'b162;
																							}
																						} else {
																							v1720 = v1744;
																							break 'b162;
																						}
																					} else {
																						v1720 = v1716;
																						break 'b162;
																					}
																				} else {
																					v1720 = v1716;
																					break 'b162;
																				}
																			} else {
																				v1720 = v1716;
																				break 'b162;
																			}
																		}
																	} else {
																		v1720 = splat(0u32 as u32);
																		break 'b162;
																	}
																}
																v1721 = bic_r(v1495, v432);
																(v1517, v1518) = (v1721, v1720);
																break 'b144;
															} else {
																if ((v1501 == 18u32)) {
																	'b180: {
																		v1799 = any(&v1495);
																		if v1799 {
																			(v1803, v1804, v1805) = (v1495, 0u32, splat(0u32 as u32));
																			'l179: loop {
																				v1807 = { let c0: R<8> = add_r(v428, splat(v1804 as u32)); b2_tape_next(cx, fp.wrapping_add(51712), v1803[0], v1803[1], v1803[2], v1803[3], v1803[4], v1803[5], v1803[6], v1803[7], v187, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																				v1812 = bsl_r(v1803, orr_r(v1805, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cne_r(v1807, splat(4294967295u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1804 as u32) % 32) as i32))); r += 1; } R(_o) })), v1805);
																				v1813 = bic_r(v1803, v432);
																				v1814 = any(&v1813);
																				if v1814 {
																					v1821 = v1804.wrapping_add(1u32);
																					if v1814 {
																						if ((v1821 < 32u32)) {
																							(v1803, v1804, v1805) = (v1813, v1821, v1812);
																							continue 'l179;
																						} else {
																							v1816 = v1812;
																							break 'b180;
																						}
																					} else {
																						v1816 = v1812;
																						break 'b180;
																					}
																				} else {
																					v1816 = v1812;
																					break 'b180;
																				}
																			}
																		} else {
																			v1816 = splat(0u32 as u32);
																			break 'b180;
																		}
																	}
																	v1817 = bic_r(v1495, v432);
																	(v1517, v1518) = (v1817, v1816);
																	break 'b144;
																} else {
																	if ((v1501 == 19u32)) {
																		'b200: {
																			v1829 = any(&v1495);
																			if v1829 {
																				(v1833, v1834, v1835) = (v1495, 0u32, splat(0u32 as u32));
																				'l199: loop {
																					v1837 = { let c0: R<8> = add_r(v428, splat(v1834 as u32)); b3_tape_size(cx, fp.wrapping_add(51712), v1833[0], v1833[1], v1833[2], v1833[3], v1833[4], v1833[5], v1833[6], v1833[7], v187, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																					v1842 = bsl_r(v1833, orr_r(v1835, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cgt_r(v1837, splat(1u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1834 as u32) % 32) as i32))); r += 1; } R(_o) })), v1835);
																					v1843 = bic_r(v1833, v432);
																					v1844 = any(&v1843);
																					if v1844 {
																						v1851 = v1834.wrapping_add(1u32);
																						if v1844 {
																							if ((v1851 < 32u32)) {
																								(v1833, v1834, v1835) = (v1843, v1851, v1842);
																								continue 'l199;
																							} else {
																								v1846 = v1842;
																								break 'b200;
																							}
																						} else {
																							v1846 = v1842;
																							break 'b200;
																						}
																					} else {
																						v1846 = v1842;
																						break 'b200;
																					}
																				}
																			} else {
																				v1846 = splat(0u32 as u32);
																				break 'b200;
																			}
																		}
																		v1847 = bic_r(v1495, v432);
																		(v1517, v1518) = (v1847, v1846);
																		break 'b144;
																	} else {
																		if ((v1501 == 21u32)) {
																			'b221: {
																				v1859 = any(&v1495);
																				if v1859 {
																					(v1863, v1864, v1865) = (v1495, 0u32, splat(0u32 as u32));
																					'l220: loop {
																						v1866 = add_r(v428, splat(v1864 as u32));
																						v1867 = b4_tape_end_of(cx, fp.wrapping_add(51712), v1863[0], v1863[1], v1863[2], v1863[3], v1863[4], v1863[5], v1863[6], v1863[7], v187, v1866[0], v1866[1], v1866[2], v1866[3], v1866[4], v1866[5], v1866[6], v1866[7]);
																						v1868 = b5_tape_first_child(cx, fp.wrapping_add(51712), v1863[0], v1863[1], v1863[2], v1863[3], v1863[4], v1863[5], v1863[6], v1863[7], v187, v1866[0], v1866[1], v1866[2], v1866[3], v1866[4], v1866[5], v1866[6], v1866[7]);
																						(v1875, v1876, v1877, v1878) = (v1863, v1868, splat(if false { u32::MAX } else { 0 }), v30);
																						'l242: loop {
																							'b279: {
																								v1879 = any(&v1875);
																								if v1879 {
																									v1890 = cne_r(v1876, splat(4294967295u32 as u32));
																									v1891 = and_r(v1875, v1890);
																									v1892 = any(&v1891);
																									if v1892 {
																										v1895 = b6_tape_flags(cx, fp.wrapping_add(51712), v1891[0], v1891[1], v1891[2], v1891[3], v1891[4], v1891[5], v1891[6], v1891[7], v187, v1876[0], v1876[1], v1876[2], v1876[3], v1876[4], v1876[5], v1876[6], v1876[7]);
																										v1898 = cne_r(and_r(v1895, splat(1u32 as u32)), splat(0u32 as u32));
																										v1899 = and_r(v1891, v1898);
																										v1900 = bsl_r(v1899, splat(if true { u32::MAX } else { 0 }), v1877);
																										v1901 = orr_r(v1878, v1899);
																										v1902 = bic_r(v1891, v1901);
																										v1903 = bic_r(v1902, v432);
																										v1904 = any(&v1903);
																										if v1904 {
																											v1907 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1903[0], v1903[1], v1903[2], v1903[3], v1903[4], v1903[5], v1903[6], v1903[7], v187, v1876[0], v1876[1], v1876[2], v1876[3], v1876[4], v1876[5], v1876[6], v1876[7], v1867[0], v1867[1], v1867[2], v1867[3], v1867[4], v1867[5], v1867[6], v1867[7]);
																											(v1875, v1876, v1877, v1878) = (v1903, v1907, v1900, v1901);
																											continue 'l242;
																										} else {
																											v1881 = v1900;
																											break 'b279;
																										}
																									} else {
																										v1881 = v1877;
																										break 'b279;
																									}
																								} else {
																									v1881 = v1877;
																									break 'b279;
																								}
																							}
																							v1882 = bic_r(v1863, v432);
																							v1886 = bsl_r(v1882, orr_r(v1865, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1881, splat(1)).0[r], vdupq_n_s32((((v1864 as u32) % 32) as i32))); r += 1; } R(_o) })), v1865);
																							v1887 = any(&v1882);
																							if v1887 {
																								v1910 = v1864.wrapping_add(1u32);
																								if v1887 {
																									if ((v1910 < 32u32)) {
																										(v1863, v1864, v1865) = (v1882, v1910, v1886);
																										continue 'l220;
																									} else {
																										v1870 = v1886;
																										break 'b221;
																									}
																								} else {
																									v1870 = v1886;
																									break 'b221;
																								}
																							} else {
																								v1870 = v1886;
																								break 'b221;
																							}
																						}
																					}
																				} else {
																					v1870 = splat(0u32 as u32);
																					break 'b221;
																				}
																			}
																			v1871 = bic_r(v1495, v432);
																			(v1517, v1518) = (v1871, v1870);
																			break 'b144;
																		} else {
																			if ((v1501 == 22u32)) {
																				'b244: {
																					v1918 = any(&v1495);
																					if v1918 {
																						(v1922, v1923, v1924) = (v1495, 0u32, splat(0u32 as u32));
																						'l243: loop {
																							v1925 = add_r(v428, splat(v1923 as u32));
																							v1926 = b8_tape_siblings_end(cx, fp.wrapping_add(51712), v1922[0], v1922[1], v1922[2], v1922[3], v1922[4], v1922[5], v1922[6], v1922[7], v187, v1925[0], v1925[1], v1925[2], v1925[3], v1925[4], v1925[5], v1925[6], v1925[7]);
																							v1927 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1922[0], v1922[1], v1922[2], v1922[3], v1922[4], v1922[5], v1922[6], v1922[7], v187, v1925[0], v1925[1], v1925[2], v1925[3], v1925[4], v1925[5], v1925[6], v1925[7], v1926[0], v1926[1], v1926[2], v1926[3], v1926[4], v1926[5], v1926[6], v1926[7]);
																							(v1934, v1935, v1936, v1937) = (v1922, v1927, splat(if false { u32::MAX } else { 0 }), v30);
																							'l262: loop {
																								'b304: {
																									v1938 = any(&v1934);
																									if v1938 {
																										v1949 = cne_r(v1935, splat(4294967295u32 as u32));
																										v1950 = and_r(v1934, v1949);
																										v1951 = any(&v1950);
																										if v1951 {
																											v1954 = b6_tape_flags(cx, fp.wrapping_add(51712), v1950[0], v1950[1], v1950[2], v1950[3], v1950[4], v1950[5], v1950[6], v1950[7], v187, v1935[0], v1935[1], v1935[2], v1935[3], v1935[4], v1935[5], v1935[6], v1935[7]);
																											v1957 = cne_r(and_r(v1954, splat(1u32 as u32)), splat(0u32 as u32));
																											v1958 = and_r(v1950, v1957);
																											v1959 = bsl_r(v1958, splat(if true { u32::MAX } else { 0 }), v1936);
																											v1960 = orr_r(v1937, v1958);
																											v1961 = bic_r(v1950, v1960);
																											v1962 = bic_r(v1961, v432);
																											v1963 = any(&v1962);
																											if v1963 {
																												v1966 = b7_tape_next_in(cx, fp.wrapping_add(51712), v1962[0], v1962[1], v1962[2], v1962[3], v1962[4], v1962[5], v1962[6], v1962[7], v187, v1935[0], v1935[1], v1935[2], v1935[3], v1935[4], v1935[5], v1935[6], v1935[7], v1926[0], v1926[1], v1926[2], v1926[3], v1926[4], v1926[5], v1926[6], v1926[7]);
																												(v1934, v1935, v1936, v1937) = (v1962, v1966, v1959, v1960);
																												continue 'l262;
																											} else {
																												v1940 = v1959;
																												break 'b304;
																											}
																										} else {
																											v1940 = v1936;
																											break 'b304;
																										}
																									} else {
																										v1940 = v1936;
																										break 'b304;
																									}
																								}
																								v1941 = bic_r(v1922, v432);
																								v1945 = bsl_r(v1941, orr_r(v1924, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1940, splat(1)).0[r], vdupq_n_s32((((v1923 as u32) % 32) as i32))); r += 1; } R(_o) })), v1924);
																								v1946 = any(&v1941);
																								if v1946 {
																									v1969 = v1923.wrapping_add(1u32);
																									if v1946 {
																										if ((v1969 < 32u32)) {
																											(v1922, v1923, v1924) = (v1941, v1969, v1945);
																											continue 'l243;
																										} else {
																											v1929 = v1945;
																											break 'b244;
																										}
																									} else {
																										v1929 = v1945;
																										break 'b244;
																									}
																								} else {
																									v1929 = v1945;
																									break 'b244;
																								}
																							}
																						}
																					} else {
																						v1929 = splat(0u32 as u32);
																						break 'b244;
																					}
																				}
																				v1930 = bic_r(v1495, v432);
																				(v1517, v1518) = (v1930, v1929);
																				break 'b144;
																			} else {
																				'b246: {
																					v1920 = any(&v1495);
																					if v1920 {
																						(v1977, v1978, v1979) = (v1495, 0u32, splat(0u32 as u32));
																						'l245: loop {
																							'b283: {
																								v1980 = fla((fp as u64).wrapping_add(44032), 4);
																								v1982 = ((v1978 as u64)).wrapping_mul(4u64);
																								v2159 = v1982.wrapping_shl(5u64 as u32);
																								v1984 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44032).wrapping_add((v2159 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1986 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1984.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1988 = cne_r(v1986, splat(0u32 as u32));
																								v1989 = and_r(v1977, v1988);
																								v1990 = any(&v1989);
																								if v1990 {
																									v1997 = fla((fp as u64).wrapping_add(35840), 4);
																									v2161 = v1982.wrapping_shl(5u64 as u32);
																									v1999 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(35840).wrapping_add((v2161 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v2002 = add64(splat64(v442 as u64), mul64(cat_w(v1999, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
																									(v2009, v2010, v2011, v2012) = (v1989, 0u32, splat(if false { u32::MAX } else { 0 }), v30);
																									'l282: loop {
																										'b329: {
																											v2013 = any(&v2009);
																											if v2013 {
																												v2023 = clt_r(splat(v2010 as u32), v1986);
																												v2024 = and_r(v2009, v2023);
																												v2025 = any(&v2024);
																												if v2025 {
																													v2028 = add64(v2002, splat64(8u64 as u64));
																													v2030 = ((v2010 as u64)).wrapping_mul(2u64);
																													v2032 = ld_u16((0u64.wrapping_add((v442 as u64)).wrapping_add(8u64).wrapping_add((v2030 as u64))) as *const u8, ix_on(v2024, v1999), 24);
																													v2033 = v2032;
																													v2035 = ceq_r(v2033, splat(v1502 as u32));
																													v2036 = and_r(v2024, v2035);
																													v2037 = bsl_r(v2036, splat(if true { u32::MAX } else { 0 }), v2011);
																													v2038 = orr_r(v2012, v2036);
																													v2039 = bic_r(v2024, v2038);
																													v2040 = bic_r(v2039, v432);
																													v2042 = cgt_r(v2033, splat(v1502 as u32));
																													v2043 = and_r(v2040, v2042);
																													v2044 = orr_r(v2038, v2043);
																													v2045 = bic_r(v2024, v2044);
																													v2046 = bic_r(v2045, v432);
																													v2047 = any(&v2046);
																													if v2047 {
																														v2050 = v2010.wrapping_add(1u32);
																														(v2009, v2010, v2011, v2012) = (v2046, v2050, v2037, v2044);
																														continue 'l282;
																													} else {
																														v2015 = v2037;
																														break 'b329;
																													}
																												} else {
																													v2015 = v2011;
																													break 'b329;
																												}
																											} else {
																												v2015 = v2011;
																												break 'b329;
																											}
																										}
																										v2016 = bic_r(v1989, v432);
																										v2020 = bsl_r(v2016, orr_r(v1979, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v2015, splat(1)).0[r], vdupq_n_s32((((v1978 as u32) % 32) as i32))); r += 1; } R(_o) })), v1979);
																										v2005 = v2020;
																										break 'b283;
																									}
																								} else {
																									v2005 = v1979;
																									break 'b283;
																								}
																							}
																							v2006 = bic_r(v1977, v432);
																							v2007 = any(&v2006);
																							if v2007 {
																								v2053 = v1978.wrapping_add(1u32);
																								if v2007 {
																									if ((v2053 < 32u32)) {
																										(v1977, v1978, v1979) = (v2006, v2053, v2005);
																										continue 'l245;
																									} else {
																										v1992 = v2005;
																										break 'b246;
																									}
																								} else {
																									v1992 = v2005;
																									break 'b246;
																								}
																							} else {
																								v1992 = v2005;
																								break 'b246;
																							}
																						}
																					} else {
																						v1992 = splat(0u32 as u32);
																						break 'b246;
																					}
																				}
																				v1993 = bic_r(v1495, v432);
																				(v1517, v1518) = (v1993, v1992);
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
													v1519 = any(&v1517);
													if v1519 {
														v2062 = v1496.wrapping_mul(v73).wrapping_add(v251);
														stj_u32(v1517, v1518, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((v2062 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_sub((v251 as u64)))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
														break 'b174;
													} else {
														break 'b174;
													}
												}
												v1510 = bic_r(v1495, v432);
												v1511 = any(&v1510);
												if v1511 {
													v2070 = v1496.wrapping_add(1u32);
													if v1511 {
														if ((v2070 < v71)) {
															(v1495, v1496) = (v1510, v2070);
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
