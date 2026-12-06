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
	core::array::from_fn(|j| x[j] as u64 | (x[j + 32] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	regs16(core::array::from_fn(|j| if j < 32 { a[j] as u32 } else { (a[j - 32] >> 32) as u32 }))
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
	core::array::from_fn(|j| b.wrapping_add((i[j] as u64).wrapping_mul(s)))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	r64(core::array::from_fn(|j| (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned()))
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
	r64(core::array::from_fn(|j| b.wrapping_add((j as u64).wrapping_mul(s))))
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
		let a: R<8> = R(core::array::from_fn(|r| vld1q_u32(s.add(4 * r))));
		let o: R<8> = R(core::array::from_fn(|r| vld1q_u32(d.add(4 * r))));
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
		let o: R<8> = R(core::array::from_fn(|r| vld1q_u32(d.add(4 * r))));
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
/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's)`, each lane's at
/// its place and the lane times its bytes, else once, in the first lane's.
#[inline(never)]
unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool)]) {
	for &(j, off, n, each) in at {
		let s = argv.wrapping_add(j).read_unaligned();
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
	let mut v8: R<8>;
	let mut v16: u32;
	let mut v24: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<8>;
	let mut v45: u32;
	let mut v46: R<8>;
	let mut v51: u32;
	let mut v52: R<8>;
	let mut v77: R<8>;
	let mut v60: u32;
	let mut v62: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v73: u32;
	let mut v75: R<8>;
	let mut v80: u64;
	let mut v87: u64;
	let mut v85: u64;
	let mut v89: R<8>;
	let mut v90: R<16>;
	let mut v97: R<16>;
	let mut v100: R<16>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v114: u32;
	let mut v120: u32;
	let mut v121: R<8>;
	let mut v122: u64;
	let mut v124: R<16>;
	let mut v127: R<16>;
	let mut v141: R<8>;
	let mut v142: R<16>;
	let mut v130: R<16>;
	let mut v132: u64;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v137: R<16>;
	let mut v169: R<8>;
	let mut v170: R<16>;
	let mut v145: R<16>;
	let mut v147: R<8>;
	let mut v152: u32;
	let mut v155: R<8>;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: bool;
	let mut v175: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: u64;
	let mut v182: R<16>;
	let mut v185: R<8>;
	let mut v196: R<16>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v194: R<16>;
	let mut v205: R<8>;
	let mut v206: R<16>;
	let mut v199: R<8>;
	let mut v209: R<16>;
	let mut v224: R<8>;
	let mut v225: R<16>;
	let mut v211: R<8>;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: u64;
	let mut v218: R<16>;
	let mut v228: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: R<16>;
	let mut v233: R<16>;
	let mut v234: R<16>;
	let mut v235: R<16>;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: bool;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: bool;
	let mut v240: R<8>;
	let mut v266: R<8>;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v278: R<16>;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v281: R<16>;
	let mut v282: u64;
	let mut v283: R<16>;
	let mut v284: R<16>;
	let mut v287: R<16>;
	let mut v289: R<16>;
	let mut v291: R<16>;
	let mut v295: R<16>;
	let mut v296: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<16>;
	let mut v307: R<16>;
	let mut v309: R<16>;
	let mut v310: R<16>;
	let mut v312: R<8>;
	let mut v314: R<8>;
	let mut v245: u32;
	let mut v249: u32;
	let mut v252: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v258: R<16>;
	let mut v317: R<8>;
	let mut v320: R<16>;
	let mut v341: R<8>;
	let mut v342: R<16>;
	let mut v323: R<8>;
	let mut v325: R<8>;
	let mut v327: R<8>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v334: R<16>;
	let mut v345: u64;
	let mut v352: u64;
	let mut v350: u64;
	let mut v353: R<16>;
	'b3: {
		v8 = k;
		v16 = 0u32;
		v24 = 0u64;
		v35 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v38 = (v35.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v39 = 1u32.wrapping_add(a3);
		v40 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v45 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v46 = mul_r(v40, splat(v45 as u32));
		v51 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = add_r(v46, splat(v51 as u32));
		if ((v39 == 0u32)) {
			v77 = v52;
			break 'b3;
		} else {
			v60 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v62 = sub_r(splat(v60 as u32), R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v64 = clt_r(v62, splat(1024u32 as u32));
			v65 = bic_r(v8, v64);
			v66 = bsl_r(v65, splat(1024u32 as u32), v62);
			v73 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(v39)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v75 = add_r(v52, mul_r(v66, splat(v73 as u32)));
			v77 = v75;
			break 'b3;
		}
	}
	'b6: {
		if ((v38 >= 8u32)) {
			v80 = (!0u64);
			v87 = v80;
			break 'b6;
		} else {
			v85 = 1u64.wrapping_shl(((v38.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v87 = v85;
			break 'b6;
		}
	}
	'b11: {
		v89 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v38 as u32));
		v90 = cat_w(v77, R([vdupq_n_u32(0); 8]));
		v97 = lda_u64(add64(splat64(a0 as u64), add64(v90, cat_w(v89, R([vdupq_n_u32(0); 8])))), v8);
		v100 = and_r(v97, splat64(v87 as u64));
		v102 = eq64(v100, splat64(v87 as u64));
		v103 = and_r(v8, v102);
		v104 = bic_r(v8, v102);
		v105 = any(&v103);
		if v105 {
			'b12: {
				v108 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v114 = (((a1.wrapping_add((((44u32.wrapping_add(v108).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v120 = (((a1.wrapping_add((((60u32.wrapping_add(v108).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v121 = mul_r(v40, splat(4u32 as u32));
				v122 = (v120 as u64);
				v124 = add64(splat64(v122 as u64), cat_w(v121, R([vdupq_n_u32(0); 8])));
				if v105 {
					v141 = ld_u32((0u64.wrapping_add((v122 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v121), 1);
					v142 = cat_w(v141, R([vdupq_n_u32(0); 8]));
					v130 = v142;
					break 'b12;
				} else {
					v130 = splat64(v24 as u64);
					break 'b12;
				}
			}
			'b15: {
				v132 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v134 = lo::<8, 16>(and_r(v130, splat64(v132 as u64)));
				v135 = add_r(v121, splat(4u32 as u32));
				v137 = add64(splat64(v122 as u64), cat_w(v135, R([vdupq_n_u32(0); 8])));
				if v105 {
					v169 = ld_u32((0u64.wrapping_add((v122 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v135), 1);
					v170 = cat_w(v169, R([vdupq_n_u32(0); 8]));
					v145 = v170;
					break 'b15;
				} else {
					v145 = splat64(v24 as u64);
					break 'b15;
				}
			}
			'b20: {
				v147 = lo::<8, 16>(and_r(v145, splat64(v132 as u64)));
				v152 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v155 = sub_r(splat(v152.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v121);
				v157 = clt_r(splat(4u32 as u32), v155);
				v158 = bic_r(v103, v157);
				v159 = bsl_r(v158, v155, splat(4u32 as u32));
				v161 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v163 = ceq_r(v161, splat(0u32 as u32));
				v164 = bic_r(v103, v163);
				v165 = any(&v164);
				if v165 {
					'b23: {
						v175 = add_r(v134, mul_r(splat(2u32 as u32), sub_r(v161, splat(1u32 as u32))));
						v177 = clt_r(v175, v147);
						v178 = bic_r(v164, v177);
						v179 = bsl_r(v178, v147, v175);
						v180 = (v114 as u64);
						v182 = add64(splat64(v180 as u64), cat_w(v179, R([vdupq_n_u32(0); 8])));
						if v165 {
							if v165 {
								v205 = ld_u16((0u64.wrapping_add((v180 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v164, v179), 1);
								v206 = cat_w(v205, R([vdupq_n_u32(0); 8]));
								v196 = v206;
								break 'b23;
							} else {
								v196 = splat64(v24 as u64);
								break 'b23;
							}
						} else {
							v196 = splat64(v24 as u64);
							break 'b23;
						}
					}
					v199 = bsl_r(v164, (lo::<8, 16>(and_r(v196, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v185 = v199;
					break 'b20;
				} else {
					v185 = splat(0u32 as u32);
					break 'b20;
				}
			}
			'b28: {
				v187 = add_r(v134, mul_r(splat(2u32 as u32), v161));
				v189 = clt_r(v187, v147);
				v190 = bic_r(v103, v189);
				v191 = bsl_r(v190, v147, v187);
				v192 = (v114 as u64);
				v194 = add64(splat64(v192 as u64), cat_w(v191, R([vdupq_n_u32(0); 8])));
				if v105 {
					if v105 {
						v224 = ld_u16((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v191), 1);
						v225 = cat_w(v224, R([vdupq_n_u32(0); 8]));
						v209 = v225;
						break 'b28;
					} else {
						v209 = splat64(v24 as u64);
						break 'b28;
					}
				} else {
					v209 = splat64(v24 as u64);
					break 'b28;
				}
			}
			v211 = lo::<8, 16>(and_r(v209, splat64(65535u64 as u64)));
			v213 = add_r(v134, mul_r(splat(2u32 as u32), v159));
			v214 = and_r(a4, splat(255u32 as u32));
			v215 = (9259542123273814144u64 as u64);
			v218 = mul64(cat_w(v214, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v228, v229, v230, v231, v232, v233, v234, v235, v236, v237) = (v103, v185, splat(v16 as u32), splat(v16 as u32), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat64(v24 as u64), splat(v16 as u32), v185);
			'l29: loop {
				'b34: {
					v238 = any(&v228);
					if v238 {
						v261 = clt_r(v229, v211);
						v262 = and_r(v228, v261);
						v263 = any(&v262);
						if v263 {
							v266 = add_r(v213, v229);
							v268 = clt_r(v266, v147);
							v269 = and_r(v262, v268);
							v270 = bic_r(v262, v268);
							v272 = bsl_r(v270, v147, bsl_r(v269, v266, v230));
							v273 = bsl_r(v262, v272, v231);
							v278 = ld_u64((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v262, v273), 1);
							v279 = bsl_w(v262, v278, v232);
							v280 = bsl_w(v262, v279, v233);
							v281 = bsl_w(v262, v280, v234);
							v282 = (v215 as u64);
							v283 = orr_r(v281, splat64(v282 as u64));
							v284 = v218;
							v287 = sub64(v283, and_r(v284, splat64(((!v282)) as u64)));
							v289 = and_r(mvn_r(v281), v284);
							v291 = mvn_r(eor_r(v281, v284));
							v295 = and_r(splat64(v282 as u64), orr_r(v289, and_r(v291, mvn_r(v287))));
							v296 = sub_r(v211, v229);
							v298 = cge_r(v296, splat(8u32 as u32));
							v299 = and_r(v262, v298);
							v300 = bic_r(v262, v298);
							v301 = bsl_w(v299, v295, v235);
							v307 = bsl_w(v300, and_r(v295, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v296), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v301);
							v309 = v307;
							v310 = { let w0 = l64(v309); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v312 = bsl_r(v262, (lo::<8, 16>(v310)), v236);
							v314 = bsl_r(v262, add_r(v237, v312), v237);
							if v263 {
								v317 = add_r(v229, splat(8u32 as u32));
								(v228, v229, v230, v231, v232, v233, v234, v235, v236, v237) = (v262, v317, v272, v273, v279, v280, v281, v307, v312, v314);
								continue 'l29;
							} else {
								v240 = v314;
								break 'b34;
							}
						} else {
							v240 = v237;
							break 'b34;
						}
					} else {
						v240 = v237;
						break 'b34;
					}
				}
				'b41: {
					v245 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v249 = (v245.wrapping_shr(((v108.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v252 = add_r(v134, mul_r(splat(2u32 as u32), sub_r(v159, splat(1u32 as u32))));
					v254 = clt_r(v252, v147);
					v255 = bic_r(v103, v254);
					v256 = bsl_r(v255, v147, v252);
					v258 = add64(splat64(v192 as u64), cat_w(v256, R([vdupq_n_u32(0); 8])));
					if v105 {
						if v105 {
							v341 = ld_u16((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v256), 1);
							v342 = cat_w(v341, R([vdupq_n_u32(0); 8]));
							v320 = v342;
							break 'b41;
						} else {
							v320 = splat64(v24 as u64);
							break 'b41;
						}
					} else {
						v320 = splat64(v24 as u64);
						break 'b41;
					}
				}
				'b44: {
					v323 = add_r(v213, (lo::<8, 16>(and_r(v320, splat64(65535u64 as u64)))));
					v325 = add_r(v323, mul_r(v240, splat(v249 as u32)));
					v327 = clt_r(v325, v147);
					v328 = bic_r(v103, v327);
					v329 = bsl_r(v328, v147, v325);
					v334 = ld_u64((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v329), 1);
					if ((v249 >= 8u32)) {
						v345 = (!0u64);
						v352 = v345;
						break 'b44;
					} else {
						v350 = 1u64.wrapping_shl(((v249.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v352 = v350;
						break 'b44;
					}
				}
				v353 = and_r(v334, splat64(v352 as u64));
				v127 = v353;
				break 'b11;
			}
		} else {
			v127 = splat64(v24 as u64);
			break 'b11;
		}
	}
	return bsl_w(v104, v100, v127);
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
		{ let i = words8(v48); stj_u32(v52, bsl_r(v84, v85, orr_r(splat(2147483648u32 as u32), v85)), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
		{ let i = words8(v48); stj_u32(v51, bsl_r(v83, v84, orr_r(splat(2147483648u32 as u32), v84)), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 25088);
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
