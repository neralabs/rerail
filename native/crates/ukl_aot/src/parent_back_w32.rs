//! `parent_back` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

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
unsafe fn b1_clif_f16_get(cx: Cx, k: R<8>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<8>) -> R<16> {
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
	let mut v318: R<8>;
	let mut v321: R<16>;
	let mut v342: R<8>;
	let mut v343: R<16>;
	let mut v324: R<8>;
	let mut v326: R<8>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v335: R<16>;
	let mut v346: u64;
	let mut v353: u64;
	let mut v351: u64;
	let mut v354: R<16>;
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
								v318 = bsl_r(v262, add_r(v229, splat(8u32 as u32)), v229);
								(v228, v229, v230, v231, v232, v233, v234, v235, v236, v237) = (v262, v318, v272, v273, v279, v280, v281, v307, v312, v314);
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
							v342 = ld_u16((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v256), 1);
							v343 = cat_w(v342, R([vdupq_n_u32(0); 8]));
							v321 = v343;
							break 'b41;
						} else {
							v321 = splat64(v24 as u64);
							break 'b41;
						}
					} else {
						v321 = splat64(v24 as u64);
						break 'b41;
					}
				}
				'b44: {
					v324 = add_r(v213, (lo::<8, 16>(and_r(v321, splat64(65535u64 as u64)))));
					v326 = add_r(v324, mul_r(v240, splat(v249 as u32)));
					v328 = clt_r(v326, v147);
					v329 = bic_r(v103, v328);
					v330 = bsl_r(v329, v147, v326);
					v335 = ld_u64((0u64.wrapping_add((v192 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v103, v330), 1);
					if ((v249 >= 8u32)) {
						v346 = (!0u64);
						v353 = v346;
						break 'b44;
					} else {
						v351 = 1u64.wrapping_shl(((v249.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v353 = v351;
						break 'b44;
					}
				}
				v354 = and_r(v335, splat64(v353 as u64));
				v127 = v354;
				break 'b11;
			}
		} else {
			v127 = splat64(v24 as u64);
			break 'b11;
		}
	}
	return bsl_w(v104, v100, v127);
}

/// `parent_back`'s chunk of some lanes.
unsafe fn b0_parent_back_p(cx: Cx, k: R<8>) {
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
	let mut v23: u32;
	let mut v30: bool;
	let mut v32: u64;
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
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v58: u32;
	let mut v63: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: R<8>;
	let mut v88: bool;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v95: R<8>;
	let mut v93: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v110: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v113: R<8>;
	let mut v117: bool;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: bool;
	let mut v140: R<8>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v143: R<8>;
	let mut v144: u32;
	let mut v120: R<8>;
	let mut v146: u32;
	let mut v147: u32;
	let mut v135: R<8>;
	let mut v154: bool;
	let mut v155: R<8>;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v160: R<8>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v150: R<8>;
	let mut v152: bool;
	let mut v173: R<8>;
	let mut v176: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: bool;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v186: bool;
	let mut v190: R<16>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: u64;
	let mut v195: R<8>;
	let mut v196: bool;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: u64;
	let mut v323: R<8>;
	let mut v324: bool;
	let mut v327: R<8>;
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
	let mut v246: R<16>;
	let mut v247: R<16>;
	let mut v333: R<8>;
	let mut v334: R<16>;
	let mut v337: R<8>;
	let mut v338: R<8>;
	let mut v340: R<16>;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v343: bool;
	let mut v346: R<16>;
	let mut v329: R<8>;
	let mut v330: R<8>;
	let mut v331: bool;
	let mut v213: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<16>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: bool;
	let mut v248: bool;
	let mut v364: R<8>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: R<16>;
	let mut v370: R<8>;
	let mut v371: R<8>;
	let mut v372: bool;
	let mut v348: R<16>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v357: R<8>;
	let mut v361: R<8>;
	let mut v395: R<8>;
	let mut v398: R<16>;
	let mut v402: R<8>;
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
	let mut v253: u64;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v375: R<8>;
	let mut v378: R<8>;
	let mut v379: R<8>;
	let mut v380: R<16>;
	let mut v381: R<16>;
	let mut v382: R<8>;
	let mut v383: R<8>;
	let mut v385: R<8>;
	let mut v386: R<8>;
	let mut v387: R<16>;
	let mut v388: R<8>;
	let mut v389: R<8>;
	let mut v392: R<16>;
	let mut v406: R<8>;
	let mut v407: R<8>;
	let mut v408: R<8>;
	let mut v409: bool;
	let mut v261: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<16>;
	let mut v266: R<8>;
	let mut v267: bool;
	let mut v251: R<8>;
	let mut v413: R<8>;
	let mut v414: R<8>;
	let mut v415: R<8>;
	let mut v416: R<8>;
	let mut v417: R<8>;
	let mut v418: R<16>;
	let mut v419: R<16>;
	let mut v420: R<8>;
	let mut v270: R<8>;
	let mut v271: R<16>;
	let mut v272: R<16>;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v278: R<16>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v281: bool;
	let mut v284: R<16>;
	let mut v285: R<16>;
	let mut v421: bool;
	let mut v289: R<8>;
	let mut v292: R<8>;
	let mut v293: R<8>;
	let mut v294: R<16>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: bool;
	let mut v286: R<16>;
	let mut v433: bool;
	let mut v423: R<8>;
	let mut v300: R<8>;
	let mut v303: R<8>;
	let mut v304: R<8>;
	let mut v305: R<16>;
	let mut v306: R<16>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v310: R<8>;
	let mut v311: R<8>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v314: R<8>;
	let mut v316: R<16>;
	let mut v437: R<8>;
	let mut v440: R<8>;
	let mut v443: R<8>;
	let mut v425: R<8>;
	let mut v428: R<8>;
	let mut v429: R<8>;
	let mut v430: bool;
	let mut v444: R<8>;
	let mut v445: R<8>;
	let mut v446: bool;
	let mut v564: R<8>;
	let mut v566: R<8>;
	let mut v567: R<8>;
	let mut v568: u64;
	let mut v569: R<8>;
	let mut v570: bool;
	let mut v573: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v454: R<8>;
	let mut v455: R<8>;
	let mut v456: R<8>;
	let mut v463: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: bool;
	let mut v579: R<8>;
	let mut v580: R<16>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v586: R<16>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v589: bool;
	let mut v624: R<8>;
	let mut v625: R<16>;
	let mut v626: R<16>;
	let mut v627: R<16>;
	let mut v577: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v476: R<8>;
	let mut v593: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: R<16>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v601: bool;
	let mut v628: bool;
	let mut v478: R<8>;
	let mut v479: R<8>;
	let mut v480: bool;
	let mut v604: R<8>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v609: R<16>;
	let mut v610: R<16>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: R<16>;
	let mut v617: R<8>;
	let mut v618: R<8>;
	let mut v621: R<16>;
	let mut v633: u64;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: bool;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v485: u64;
	let mut v486: R<16>;
	let mut v487: R<8>;
	let mut v488: bool;
	let mut v491: R<8>;
	let mut v492: R<16>;
	let mut v493: R<16>;
	let mut v494: R<8>;
	let mut v641: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: R<16>;
	let mut v646: R<8>;
	let mut v647: bool;
	let mut v631: R<8>;
	let mut v499: R<8>;
	let mut v500: R<16>;
	let mut v501: R<16>;
	let mut v504: R<8>;
	let mut v505: R<8>;
	let mut v507: R<16>;
	let mut v508: R<8>;
	let mut v509: R<8>;
	let mut v510: bool;
	let mut v513: R<16>;
	let mut v514: R<16>;
	let mut v495: R<8>;
	let mut v496: R<8>;
	let mut v497: bool;
	let mut v650: R<8>;
	let mut v651: R<16>;
	let mut v652: R<16>;
	let mut v655: R<8>;
	let mut v656: R<8>;
	let mut v658: R<16>;
	let mut v659: R<8>;
	let mut v660: R<8>;
	let mut v661: bool;
	let mut v664: R<16>;
	let mut v665: R<16>;
	let mut v528: R<8>;
	let mut v531: R<8>;
	let mut v532: R<8>;
	let mut v533: R<16>;
	let mut v534: R<8>;
	let mut v535: R<8>;
	let mut v536: bool;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v520: R<8>;
	let mut v521: R<8>;
	let mut v524: R<8>;
	let mut v525: R<8>;
	let mut v560: R<8>;
	let mut v669: R<8>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v674: R<16>;
	let mut v675: R<8>;
	let mut v676: R<8>;
	let mut v677: bool;
	let mut v666: R<16>;
	let mut v539: R<8>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v544: R<16>;
	let mut v545: R<16>;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v549: R<8>;
	let mut v550: R<8>;
	let mut v551: R<16>;
	let mut v552: R<8>;
	let mut v553: R<8>;
	let mut v556: R<16>;
	let mut v680: R<8>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v685: R<16>;
	let mut v686: R<16>;
	let mut v687: R<8>;
	let mut v688: R<8>;
	let mut v690: R<8>;
	let mut v691: R<8>;
	let mut v692: R<16>;
	let mut v693: R<8>;
	let mut v694: R<8>;
	let mut v696: R<16>;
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
		v23 = 0u32;
		v30 = false;
		v32 = 0u64;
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
	(v79, v80, v81, v82, v83) = (v10, splat(v23 as u32), splat(v23 as u32), v22, splat(v23 as u32));
	'l8: loop {
		'b13: {
			v84 = v74.wrapping_add(0u64);
			v85 = (if any(&v79) { AtomicU32::from_ptr((v84 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			v86 = bsl_r(v79, splat(v85 as u32), v80);
			v88 = (words8(clt_r(v86, splat(v77 as u32)))[first(&v79) & 31] != 0);
			if v88 {
				v90 = { let b = bits(&v79); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v84 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v91 = bsl_r(v79, v90, v81);
				v95 = v91;
				break 'b13;
			} else {
				v93 = bsl_r(v79, splat(v77 as u32), v81);
				v95 = v93;
				break 'b13;
			}
		}
		'b17: {
			v97 = cge_r(v95, splat(v77 as u32));
			v98 = and_r(v79, v97);
			v99 = orr_r(v82, v98);
			v100 = bic_r(v79, v99);
			v101 = any(&v100);
			if v101 {
				v103 = mul_r(v95, splat(256u32 as u32));
				v104 = add_r(v103, splat(256u32 as u32));
				v106 = clt_r(v104, splat(v73 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v110 = bsl_r(v108, splat(v73 as u32), bsl_r(v107, v104, v83));
				(v115, v116) = (v100, v103);
				'l16: loop {
					'b24: {
						v117 = any(&v115);
						if v117 {
							v123 = clt_r(v116, v110);
							v124 = and_r(v115, v123);
							v125 = any(&v124);
							if v125 {
								{ let i = words8(v116); stj_u32(v124, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v125 {
									v135 = bsl_r(v124, add_r(v116, splat(1u32 as u32)), v116);
									(v115, v116) = (v124, v135);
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
					{ let b = bits(&v100); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v113 = v110;
					break 'b17;
				}
			} else {
				v113 = v83;
				break 'b17;
			}
		}
		if v101 {
			(v79, v80, v81, v82, v83) = (v100, v86, v95, v99, v113);
			continue 'l8;
		} else {
			(v140, v141, v142, v143, v144) = (v10, v23, v30, v22, 0u32);
			'l25: loop {
				'b30: {
					v146 = (if any(&v140) { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					v147 = if any(&v140) { v146 } else { v141 };
					if ((v147 >= v77)) {
						v154 = if any(&v140) { true } else { v142 };
						v155 = orr_r(v143, v140);
						(v158, v159) = (v155, v154);
						break 'b30;
					} else {
						(v158, v159) = (v143, v142);
						break 'b30;
					}
				}
				'b35: {
					v160 = bic_r(v140, v158);
					v161 = any(&v160);
					if v161 {
						v164 = if any(&v160) { v144.wrapping_add(1u32) } else { v144 };
						if v161 {
							if ((v164 < 65536u32)) {
								(v140, v141, v142, v143, v144) = (v160, v147, v159, v158, v164);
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
					v150 = bic_r(v10, v158);
					v152 = (!(if any(&v150) { false } else { v159 }));
					if v152 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v176 = sub_r(v68, v69);
				if v152 {
					v179 = clt_r(v68, splat(v37 as u32));
					v180 = and_r(v10, v179);
					v181 = any(&v180);
					if v181 {
						'b54: {
							v190 = add64(splat64(v13 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v192 = ceq_r(v68, splat(0u32 as u32));
							v193 = and_r(v180, v192);
							v194 = (4294967295u32 as u64);
							v195 = bic_r(v180, v193);
							v196 = any(&v195);
							if v196 {
								v199 = sub_r(v68, splat(1u32 as u32));
								v200 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v195, v11, v12, v11, 0u32, v199);
								v203 = eq64(and_r(v200, splat64(1u64 as u64)), splat64(0u64 as u64));
								v204 = and_r(v195, v203);
								v206 = bsl_w(v204, cat_w(v199, R([vdupq_n_u32(0); 8])), splat64(v194 as u64));
								v207 = orr_r(v193, v204);
								v208 = bic_r(v195, v207);
								v209 = any(&v208);
								if v209 {
									v213 = lo::<8, 16>(shr64(v200, (2u64 as u32) % 64));
									v216 = cge_r(sub_r(v213, splat(1u32 as u32)), v68);
									v217 = and_r(v208, v216);
									v218 = bsl_w(v217, splat64(v194 as u64), v206);
									v219 = orr_r(v207, v217);
									v220 = bic_r(v208, v219);
									v221 = any(&v220);
									if v221 {
										v224 = sub_r(v68, v213);
										v227 = ne64(and_r(v200, splat64(2u64 as u64)), splat64(0u64 as u64));
										v228 = and_r(v220, v227);
										v229 = cat_w(v224, R([vdupq_n_u32(0); 8]));
										v230 = bsl_w(v228, v229, v218);
										v231 = orr_r(v219, v228);
										v232 = bic_r(v220, v231);
										v234 = ceq_r(v224, splat(0u32 as u32));
										v235 = and_r(v232, v234);
										v236 = bsl_w(v235, splat64(v194 as u64), v230);
										v237 = orr_r(v231, v235);
										v238 = bic_r(v232, v237);
										v241 = bsl_w(v238, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v229), v236);
										(v244, v245, v246, v247) = (v180, v241, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									} else {
										(v244, v245, v246, v247) = (v180, v218, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									}
								} else {
									(v244, v245, v246, v247) = (v180, v206, splat64(v32 as u64), splat64(v32 as u64));
									break 'b54;
								}
							} else {
								(v244, v245, v246, v247) = (v180, splat64(v194 as u64), splat64(v32 as u64), splat64(v32 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v248 = any(&v244);
								if v248 {
									v253 = 1u64.wrapping_shl(32u64 as u32);
									v256 = ne64(and_r(v245, splat64(v253 as u64)), splat64(0u64 as u64));
									v257 = and_r(v244, v256);
									v258 = any(&v257);
									if v258 {
										'b77: {
											v261 = lo::<8, 16>(v245);
											v263 = ceq_r(v261, splat(0u32 as u32));
											v264 = and_r(v257, v263);
											v265 = bsl_w(v264, splat64(v194 as u64), v246);
											v266 = bic_r(v257, v264);
											v267 = any(&v266);
											if v267 {
												v270 = sub_r(v261, splat(1u32 as u32));
												v271 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v266, v11, v12, v11, 0u32, v270);
												v272 = bsl_w(v266, v271, v247);
												v275 = eq64(and_r(v272, splat64(1u64 as u64)), splat64(0u64 as u64));
												v276 = and_r(v266, v275);
												v278 = bsl_w(v276, cat_w(v270, R([vdupq_n_u32(0); 8])), v265);
												v279 = orr_r(v264, v276);
												v280 = bic_r(v266, v279);
												v281 = any(&v280);
												if v281 {
													v289 = lo::<8, 16>(shr64(v272, (2u64 as u32) % 64));
													v292 = cge_r(sub_r(v289, splat(1u32 as u32)), v261);
													v293 = and_r(v280, v292);
													v294 = bsl_w(v293, splat64(v194 as u64), v278);
													v295 = orr_r(v279, v293);
													v296 = bic_r(v280, v295);
													v297 = any(&v296);
													if v297 {
														v300 = sub_r(v261, v289);
														v303 = ne64(and_r(v272, splat64(2u64 as u64)), splat64(0u64 as u64));
														v304 = and_r(v296, v303);
														v305 = cat_w(v300, R([vdupq_n_u32(0); 8]));
														v306 = bsl_w(v304, v305, v294);
														v307 = orr_r(v295, v304);
														v308 = bic_r(v296, v307);
														v310 = ceq_r(v300, splat(0u32 as u32));
														v311 = and_r(v308, v310);
														v312 = bsl_w(v311, splat64(v194 as u64), v306);
														v313 = orr_r(v307, v311);
														v314 = bic_r(v308, v313);
														v316 = bsl_w(v314, orr_r(splat64(v253 as u64), v305), v312);
														(v284, v285) = (v316, v272);
														break 'b77;
													} else {
														(v284, v285) = (v294, v272);
														break 'b77;
													}
												} else {
													(v284, v285) = (v278, v272);
													break 'b77;
												}
											} else {
												(v284, v285) = (v265, v247);
												break 'b77;
											}
										}
										v286 = bsl_w(v257, v284, v245);
										(v244, v245, v246, v247) = (v257, v286, v284, v285);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8((lo::<8, 16>(v245))); let ys = [0; 32]; let b = bits(&v180); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v184 = clt_r(v68, splat(v37 as u32));
						v185 = and_r(v10, v184);
						v186 = any(&v185);
						if v186 {
							'b57: {
								v320 = ceq_r(v68, splat(0u32 as u32));
								v321 = and_r(v185, v320);
								v322 = (4294967295u32 as u64);
								v323 = bic_r(v185, v321);
								v324 = any(&v323);
								if v324 {
									v333 = sub_r(v68, splat(1u32 as u32));
									v334 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v323, v11, v12, v11, 0u32, v333);
									v337 = eq64(and_r(v334, splat64(1u64 as u64)), splat64(0u64 as u64));
									v338 = and_r(v323, v337);
									v340 = bsl_w(v338, cat_w(v333, R([vdupq_n_u32(0); 8])), splat64(v322 as u64));
									v341 = orr_r(v321, v338);
									v342 = bic_r(v323, v341);
									v343 = any(&v342);
									if v343 {
										v364 = lo::<8, 16>(shr64(v334, (2u64 as u32) % 64));
										v367 = cge_r(sub_r(v364, splat(1u32 as u32)), v68);
										v368 = and_r(v342, v367);
										v369 = bsl_w(v368, splat64(v322 as u64), v340);
										v370 = orr_r(v341, v368);
										v371 = bic_r(v342, v370);
										v372 = any(&v371);
										if v372 {
											v375 = sub_r(v68, v364);
											v378 = ne64(and_r(v334, splat64(2u64 as u64)), splat64(0u64 as u64));
											v379 = and_r(v371, v378);
											v380 = cat_w(v375, R([vdupq_n_u32(0); 8]));
											v381 = bsl_w(v379, v380, v369);
											v382 = orr_r(v370, v379);
											v383 = bic_r(v371, v382);
											v385 = ceq_r(v375, splat(0u32 as u32));
											v386 = and_r(v383, v385);
											v387 = bsl_w(v386, splat64(v322 as u64), v381);
											v388 = orr_r(v382, v386);
											v389 = bic_r(v383, v388);
											v392 = bsl_w(v389, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v380), v387);
											v346 = v392;
											break 'b57;
										} else {
											v346 = v369;
											break 'b57;
										}
									} else {
										v346 = v340;
										break 'b57;
									}
								} else {
									v346 = splat64(v322 as u64);
									break 'b57;
								}
							}
							v348 = v346;
							v352 = ne64(and_r(v348, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v353 = bic_r(v185, v352);
							v354 = lo::<8, 16>(v348);
							v357 = bsl_r(v185, bsl_r(v353, v354, orr_r(splat(2147483648u32 as u32), v354)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v357); let ys = [0; 32]; let b = bits(&v185); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v327 = v357;
							break 'b51;
						} else {
							v327 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v329 = ceq_r(v70, splat(31u32 as u32));
						v330 = and_r(v10, v329);
						v331 = any(&v330);
						if v331 {
							v395 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v398 = add64(splat64(v14 as u64), mul64(cat_w(v395, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v395, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v330); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v406 = cge_r(v68, splat(v37 as u32));
					v407 = and_r(v10, v406);
					v408 = bic_r(v10, v407);
					v409 = any(&v408);
					if v409 {
						(v413, v414, v415, v416, v417, v418, v419, v420) = (v408, splat(0u32 as u32), v327, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), splat64(v32 as u64), splat64(v32 as u64), splat(v23 as u32));
						'l74: loop {
							'b84: {
								v421 = any(&v413);
								if v421 {
									'b85: {
										v433 = (words8(clt_r(v414, splat(7u32 as u32)))[first(&v413) & 31] != 0);
										if v433 {
											v437 = cne_r(and_r(v415, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v440 = bsl_r(v413, and_r(v437, clt_r(v415, splat(4294967294u32 as u32))), splat(if v433 { u32::MAX } else { 0 }));
											v443 = v440;
											break 'b85;
										} else {
											v443 = splat(if v433 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v444 = v443;
									v445 = and_r(v413, v444);
									v446 = any(&v445);
									if v446 {
										'b98: {
											v449 = and_r(v415, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v450 = R(core::array::from_fn(|r| vshlq_u32(v449.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v454 = { let a = at(0u64.wrapping_add((v14 as u64)), v450, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v445); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v455 = bsl_r(v445, v454, v416);
											v456 = cge_r(v449, v176);
											v463 = bsl_r(v445, orr_r(v456, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v455.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v449.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v417);
											v464 = v463;
											v465 = and_r(v445, v464);
											v466 = any(&v465);
											if v466 {
												v472 = { let a = at(0u64.wrapping_add((v13 as u64)), v449, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v465); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v473 = bsl_r(v465, v472, splat(4294967294u32 as u32));
												v476 = v473;
												break 'b98;
											} else {
												v476 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v478 = ceq_r(v476, splat(4294967294u32 as u32));
											v479 = and_r(v445, v478);
											v480 = any(&v479);
											if v480 {
												'b115: {
													v483 = ceq_r(v449, splat(0u32 as u32));
													v484 = and_r(v479, v483);
													v485 = (4294967295u32 as u64);
													v486 = bsl_w(v484, splat64(v485 as u64), v418);
													v487 = bic_r(v479, v484);
													v488 = any(&v487);
													if v488 {
														v499 = sub_r(v449, splat(1u32 as u32));
														v500 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v487, v11, v12, v11, 0u32, v499);
														v501 = bsl_w(v487, v500, v419);
														v504 = eq64(and_r(v501, splat64(1u64 as u64)), splat64(0u64 as u64));
														v505 = and_r(v487, v504);
														v507 = bsl_w(v505, cat_w(v499, R([vdupq_n_u32(0); 8])), v486);
														v508 = orr_r(v484, v505);
														v509 = bic_r(v487, v508);
														v510 = any(&v509);
														if v510 {
															v528 = lo::<8, 16>(shr64(v501, (2u64 as u32) % 64));
															v531 = cge_r(sub_r(v528, splat(1u32 as u32)), v449);
															v532 = and_r(v509, v531);
															v533 = bsl_w(v532, splat64(v485 as u64), v507);
															v534 = orr_r(v508, v532);
															v535 = bic_r(v509, v534);
															v536 = any(&v535);
															if v536 {
																v539 = sub_r(v449, v528);
																v542 = ne64(and_r(v501, splat64(2u64 as u64)), splat64(0u64 as u64));
																v543 = and_r(v535, v542);
																v544 = cat_w(v539, R([vdupq_n_u32(0); 8]));
																v545 = bsl_w(v543, v544, v533);
																v546 = orr_r(v534, v543);
																v547 = bic_r(v535, v546);
																v549 = ceq_r(v539, splat(0u32 as u32));
																v550 = and_r(v547, v549);
																v551 = bsl_w(v550, splat64(v485 as u64), v545);
																v552 = orr_r(v546, v550);
																v553 = bic_r(v547, v552);
																v556 = bsl_w(v553, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v544), v551);
																(v513, v514) = (v556, v501);
																break 'b115;
															} else {
																(v513, v514) = (v533, v501);
																break 'b115;
															}
														} else {
															(v513, v514) = (v507, v501);
															break 'b115;
														}
													} else {
														(v513, v514) = (v486, v419);
														break 'b115;
													}
												}
												v518 = ne64(and_r(v513, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v519 = and_r(v479, v518);
												v520 = bic_r(v479, v518);
												v521 = lo::<8, 16>(v513);
												v524 = bsl_r(v520, v521, bsl_r(v519, orr_r(splat(2147483648u32 as u32), v521), v420));
												v525 = bsl_r(v479, v524, v476);
												(v491, v492, v493, v494) = (v525, v513, v514, v524);
												break 'b110;
											} else {
												(v491, v492, v493, v494) = (v476, v418, v419, v420);
												break 'b110;
											}
										}
										v495 = bsl_r(v445, v491, v415);
										v496 = bic_r(v445, v407);
										v497 = any(&v496);
										if v497 {
											v560 = bsl_r(v496, add_r(v414, splat(1u32 as u32)), v414);
											(v413, v414, v415, v416, v417, v418, v419, v420) = (v496, v560, v495, v455, v463, v492, v493, v494);
											continue 'l74;
										} else {
											v423 = v495;
											break 'b84;
										}
									} else {
										v423 = v415;
										break 'b84;
									}
								} else {
									v423 = v415;
									break 'b84;
								}
							}
							'b92: {
								v425 = cne_r(and_r(v423, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v428 = and_r(v425, clt_r(v423, splat(4294967294u32 as u32)));
								v429 = and_r(v408, v428);
								v430 = any(&v429);
								if v430 {
									'b97: {
										v564 = and_r(v423, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v566 = ceq_r(v564, splat(0u32 as u32));
										v567 = and_r(v429, v566);
										v568 = (4294967295u32 as u64);
										v569 = bic_r(v429, v567);
										v570 = any(&v569);
										if v570 {
											v579 = sub_r(v564, splat(1u32 as u32));
											v580 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v569, v11, v12, v11, 0u32, v579);
											v583 = eq64(and_r(v580, splat64(1u64 as u64)), splat64(0u64 as u64));
											v584 = and_r(v569, v583);
											v586 = bsl_w(v584, cat_w(v579, R([vdupq_n_u32(0); 8])), splat64(v568 as u64));
											v587 = orr_r(v567, v584);
											v588 = bic_r(v569, v587);
											v589 = any(&v588);
											if v589 {
												v593 = lo::<8, 16>(shr64(v580, (2u64 as u32) % 64));
												v596 = cge_r(sub_r(v593, splat(1u32 as u32)), v564);
												v597 = and_r(v588, v596);
												v598 = bsl_w(v597, splat64(v568 as u64), v586);
												v599 = orr_r(v587, v597);
												v600 = bic_r(v588, v599);
												v601 = any(&v600);
												if v601 {
													v604 = sub_r(v564, v593);
													v607 = ne64(and_r(v580, splat64(2u64 as u64)), splat64(0u64 as u64));
													v608 = and_r(v600, v607);
													v609 = cat_w(v604, R([vdupq_n_u32(0); 8]));
													v610 = bsl_w(v608, v609, v598);
													v611 = orr_r(v599, v608);
													v612 = bic_r(v600, v611);
													v614 = ceq_r(v604, splat(0u32 as u32));
													v615 = and_r(v612, v614);
													v616 = bsl_w(v615, splat64(v568 as u64), v610);
													v617 = orr_r(v611, v615);
													v618 = bic_r(v612, v617);
													v621 = bsl_w(v618, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v609), v616);
													(v624, v625, v626, v627) = (v429, v621, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												} else {
													(v624, v625, v626, v627) = (v429, v598, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												}
											} else {
												(v624, v625, v626, v627) = (v429, v586, splat64(v32 as u64), splat64(v32 as u64));
												break 'b97;
											}
										} else {
											(v624, v625, v626, v627) = (v429, splat64(v568 as u64), splat64(v32 as u64), splat64(v32 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v628 = any(&v624);
											if v628 {
												v633 = 1u64.wrapping_shl(32u64 as u32);
												v636 = ne64(and_r(v625, splat64(v633 as u64)), splat64(0u64 as u64));
												v637 = and_r(v624, v636);
												v638 = any(&v637);
												if v638 {
													'b120: {
														v641 = lo::<8, 16>(v625);
														v643 = ceq_r(v641, splat(0u32 as u32));
														v644 = and_r(v637, v643);
														v645 = bsl_w(v644, splat64(v568 as u64), v626);
														v646 = bic_r(v637, v644);
														v647 = any(&v646);
														if v647 {
															v650 = sub_r(v641, splat(1u32 as u32));
															v651 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v646, v11, v12, v11, 0u32, v650);
															v652 = bsl_w(v646, v651, v627);
															v655 = eq64(and_r(v652, splat64(1u64 as u64)), splat64(0u64 as u64));
															v656 = and_r(v646, v655);
															v658 = bsl_w(v656, cat_w(v650, R([vdupq_n_u32(0); 8])), v645);
															v659 = orr_r(v644, v656);
															v660 = bic_r(v646, v659);
															v661 = any(&v660);
															if v661 {
																v669 = lo::<8, 16>(shr64(v652, (2u64 as u32) % 64));
																v672 = cge_r(sub_r(v669, splat(1u32 as u32)), v641);
																v673 = and_r(v660, v672);
																v674 = bsl_w(v673, splat64(v568 as u64), v658);
																v675 = orr_r(v659, v673);
																v676 = bic_r(v660, v675);
																v677 = any(&v676);
																if v677 {
																	v680 = sub_r(v641, v669);
																	v683 = ne64(and_r(v652, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v684 = and_r(v676, v683);
																	v685 = cat_w(v680, R([vdupq_n_u32(0); 8]));
																	v686 = bsl_w(v684, v685, v674);
																	v687 = orr_r(v675, v684);
																	v688 = bic_r(v676, v687);
																	v690 = ceq_r(v680, splat(0u32 as u32));
																	v691 = and_r(v688, v690);
																	v692 = bsl_w(v691, splat64(v568 as u64), v686);
																	v693 = orr_r(v687, v691);
																	v694 = bic_r(v688, v693);
																	v696 = bsl_w(v694, orr_r(splat64(v633 as u64), v685), v692);
																	(v664, v665) = (v696, v652);
																	break 'b120;
																} else {
																	(v664, v665) = (v674, v652);
																	break 'b120;
																}
															} else {
																(v664, v665) = (v658, v652);
																break 'b120;
															}
														} else {
															(v664, v665) = (v645, v627);
															break 'b120;
														}
													}
													v666 = bsl_w(v637, v664, v625);
													(v624, v625, v626, v627) = (v637, v666, v664, v665);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v631 = bsl_r(v429, (lo::<8, 16>(v625)), v423);
										v573 = v631;
										break 'b92;
									}
								} else {
									v573 = v423;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v573); let ys = [0; 32]; let b = bits(&v408); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
	let mut v23: u32;
	let mut v30: bool;
	let mut v32: u64;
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
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v58: u32;
	let mut v63: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: R<8>;
	let mut v88: bool;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v95: R<8>;
	let mut v93: R<8>;
	let mut v97: R<8>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	let mut v110: R<8>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v113: R<8>;
	let mut v117: bool;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: bool;
	let mut v140: R<8>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v143: R<8>;
	let mut v144: u32;
	let mut v120: R<8>;
	let mut v146: u32;
	let mut v147: u32;
	let mut v135: R<8>;
	let mut v154: bool;
	let mut v155: R<8>;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v160: R<8>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v150: R<8>;
	let mut v152: bool;
	let mut v173: R<8>;
	let mut v176: R<8>;
	let mut v179: R<8>;
	let mut v180: bool;
	let mut v183: R<8>;
	let mut v184: bool;
	let mut v188: R<16>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: u64;
	let mut v193: R<8>;
	let mut v194: bool;
	let mut v318: R<8>;
	let mut v319: R<8>;
	let mut v320: u64;
	let mut v321: R<8>;
	let mut v322: bool;
	let mut v325: R<8>;
	let mut v197: R<8>;
	let mut v198: R<16>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v204: R<16>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: bool;
	let mut v242: R<8>;
	let mut v243: R<16>;
	let mut v244: R<16>;
	let mut v245: R<16>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v337: R<16>;
	let mut v338: R<8>;
	let mut v339: R<8>;
	let mut v340: bool;
	let mut v343: R<16>;
	let mut v327: R<8>;
	let mut v328: bool;
	let mut v211: R<8>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<16>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: bool;
	let mut v246: bool;
	let mut v361: R<8>;
	let mut v364: R<8>;
	let mut v365: R<8>;
	let mut v366: R<16>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v369: bool;
	let mut v345: R<16>;
	let mut v349: R<8>;
	let mut v350: R<8>;
	let mut v351: R<8>;
	let mut v354: R<8>;
	let mut v358: R<8>;
	let mut v392: R<8>;
	let mut v395: R<16>;
	let mut v399: R<8>;
	let mut v222: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<16>;
	let mut v228: R<16>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: R<16>;
	let mut v235: R<8>;
	let mut v236: R<8>;
	let mut v239: R<16>;
	let mut v251: u64;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v256: bool;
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
	let mut v405: bool;
	let mut v259: R<8>;
	let mut v261: R<8>;
	let mut v262: R<8>;
	let mut v263: R<16>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v249: R<8>;
	let mut v409: R<8>;
	let mut v410: R<8>;
	let mut v411: R<8>;
	let mut v412: R<8>;
	let mut v413: R<8>;
	let mut v414: R<16>;
	let mut v415: R<16>;
	let mut v416: R<8>;
	let mut v268: R<8>;
	let mut v269: R<16>;
	let mut v270: R<16>;
	let mut v273: R<8>;
	let mut v274: R<8>;
	let mut v276: R<16>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: bool;
	let mut v282: R<16>;
	let mut v283: R<16>;
	let mut v417: bool;
	let mut v287: R<8>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: R<16>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v295: bool;
	let mut v284: R<16>;
	let mut v429: bool;
	let mut v419: R<8>;
	let mut v298: R<8>;
	let mut v301: R<8>;
	let mut v302: R<8>;
	let mut v303: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v314: R<16>;
	let mut v433: R<8>;
	let mut v436: R<8>;
	let mut v439: R<8>;
	let mut v421: R<8>;
	let mut v424: R<8>;
	let mut v425: R<8>;
	let mut v426: bool;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v442: bool;
	let mut v560: R<8>;
	let mut v562: R<8>;
	let mut v563: R<8>;
	let mut v564: u64;
	let mut v565: R<8>;
	let mut v566: bool;
	let mut v569: R<8>;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v450: R<8>;
	let mut v451: R<8>;
	let mut v452: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v461: R<8>;
	let mut v462: bool;
	let mut v575: R<8>;
	let mut v576: R<16>;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v582: R<16>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v585: bool;
	let mut v620: R<8>;
	let mut v621: R<16>;
	let mut v622: R<16>;
	let mut v623: R<16>;
	let mut v573: R<8>;
	let mut v468: R<8>;
	let mut v469: R<8>;
	let mut v472: R<8>;
	let mut v589: R<8>;
	let mut v592: R<8>;
	let mut v593: R<8>;
	let mut v594: R<16>;
	let mut v595: R<8>;
	let mut v596: R<8>;
	let mut v597: bool;
	let mut v624: bool;
	let mut v474: R<8>;
	let mut v475: R<8>;
	let mut v476: bool;
	let mut v600: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<16>;
	let mut v606: R<16>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: R<16>;
	let mut v613: R<8>;
	let mut v614: R<8>;
	let mut v617: R<16>;
	let mut v629: u64;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: bool;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v481: u64;
	let mut v482: R<16>;
	let mut v483: R<8>;
	let mut v484: bool;
	let mut v487: R<8>;
	let mut v488: R<16>;
	let mut v489: R<16>;
	let mut v490: R<8>;
	let mut v637: R<8>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v641: R<16>;
	let mut v642: R<8>;
	let mut v643: bool;
	let mut v627: R<8>;
	let mut v495: R<8>;
	let mut v496: R<16>;
	let mut v497: R<16>;
	let mut v500: R<8>;
	let mut v501: R<8>;
	let mut v503: R<16>;
	let mut v504: R<8>;
	let mut v505: R<8>;
	let mut v506: bool;
	let mut v509: R<16>;
	let mut v510: R<16>;
	let mut v491: R<8>;
	let mut v492: R<8>;
	let mut v493: bool;
	let mut v646: R<8>;
	let mut v647: R<16>;
	let mut v648: R<16>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v654: R<16>;
	let mut v655: R<8>;
	let mut v656: R<8>;
	let mut v657: bool;
	let mut v660: R<16>;
	let mut v661: R<16>;
	let mut v524: R<8>;
	let mut v527: R<8>;
	let mut v528: R<8>;
	let mut v529: R<16>;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v532: bool;
	let mut v514: R<8>;
	let mut v515: R<8>;
	let mut v516: R<8>;
	let mut v517: R<8>;
	let mut v520: R<8>;
	let mut v521: R<8>;
	let mut v556: R<8>;
	let mut v665: R<8>;
	let mut v668: R<8>;
	let mut v669: R<8>;
	let mut v670: R<16>;
	let mut v671: R<8>;
	let mut v672: R<8>;
	let mut v673: bool;
	let mut v662: R<16>;
	let mut v535: R<8>;
	let mut v538: R<8>;
	let mut v539: R<8>;
	let mut v540: R<16>;
	let mut v541: R<16>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v547: R<16>;
	let mut v548: R<8>;
	let mut v549: R<8>;
	let mut v552: R<16>;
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
		v23 = 0u32;
		v30 = false;
		v32 = 0u64;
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
	(v79, v80, v81, v82, v83) = (v10, splat(v23 as u32), splat(v23 as u32), v22, splat(v23 as u32));
	'l8: loop {
		'b13: {
			v84 = v74.wrapping_add(0u64);
			v85 = (if any(&v79) { AtomicU32::from_ptr((v84 as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			v86 = bsl_r(v79, splat(v85 as u32), v80);
			v88 = (words8(clt_r(v86, splat(v77 as u32)))[first(&v79) & 31] != 0);
			if v88 {
				v90 = { let b = bits(&v79); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v84 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v91 = bsl_r(v79, v90, v81);
				v95 = v91;
				break 'b13;
			} else {
				v93 = bsl_r(v79, splat(v77 as u32), v81);
				v95 = v93;
				break 'b13;
			}
		}
		'b17: {
			v97 = cge_r(v95, splat(v77 as u32));
			v98 = and_r(v79, v97);
			v99 = orr_r(v82, v98);
			v100 = bic_r(v79, v99);
			v101 = any(&v100);
			if v101 {
				v103 = mul_r(v95, splat(256u32 as u32));
				v104 = add_r(v103, splat(256u32 as u32));
				v106 = clt_r(v104, splat(v73 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v110 = bsl_r(v108, splat(v73 as u32), bsl_r(v107, v104, v83));
				(v115, v116) = (v100, v103);
				'l16: loop {
					'b24: {
						v117 = any(&v115);
						if v117 {
							v123 = clt_r(v116, v110);
							v124 = and_r(v115, v123);
							v125 = any(&v124);
							if v125 {
								{ let i = words8(v116); stj_u32(v124, splat(0u32 as u32), |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								if v125 {
									v135 = bsl_r(v124, add_r(v116, splat(1u32 as u32)), v116);
									(v115, v116) = (v124, v135);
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
					{ let b = bits(&v100); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v113 = v110;
					break 'b17;
				}
			} else {
				v113 = v83;
				break 'b17;
			}
		}
		if v101 {
			(v79, v80, v81, v82, v83) = (v100, v86, v95, v99, v113);
			continue 'l8;
		} else {
			(v140, v141, v142, v143, v144) = (v10, v23, v30, v22, 0u32);
			'l25: loop {
				'b30: {
					v146 = (if any(&v140) { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					v147 = if any(&v140) { v146 } else { v141 };
					if ((v147 >= v77)) {
						v154 = if any(&v140) { true } else { v142 };
						v155 = orr_r(v143, v140);
						(v158, v159) = (v155, v154);
						break 'b30;
					} else {
						(v158, v159) = (v143, v142);
						break 'b30;
					}
				}
				'b35: {
					v160 = bic_r(v140, v158);
					v161 = any(&v160);
					if v161 {
						v164 = if any(&v160) { v144.wrapping_add(1u32) } else { v144 };
						if v161 {
							if ((v164 < 65536u32)) {
								(v140, v141, v142, v143, v144) = (v160, v147, v159, v158, v164);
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
					v150 = bic_r(v10, v158);
					v152 = (!(if any(&v150) { false } else { v159 }));
					if v152 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v176 = sub_r(v68, v69);
				if v152 {
					v179 = clt_r(v68, splat(v37 as u32));
					v180 = any(&v179);
					if v180 {
						'b54: {
							v188 = add64(splat64(v13 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v190 = ceq_r(v68, splat(0u32 as u32));
							v191 = and_r(v179, v190);
							v192 = (4294967295u32 as u64);
							v193 = bic_r(v179, v191);
							v194 = any(&v193);
							if v194 {
								v197 = sub_r(v68, splat(1u32 as u32));
								v198 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v193, v11, v12, v11, 0u32, v197);
								v201 = eq64(and_r(v198, splat64(1u64 as u64)), splat64(0u64 as u64));
								v202 = and_r(v193, v201);
								v204 = bsl_w(v202, cat_w(v197, R([vdupq_n_u32(0); 8])), splat64(v192 as u64));
								v205 = orr_r(v191, v202);
								v206 = bic_r(v193, v205);
								v207 = any(&v206);
								if v207 {
									v211 = lo::<8, 16>(shr64(v198, (2u64 as u32) % 64));
									v214 = cge_r(sub_r(v211, splat(1u32 as u32)), v68);
									v215 = and_r(v206, v214);
									v216 = bsl_w(v215, splat64(v192 as u64), v204);
									v217 = orr_r(v205, v215);
									v218 = bic_r(v206, v217);
									v219 = any(&v218);
									if v219 {
										v222 = sub_r(v68, v211);
										v225 = ne64(and_r(v198, splat64(2u64 as u64)), splat64(0u64 as u64));
										v226 = and_r(v218, v225);
										v227 = cat_w(v222, R([vdupq_n_u32(0); 8]));
										v228 = bsl_w(v226, v227, v216);
										v229 = orr_r(v217, v226);
										v230 = bic_r(v218, v229);
										v232 = ceq_r(v222, splat(0u32 as u32));
										v233 = and_r(v230, v232);
										v234 = bsl_w(v233, splat64(v192 as u64), v228);
										v235 = orr_r(v229, v233);
										v236 = bic_r(v230, v235);
										v239 = bsl_w(v236, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v227), v234);
										(v242, v243, v244, v245) = (v179, v239, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									} else {
										(v242, v243, v244, v245) = (v179, v216, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									}
								} else {
									(v242, v243, v244, v245) = (v179, v204, splat64(v32 as u64), splat64(v32 as u64));
									break 'b54;
								}
							} else {
								(v242, v243, v244, v245) = (v179, splat64(v192 as u64), splat64(v32 as u64), splat64(v32 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v246 = any(&v242);
								if v246 {
									v251 = 1u64.wrapping_shl(32u64 as u32);
									v254 = ne64(and_r(v243, splat64(v251 as u64)), splat64(0u64 as u64));
									v255 = and_r(v242, v254);
									v256 = any(&v255);
									if v256 {
										'b77: {
											v259 = lo::<8, 16>(v243);
											v261 = ceq_r(v259, splat(0u32 as u32));
											v262 = and_r(v255, v261);
											v263 = bsl_w(v262, splat64(v192 as u64), v244);
											v264 = bic_r(v255, v262);
											v265 = any(&v264);
											if v265 {
												v268 = sub_r(v259, splat(1u32 as u32));
												v269 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v264, v11, v12, v11, 0u32, v268);
												v270 = bsl_w(v264, v269, v245);
												v273 = eq64(and_r(v270, splat64(1u64 as u64)), splat64(0u64 as u64));
												v274 = and_r(v264, v273);
												v276 = bsl_w(v274, cat_w(v268, R([vdupq_n_u32(0); 8])), v263);
												v277 = orr_r(v262, v274);
												v278 = bic_r(v264, v277);
												v279 = any(&v278);
												if v279 {
													v287 = lo::<8, 16>(shr64(v270, (2u64 as u32) % 64));
													v290 = cge_r(sub_r(v287, splat(1u32 as u32)), v259);
													v291 = and_r(v278, v290);
													v292 = bsl_w(v291, splat64(v192 as u64), v276);
													v293 = orr_r(v277, v291);
													v294 = bic_r(v278, v293);
													v295 = any(&v294);
													if v295 {
														v298 = sub_r(v259, v287);
														v301 = ne64(and_r(v270, splat64(2u64 as u64)), splat64(0u64 as u64));
														v302 = and_r(v294, v301);
														v303 = cat_w(v298, R([vdupq_n_u32(0); 8]));
														v304 = bsl_w(v302, v303, v292);
														v305 = orr_r(v293, v302);
														v306 = bic_r(v294, v305);
														v308 = ceq_r(v298, splat(0u32 as u32));
														v309 = and_r(v306, v308);
														v310 = bsl_w(v309, splat64(v192 as u64), v304);
														v311 = orr_r(v305, v309);
														v312 = bic_r(v306, v311);
														v314 = bsl_w(v312, orr_r(splat64(v251 as u64), v303), v310);
														(v282, v283) = (v314, v270);
														break 'b77;
													} else {
														(v282, v283) = (v292, v270);
														break 'b77;
													}
												} else {
													(v282, v283) = (v276, v270);
													break 'b77;
												}
											} else {
												(v282, v283) = (v263, v245);
												break 'b77;
											}
										}
										v284 = bsl_w(v255, v282, v243);
										(v242, v243, v244, v245) = (v255, v284, v282, v283);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8((lo::<8, 16>(v243))); let ys = [0; 32]; let b = bits(&v179); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v183 = clt_r(v68, splat(v37 as u32));
						v184 = any(&v183);
						if v184 {
							'b57: {
								v318 = ceq_r(v68, splat(0u32 as u32));
								v319 = and_r(v183, v318);
								v320 = (4294967295u32 as u64);
								v321 = bic_r(v183, v319);
								v322 = any(&v321);
								if v322 {
									v330 = sub_r(v68, splat(1u32 as u32));
									v331 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v321, v11, v12, v11, 0u32, v330);
									v334 = eq64(and_r(v331, splat64(1u64 as u64)), splat64(0u64 as u64));
									v335 = and_r(v321, v334);
									v337 = bsl_w(v335, cat_w(v330, R([vdupq_n_u32(0); 8])), splat64(v320 as u64));
									v338 = orr_r(v319, v335);
									v339 = bic_r(v321, v338);
									v340 = any(&v339);
									if v340 {
										v361 = lo::<8, 16>(shr64(v331, (2u64 as u32) % 64));
										v364 = cge_r(sub_r(v361, splat(1u32 as u32)), v68);
										v365 = and_r(v339, v364);
										v366 = bsl_w(v365, splat64(v320 as u64), v337);
										v367 = orr_r(v338, v365);
										v368 = bic_r(v339, v367);
										v369 = any(&v368);
										if v369 {
											v372 = sub_r(v68, v361);
											v375 = ne64(and_r(v331, splat64(2u64 as u64)), splat64(0u64 as u64));
											v376 = and_r(v368, v375);
											v377 = cat_w(v372, R([vdupq_n_u32(0); 8]));
											v378 = bsl_w(v376, v377, v366);
											v379 = orr_r(v367, v376);
											v380 = bic_r(v368, v379);
											v382 = ceq_r(v372, splat(0u32 as u32));
											v383 = and_r(v380, v382);
											v384 = bsl_w(v383, splat64(v320 as u64), v378);
											v385 = orr_r(v379, v383);
											v386 = bic_r(v380, v385);
											v389 = bsl_w(v386, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v377), v384);
											v343 = v389;
											break 'b57;
										} else {
											v343 = v366;
											break 'b57;
										}
									} else {
										v343 = v337;
										break 'b57;
									}
								} else {
									v343 = splat64(v320 as u64);
									break 'b57;
								}
							}
							v345 = v343;
							v349 = ne64(and_r(v345, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v350 = bic_r(v183, v349);
							v351 = lo::<8, 16>(v345);
							v354 = bsl_r(v183, bsl_r(v350, v351, orr_r(splat(2147483648u32 as u32), v351)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v354); let ys = [0; 32]; let b = bits(&v183); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v325 = v354;
							break 'b51;
						} else {
							v325 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v327 = ceq_r(v70, splat(31u32 as u32));
						v328 = any(&v327);
						if v328 {
							v392 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v395 = add64(splat64(v14 as u64), mul64(cat_w(v392, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v392, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v327); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v403 = cge_r(v68, splat(v37 as u32));
					v404 = bic_r(v10, v403);
					v405 = any(&v404);
					if v405 {
						(v409, v410, v411, v412, v413, v414, v415, v416) = (v404, splat(0u32 as u32), v325, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), splat64(v32 as u64), splat64(v32 as u64), splat(v23 as u32));
						'l74: loop {
							'b84: {
								v417 = any(&v409);
								if v417 {
									'b85: {
										v429 = (words8(clt_r(v410, splat(7u32 as u32)))[first(&v409) & 31] != 0);
										if v429 {
											v433 = cne_r(and_r(v411, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v436 = bsl_r(v409, and_r(v433, clt_r(v411, splat(4294967294u32 as u32))), splat(if v429 { u32::MAX } else { 0 }));
											v439 = v436;
											break 'b85;
										} else {
											v439 = splat(if v429 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v440 = v439;
									v441 = and_r(v409, v440);
									v442 = any(&v441);
									if v442 {
										'b98: {
											v445 = and_r(v411, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v446 = R(core::array::from_fn(|r| vshlq_u32(v445.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v450 = { let a = at(0u64.wrapping_add((v14 as u64)), v446, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v441); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v451 = bsl_r(v441, v450, v412);
											v452 = cge_r(v445, v176);
											v459 = bsl_r(v441, orr_r(v452, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v451.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v445.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v413);
											v460 = v459;
											v461 = and_r(v441, v460);
											v462 = any(&v461);
											if v462 {
												v468 = { let a = at(0u64.wrapping_add((v13 as u64)), v445, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v461); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v469 = bsl_r(v461, v468, splat(4294967294u32 as u32));
												v472 = v469;
												break 'b98;
											} else {
												v472 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v474 = ceq_r(v472, splat(4294967294u32 as u32));
											v475 = and_r(v441, v474);
											v476 = any(&v475);
											if v476 {
												'b115: {
													v479 = ceq_r(v445, splat(0u32 as u32));
													v480 = and_r(v475, v479);
													v481 = (4294967295u32 as u64);
													v482 = bsl_w(v480, splat64(v481 as u64), v414);
													v483 = bic_r(v475, v480);
													v484 = any(&v483);
													if v484 {
														v495 = sub_r(v445, splat(1u32 as u32));
														v496 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v483, v11, v12, v11, 0u32, v495);
														v497 = bsl_w(v483, v496, v415);
														v500 = eq64(and_r(v497, splat64(1u64 as u64)), splat64(0u64 as u64));
														v501 = and_r(v483, v500);
														v503 = bsl_w(v501, cat_w(v495, R([vdupq_n_u32(0); 8])), v482);
														v504 = orr_r(v480, v501);
														v505 = bic_r(v483, v504);
														v506 = any(&v505);
														if v506 {
															v524 = lo::<8, 16>(shr64(v497, (2u64 as u32) % 64));
															v527 = cge_r(sub_r(v524, splat(1u32 as u32)), v445);
															v528 = and_r(v505, v527);
															v529 = bsl_w(v528, splat64(v481 as u64), v503);
															v530 = orr_r(v504, v528);
															v531 = bic_r(v505, v530);
															v532 = any(&v531);
															if v532 {
																v535 = sub_r(v445, v524);
																v538 = ne64(and_r(v497, splat64(2u64 as u64)), splat64(0u64 as u64));
																v539 = and_r(v531, v538);
																v540 = cat_w(v535, R([vdupq_n_u32(0); 8]));
																v541 = bsl_w(v539, v540, v529);
																v542 = orr_r(v530, v539);
																v543 = bic_r(v531, v542);
																v545 = ceq_r(v535, splat(0u32 as u32));
																v546 = and_r(v543, v545);
																v547 = bsl_w(v546, splat64(v481 as u64), v541);
																v548 = orr_r(v542, v546);
																v549 = bic_r(v543, v548);
																v552 = bsl_w(v549, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v540), v547);
																(v509, v510) = (v552, v497);
																break 'b115;
															} else {
																(v509, v510) = (v529, v497);
																break 'b115;
															}
														} else {
															(v509, v510) = (v503, v497);
															break 'b115;
														}
													} else {
														(v509, v510) = (v482, v415);
														break 'b115;
													}
												}
												v514 = ne64(and_r(v509, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v515 = and_r(v475, v514);
												v516 = bic_r(v475, v514);
												v517 = lo::<8, 16>(v509);
												v520 = bsl_r(v516, v517, bsl_r(v515, orr_r(splat(2147483648u32 as u32), v517), v416));
												v521 = bsl_r(v475, v520, v472);
												(v487, v488, v489, v490) = (v521, v509, v510, v520);
												break 'b110;
											} else {
												(v487, v488, v489, v490) = (v472, v414, v415, v416);
												break 'b110;
											}
										}
										v491 = bsl_r(v441, v487, v411);
										v492 = bic_r(v441, v403);
										v493 = any(&v492);
										if v493 {
											v556 = bsl_r(v492, add_r(v410, splat(1u32 as u32)), v410);
											(v409, v410, v411, v412, v413, v414, v415, v416) = (v492, v556, v491, v451, v459, v488, v489, v490);
											continue 'l74;
										} else {
											v419 = v491;
											break 'b84;
										}
									} else {
										v419 = v411;
										break 'b84;
									}
								} else {
									v419 = v411;
									break 'b84;
								}
							}
							'b92: {
								v421 = cne_r(and_r(v419, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v424 = and_r(v421, clt_r(v419, splat(4294967294u32 as u32)));
								v425 = and_r(v404, v424);
								v426 = any(&v425);
								if v426 {
									'b97: {
										v560 = and_r(v419, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v562 = ceq_r(v560, splat(0u32 as u32));
										v563 = and_r(v425, v562);
										v564 = (4294967295u32 as u64);
										v565 = bic_r(v425, v563);
										v566 = any(&v565);
										if v566 {
											v575 = sub_r(v560, splat(1u32 as u32));
											v576 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v565, v11, v12, v11, 0u32, v575);
											v579 = eq64(and_r(v576, splat64(1u64 as u64)), splat64(0u64 as u64));
											v580 = and_r(v565, v579);
											v582 = bsl_w(v580, cat_w(v575, R([vdupq_n_u32(0); 8])), splat64(v564 as u64));
											v583 = orr_r(v563, v580);
											v584 = bic_r(v565, v583);
											v585 = any(&v584);
											if v585 {
												v589 = lo::<8, 16>(shr64(v576, (2u64 as u32) % 64));
												v592 = cge_r(sub_r(v589, splat(1u32 as u32)), v560);
												v593 = and_r(v584, v592);
												v594 = bsl_w(v593, splat64(v564 as u64), v582);
												v595 = orr_r(v583, v593);
												v596 = bic_r(v584, v595);
												v597 = any(&v596);
												if v597 {
													v600 = sub_r(v560, v589);
													v603 = ne64(and_r(v576, splat64(2u64 as u64)), splat64(0u64 as u64));
													v604 = and_r(v596, v603);
													v605 = cat_w(v600, R([vdupq_n_u32(0); 8]));
													v606 = bsl_w(v604, v605, v594);
													v607 = orr_r(v595, v604);
													v608 = bic_r(v596, v607);
													v610 = ceq_r(v600, splat(0u32 as u32));
													v611 = and_r(v608, v610);
													v612 = bsl_w(v611, splat64(v564 as u64), v606);
													v613 = orr_r(v607, v611);
													v614 = bic_r(v608, v613);
													v617 = bsl_w(v614, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v605), v612);
													(v620, v621, v622, v623) = (v425, v617, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												} else {
													(v620, v621, v622, v623) = (v425, v594, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												}
											} else {
												(v620, v621, v622, v623) = (v425, v582, splat64(v32 as u64), splat64(v32 as u64));
												break 'b97;
											}
										} else {
											(v620, v621, v622, v623) = (v425, splat64(v564 as u64), splat64(v32 as u64), splat64(v32 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v624 = any(&v620);
											if v624 {
												v629 = 1u64.wrapping_shl(32u64 as u32);
												v632 = ne64(and_r(v621, splat64(v629 as u64)), splat64(0u64 as u64));
												v633 = and_r(v620, v632);
												v634 = any(&v633);
												if v634 {
													'b120: {
														v637 = lo::<8, 16>(v621);
														v639 = ceq_r(v637, splat(0u32 as u32));
														v640 = and_r(v633, v639);
														v641 = bsl_w(v640, splat64(v564 as u64), v622);
														v642 = bic_r(v633, v640);
														v643 = any(&v642);
														if v643 {
															v646 = sub_r(v637, splat(1u32 as u32));
															v647 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v642, v11, v12, v11, 0u32, v646);
															v648 = bsl_w(v642, v647, v623);
															v651 = eq64(and_r(v648, splat64(1u64 as u64)), splat64(0u64 as u64));
															v652 = and_r(v642, v651);
															v654 = bsl_w(v652, cat_w(v646, R([vdupq_n_u32(0); 8])), v641);
															v655 = orr_r(v640, v652);
															v656 = bic_r(v642, v655);
															v657 = any(&v656);
															if v657 {
																v665 = lo::<8, 16>(shr64(v648, (2u64 as u32) % 64));
																v668 = cge_r(sub_r(v665, splat(1u32 as u32)), v637);
																v669 = and_r(v656, v668);
																v670 = bsl_w(v669, splat64(v564 as u64), v654);
																v671 = orr_r(v655, v669);
																v672 = bic_r(v656, v671);
																v673 = any(&v672);
																if v673 {
																	v676 = sub_r(v637, v665);
																	v679 = ne64(and_r(v648, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v680 = and_r(v672, v679);
																	v681 = cat_w(v676, R([vdupq_n_u32(0); 8]));
																	v682 = bsl_w(v680, v681, v670);
																	v683 = orr_r(v671, v680);
																	v684 = bic_r(v672, v683);
																	v686 = ceq_r(v676, splat(0u32 as u32));
																	v687 = and_r(v684, v686);
																	v688 = bsl_w(v687, splat64(v564 as u64), v682);
																	v689 = orr_r(v683, v687);
																	v690 = bic_r(v684, v689);
																	v692 = bsl_w(v690, orr_r(splat64(v629 as u64), v681), v688);
																	(v660, v661) = (v692, v648);
																	break 'b120;
																} else {
																	(v660, v661) = (v670, v648);
																	break 'b120;
																}
															} else {
																(v660, v661) = (v654, v648);
																break 'b120;
															}
														} else {
															(v660, v661) = (v641, v623);
															break 'b120;
														}
													}
													v662 = bsl_w(v633, v660, v621);
													(v620, v621, v622, v623) = (v633, v662, v660, v661);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v627 = bsl_r(v425, (lo::<8, 16>(v621)), v419);
										v569 = v627;
										break 'b92;
									}
								} else {
									v569 = v419;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v569); let ys = [0; 32]; let b = bits(&v404); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 32768);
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
