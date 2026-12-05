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
	let mut v140: bool;
	let mut v141: R<8>;
	let mut v142: u32;
	let mut v120: R<8>;
	let mut v144: u32;
	let mut v135: R<8>;
	let mut v150: R<8>;
	let mut v153: R<8>;
	let mut v154: bool;
	let mut v155: R<8>;
	let mut v156: bool;
	let mut v159: u32;
	let mut v148: bool;
	let mut v168: R<8>;
	let mut v171: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: bool;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: bool;
	let mut v185: R<16>;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: u64;
	let mut v190: R<8>;
	let mut v191: bool;
	let mut v315: R<8>;
	let mut v316: R<8>;
	let mut v317: u64;
	let mut v318: R<8>;
	let mut v319: bool;
	let mut v322: R<8>;
	let mut v194: R<8>;
	let mut v195: R<16>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v201: R<16>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: bool;
	let mut v239: R<8>;
	let mut v240: R<16>;
	let mut v241: R<16>;
	let mut v242: R<16>;
	let mut v328: R<8>;
	let mut v329: R<16>;
	let mut v332: R<8>;
	let mut v333: R<8>;
	let mut v335: R<16>;
	let mut v336: R<8>;
	let mut v337: R<8>;
	let mut v338: bool;
	let mut v341: R<16>;
	let mut v324: R<8>;
	let mut v325: R<8>;
	let mut v326: bool;
	let mut v208: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: R<16>;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: bool;
	let mut v243: bool;
	let mut v359: R<8>;
	let mut v362: R<8>;
	let mut v363: R<8>;
	let mut v364: R<16>;
	let mut v365: R<8>;
	let mut v366: R<8>;
	let mut v367: bool;
	let mut v343: R<16>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v352: R<8>;
	let mut v356: R<8>;
	let mut v390: R<8>;
	let mut v393: R<16>;
	let mut v397: R<8>;
	let mut v219: R<8>;
	let mut v222: R<8>;
	let mut v223: R<8>;
	let mut v224: R<16>;
	let mut v225: R<16>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<16>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v236: R<16>;
	let mut v248: u64;
	let mut v251: R<8>;
	let mut v252: R<8>;
	let mut v253: bool;
	let mut v370: R<8>;
	let mut v373: R<8>;
	let mut v374: R<8>;
	let mut v375: R<16>;
	let mut v376: R<16>;
	let mut v377: R<8>;
	let mut v378: R<8>;
	let mut v380: R<8>;
	let mut v381: R<8>;
	let mut v382: R<16>;
	let mut v383: R<8>;
	let mut v384: R<8>;
	let mut v387: R<16>;
	let mut v401: R<8>;
	let mut v402: R<8>;
	let mut v403: R<8>;
	let mut v404: bool;
	let mut v256: R<8>;
	let mut v258: R<8>;
	let mut v259: R<8>;
	let mut v260: R<16>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v246: R<8>;
	let mut v408: R<8>;
	let mut v409: R<8>;
	let mut v410: R<8>;
	let mut v411: R<8>;
	let mut v412: R<8>;
	let mut v413: R<16>;
	let mut v414: R<16>;
	let mut v415: R<8>;
	let mut v265: R<8>;
	let mut v266: R<16>;
	let mut v267: R<16>;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v273: R<16>;
	let mut v274: R<8>;
	let mut v275: R<8>;
	let mut v276: bool;
	let mut v279: R<16>;
	let mut v280: R<16>;
	let mut v416: bool;
	let mut v284: R<8>;
	let mut v287: R<8>;
	let mut v288: R<8>;
	let mut v289: R<16>;
	let mut v290: R<8>;
	let mut v291: R<8>;
	let mut v292: bool;
	let mut v281: R<16>;
	let mut v428: bool;
	let mut v418: R<8>;
	let mut v295: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: R<16>;
	let mut v301: R<16>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v307: R<16>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v311: R<16>;
	let mut v432: R<8>;
	let mut v435: R<8>;
	let mut v438: R<8>;
	let mut v420: R<8>;
	let mut v423: R<8>;
	let mut v424: R<8>;
	let mut v425: bool;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: bool;
	let mut v559: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: u64;
	let mut v564: R<8>;
	let mut v565: bool;
	let mut v568: R<8>;
	let mut v444: R<8>;
	let mut v445: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: R<8>;
	let mut v458: R<8>;
	let mut v459: R<8>;
	let mut v460: R<8>;
	let mut v461: bool;
	let mut v574: R<8>;
	let mut v575: R<16>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v581: R<16>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: bool;
	let mut v619: R<8>;
	let mut v620: R<16>;
	let mut v621: R<16>;
	let mut v622: R<16>;
	let mut v572: R<8>;
	let mut v467: R<8>;
	let mut v468: R<8>;
	let mut v471: R<8>;
	let mut v588: R<8>;
	let mut v591: R<8>;
	let mut v592: R<8>;
	let mut v593: R<16>;
	let mut v594: R<8>;
	let mut v595: R<8>;
	let mut v596: bool;
	let mut v623: bool;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v475: bool;
	let mut v599: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v604: R<16>;
	let mut v605: R<16>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v609: R<8>;
	let mut v610: R<8>;
	let mut v611: R<16>;
	let mut v612: R<8>;
	let mut v613: R<8>;
	let mut v616: R<16>;
	let mut v628: u64;
	let mut v631: R<8>;
	let mut v632: R<8>;
	let mut v633: bool;
	let mut v478: R<8>;
	let mut v479: R<8>;
	let mut v480: u64;
	let mut v481: R<16>;
	let mut v482: R<8>;
	let mut v483: bool;
	let mut v486: R<8>;
	let mut v487: R<16>;
	let mut v488: R<16>;
	let mut v489: R<8>;
	let mut v636: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: R<16>;
	let mut v641: R<8>;
	let mut v642: bool;
	let mut v626: R<8>;
	let mut v494: R<8>;
	let mut v495: R<16>;
	let mut v496: R<16>;
	let mut v499: R<8>;
	let mut v500: R<8>;
	let mut v502: R<16>;
	let mut v503: R<8>;
	let mut v504: R<8>;
	let mut v505: bool;
	let mut v508: R<16>;
	let mut v509: R<16>;
	let mut v490: R<8>;
	let mut v491: R<8>;
	let mut v492: bool;
	let mut v645: R<8>;
	let mut v646: R<16>;
	let mut v647: R<16>;
	let mut v650: R<8>;
	let mut v651: R<8>;
	let mut v653: R<16>;
	let mut v654: R<8>;
	let mut v655: R<8>;
	let mut v656: bool;
	let mut v659: R<16>;
	let mut v660: R<16>;
	let mut v523: R<8>;
	let mut v526: R<8>;
	let mut v527: R<8>;
	let mut v528: R<16>;
	let mut v529: R<8>;
	let mut v530: R<8>;
	let mut v531: bool;
	let mut v513: R<8>;
	let mut v514: R<8>;
	let mut v515: R<8>;
	let mut v516: R<8>;
	let mut v519: R<8>;
	let mut v520: R<8>;
	let mut v555: R<8>;
	let mut v664: R<8>;
	let mut v667: R<8>;
	let mut v668: R<8>;
	let mut v669: R<16>;
	let mut v670: R<8>;
	let mut v671: R<8>;
	let mut v672: bool;
	let mut v661: R<16>;
	let mut v534: R<8>;
	let mut v537: R<8>;
	let mut v538: R<8>;
	let mut v539: R<16>;
	let mut v540: R<16>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v544: R<8>;
	let mut v545: R<8>;
	let mut v546: R<16>;
	let mut v547: R<8>;
	let mut v548: R<8>;
	let mut v551: R<16>;
	let mut v675: R<8>;
	let mut v678: R<8>;
	let mut v679: R<8>;
	let mut v680: R<16>;
	let mut v681: R<16>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v687: R<16>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v691: R<16>;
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
			(v140, v141, v142) = (v30, v22, 0u32);
			'l25: loop {
				'b30: {
					v144 = (if true { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v144 >= v77)) {
						v150 = orr_r(v141, v10);
						(v153, v154) = (v150, true);
						break 'b30;
					} else {
						(v153, v154) = (v141, v140);
						break 'b30;
					}
				}
				'b35: {
					v155 = bic_r(v10, v153);
					v156 = any(&v155);
					if v156 {
						v159 = if any(&v155) { v142.wrapping_add(1u32) } else { v142 };
						if v156 {
							if ((v159 < 65536u32)) {
								(v140, v141, v142) = (v154, v153, v159);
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
					v148 = (!(if any(&v155) { false } else { v154 }));
					if v148 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v171 = sub_r(v68, v69);
				if v148 {
					v174 = clt_r(v68, splat(v37 as u32));
					v175 = and_r(v10, v174);
					v176 = any(&v175);
					if v176 {
						'b54: {
							v185 = add64(splat64(v13 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v187 = ceq_r(v68, splat(0u32 as u32));
							v188 = and_r(v175, v187);
							v189 = (4294967295u32 as u64);
							v190 = bic_r(v175, v188);
							v191 = any(&v190);
							if v191 {
								v194 = sub_r(v68, splat(1u32 as u32));
								v195 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v190, v11, v12, v11, 0u32, v194);
								v198 = eq64(and_r(v195, splat64(1u64 as u64)), splat64(0u64 as u64));
								v199 = and_r(v190, v198);
								v201 = bsl_w(v199, cat_w(v194, R([vdupq_n_u32(0); 8])), splat64(v189 as u64));
								v202 = orr_r(v188, v199);
								v203 = bic_r(v190, v202);
								v204 = any(&v203);
								if v204 {
									v208 = lo::<8, 16>(shr64(v195, (2u64 as u32) % 64));
									v211 = cge_r(sub_r(v208, splat(1u32 as u32)), v68);
									v212 = and_r(v203, v211);
									v213 = bsl_w(v212, splat64(v189 as u64), v201);
									v214 = orr_r(v202, v212);
									v215 = bic_r(v203, v214);
									v216 = any(&v215);
									if v216 {
										v219 = sub_r(v68, v208);
										v222 = ne64(and_r(v195, splat64(2u64 as u64)), splat64(0u64 as u64));
										v223 = and_r(v215, v222);
										v224 = cat_w(v219, R([vdupq_n_u32(0); 8]));
										v225 = bsl_w(v223, v224, v213);
										v226 = orr_r(v214, v223);
										v227 = bic_r(v215, v226);
										v229 = ceq_r(v219, splat(0u32 as u32));
										v230 = and_r(v227, v229);
										v231 = bsl_w(v230, splat64(v189 as u64), v225);
										v232 = orr_r(v226, v230);
										v233 = bic_r(v227, v232);
										v236 = bsl_w(v233, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v224), v231);
										(v239, v240, v241, v242) = (v175, v236, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									} else {
										(v239, v240, v241, v242) = (v175, v213, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									}
								} else {
									(v239, v240, v241, v242) = (v175, v201, splat64(v32 as u64), splat64(v32 as u64));
									break 'b54;
								}
							} else {
								(v239, v240, v241, v242) = (v175, splat64(v189 as u64), splat64(v32 as u64), splat64(v32 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v243 = any(&v239);
								if v243 {
									v248 = 1u64.wrapping_shl(32u64 as u32);
									v251 = ne64(and_r(v240, splat64(v248 as u64)), splat64(0u64 as u64));
									v252 = and_r(v239, v251);
									v253 = any(&v252);
									if v253 {
										'b77: {
											v256 = lo::<8, 16>(v240);
											v258 = ceq_r(v256, splat(0u32 as u32));
											v259 = and_r(v252, v258);
											v260 = bsl_w(v259, splat64(v189 as u64), v241);
											v261 = bic_r(v252, v259);
											v262 = any(&v261);
											if v262 {
												v265 = sub_r(v256, splat(1u32 as u32));
												v266 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v261, v11, v12, v11, 0u32, v265);
												v267 = bsl_w(v261, v266, v242);
												v270 = eq64(and_r(v267, splat64(1u64 as u64)), splat64(0u64 as u64));
												v271 = and_r(v261, v270);
												v273 = bsl_w(v271, cat_w(v265, R([vdupq_n_u32(0); 8])), v260);
												v274 = orr_r(v259, v271);
												v275 = bic_r(v261, v274);
												v276 = any(&v275);
												if v276 {
													v284 = lo::<8, 16>(shr64(v267, (2u64 as u32) % 64));
													v287 = cge_r(sub_r(v284, splat(1u32 as u32)), v256);
													v288 = and_r(v275, v287);
													v289 = bsl_w(v288, splat64(v189 as u64), v273);
													v290 = orr_r(v274, v288);
													v291 = bic_r(v275, v290);
													v292 = any(&v291);
													if v292 {
														v295 = sub_r(v256, v284);
														v298 = ne64(and_r(v267, splat64(2u64 as u64)), splat64(0u64 as u64));
														v299 = and_r(v291, v298);
														v300 = cat_w(v295, R([vdupq_n_u32(0); 8]));
														v301 = bsl_w(v299, v300, v289);
														v302 = orr_r(v290, v299);
														v303 = bic_r(v291, v302);
														v305 = ceq_r(v295, splat(0u32 as u32));
														v306 = and_r(v303, v305);
														v307 = bsl_w(v306, splat64(v189 as u64), v301);
														v308 = orr_r(v302, v306);
														v309 = bic_r(v303, v308);
														v311 = bsl_w(v309, orr_r(splat64(v248 as u64), v300), v307);
														(v279, v280) = (v311, v267);
														break 'b77;
													} else {
														(v279, v280) = (v289, v267);
														break 'b77;
													}
												} else {
													(v279, v280) = (v273, v267);
													break 'b77;
												}
											} else {
												(v279, v280) = (v260, v242);
												break 'b77;
											}
										}
										v281 = bsl_w(v252, v279, v240);
										(v239, v240, v241, v242) = (v252, v281, v279, v280);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8((lo::<8, 16>(v240))); let ys = [0; 32]; let b = bits(&v175); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v179 = clt_r(v68, splat(v37 as u32));
						v180 = and_r(v10, v179);
						v181 = any(&v180);
						if v181 {
							'b57: {
								v315 = ceq_r(v68, splat(0u32 as u32));
								v316 = and_r(v180, v315);
								v317 = (4294967295u32 as u64);
								v318 = bic_r(v180, v316);
								v319 = any(&v318);
								if v319 {
									v328 = sub_r(v68, splat(1u32 as u32));
									v329 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v318, v11, v12, v11, 0u32, v328);
									v332 = eq64(and_r(v329, splat64(1u64 as u64)), splat64(0u64 as u64));
									v333 = and_r(v318, v332);
									v335 = bsl_w(v333, cat_w(v328, R([vdupq_n_u32(0); 8])), splat64(v317 as u64));
									v336 = orr_r(v316, v333);
									v337 = bic_r(v318, v336);
									v338 = any(&v337);
									if v338 {
										v359 = lo::<8, 16>(shr64(v329, (2u64 as u32) % 64));
										v362 = cge_r(sub_r(v359, splat(1u32 as u32)), v68);
										v363 = and_r(v337, v362);
										v364 = bsl_w(v363, splat64(v317 as u64), v335);
										v365 = orr_r(v336, v363);
										v366 = bic_r(v337, v365);
										v367 = any(&v366);
										if v367 {
											v370 = sub_r(v68, v359);
											v373 = ne64(and_r(v329, splat64(2u64 as u64)), splat64(0u64 as u64));
											v374 = and_r(v366, v373);
											v375 = cat_w(v370, R([vdupq_n_u32(0); 8]));
											v376 = bsl_w(v374, v375, v364);
											v377 = orr_r(v365, v374);
											v378 = bic_r(v366, v377);
											v380 = ceq_r(v370, splat(0u32 as u32));
											v381 = and_r(v378, v380);
											v382 = bsl_w(v381, splat64(v317 as u64), v376);
											v383 = orr_r(v377, v381);
											v384 = bic_r(v378, v383);
											v387 = bsl_w(v384, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v375), v382);
											v341 = v387;
											break 'b57;
										} else {
											v341 = v364;
											break 'b57;
										}
									} else {
										v341 = v335;
										break 'b57;
									}
								} else {
									v341 = splat64(v317 as u64);
									break 'b57;
								}
							}
							v343 = v341;
							v347 = ne64(and_r(v343, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v348 = bic_r(v180, v347);
							v349 = lo::<8, 16>(v343);
							v352 = bsl_r(v180, bsl_r(v348, v349, orr_r(splat(2147483648u32 as u32), v349)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v352); let ys = [0; 32]; let b = bits(&v180); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v322 = v352;
							break 'b51;
						} else {
							v322 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v324 = ceq_r(v70, splat(31u32 as u32));
						v325 = and_r(v10, v324);
						v326 = any(&v325);
						if v326 {
							v390 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v393 = add64(splat64(v14 as u64), mul64(cat_w(v390, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v390, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v325); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v401 = cge_r(v68, splat(v37 as u32));
					v402 = and_r(v10, v401);
					v403 = bic_r(v10, v402);
					v404 = any(&v403);
					if v404 {
						(v408, v409, v410, v411, v412, v413, v414, v415) = (v403, splat(0u32 as u32), v322, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), splat64(v32 as u64), splat64(v32 as u64), splat(v23 as u32));
						'l74: loop {
							'b84: {
								v416 = any(&v408);
								if v416 {
									'b85: {
										v428 = (words8(clt_r(v409, splat(7u32 as u32)))[first(&v408) & 31] != 0);
										if v428 {
											v432 = cne_r(and_r(v410, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v435 = bsl_r(v408, and_r(v432, clt_r(v410, splat(4294967294u32 as u32))), splat(if v428 { u32::MAX } else { 0 }));
											v438 = v435;
											break 'b85;
										} else {
											v438 = splat(if v428 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v439 = v438;
									v440 = and_r(v408, v439);
									v441 = any(&v440);
									if v441 {
										'b98: {
											v444 = and_r(v410, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v445 = R(core::array::from_fn(|r| vshlq_u32(v444.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v449 = { let a = at(0u64.wrapping_add((v14 as u64)), v445, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v440); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v450 = bsl_r(v440, v449, v411);
											v451 = cge_r(v444, v171);
											v458 = bsl_r(v440, orr_r(v451, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v450.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v444.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v412);
											v459 = v458;
											v460 = and_r(v440, v459);
											v461 = any(&v460);
											if v461 {
												v467 = { let a = at(0u64.wrapping_add((v13 as u64)), v444, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v460); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v468 = bsl_r(v460, v467, splat(4294967294u32 as u32));
												v471 = v468;
												break 'b98;
											} else {
												v471 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v473 = ceq_r(v471, splat(4294967294u32 as u32));
											v474 = and_r(v440, v473);
											v475 = any(&v474);
											if v475 {
												'b115: {
													v478 = ceq_r(v444, splat(0u32 as u32));
													v479 = and_r(v474, v478);
													v480 = (4294967295u32 as u64);
													v481 = bsl_w(v479, splat64(v480 as u64), v413);
													v482 = bic_r(v474, v479);
													v483 = any(&v482);
													if v483 {
														v494 = sub_r(v444, splat(1u32 as u32));
														v495 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v482, v11, v12, v11, 0u32, v494);
														v496 = bsl_w(v482, v495, v414);
														v499 = eq64(and_r(v496, splat64(1u64 as u64)), splat64(0u64 as u64));
														v500 = and_r(v482, v499);
														v502 = bsl_w(v500, cat_w(v494, R([vdupq_n_u32(0); 8])), v481);
														v503 = orr_r(v479, v500);
														v504 = bic_r(v482, v503);
														v505 = any(&v504);
														if v505 {
															v523 = lo::<8, 16>(shr64(v496, (2u64 as u32) % 64));
															v526 = cge_r(sub_r(v523, splat(1u32 as u32)), v444);
															v527 = and_r(v504, v526);
															v528 = bsl_w(v527, splat64(v480 as u64), v502);
															v529 = orr_r(v503, v527);
															v530 = bic_r(v504, v529);
															v531 = any(&v530);
															if v531 {
																v534 = sub_r(v444, v523);
																v537 = ne64(and_r(v496, splat64(2u64 as u64)), splat64(0u64 as u64));
																v538 = and_r(v530, v537);
																v539 = cat_w(v534, R([vdupq_n_u32(0); 8]));
																v540 = bsl_w(v538, v539, v528);
																v541 = orr_r(v529, v538);
																v542 = bic_r(v530, v541);
																v544 = ceq_r(v534, splat(0u32 as u32));
																v545 = and_r(v542, v544);
																v546 = bsl_w(v545, splat64(v480 as u64), v540);
																v547 = orr_r(v541, v545);
																v548 = bic_r(v542, v547);
																v551 = bsl_w(v548, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v539), v546);
																(v508, v509) = (v551, v496);
																break 'b115;
															} else {
																(v508, v509) = (v528, v496);
																break 'b115;
															}
														} else {
															(v508, v509) = (v502, v496);
															break 'b115;
														}
													} else {
														(v508, v509) = (v481, v414);
														break 'b115;
													}
												}
												v513 = ne64(and_r(v508, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v514 = and_r(v474, v513);
												v515 = bic_r(v474, v513);
												v516 = lo::<8, 16>(v508);
												v519 = bsl_r(v515, v516, bsl_r(v514, orr_r(splat(2147483648u32 as u32), v516), v415));
												v520 = bsl_r(v474, v519, v471);
												(v486, v487, v488, v489) = (v520, v508, v509, v519);
												break 'b110;
											} else {
												(v486, v487, v488, v489) = (v471, v413, v414, v415);
												break 'b110;
											}
										}
										v490 = bsl_r(v440, v486, v410);
										v491 = bic_r(v440, v402);
										v492 = any(&v491);
										if v492 {
											v555 = bsl_r(v491, add_r(v409, splat(1u32 as u32)), v409);
											(v408, v409, v410, v411, v412, v413, v414, v415) = (v491, v555, v490, v450, v458, v487, v488, v489);
											continue 'l74;
										} else {
											v418 = v490;
											break 'b84;
										}
									} else {
										v418 = v410;
										break 'b84;
									}
								} else {
									v418 = v410;
									break 'b84;
								}
							}
							'b92: {
								v420 = cne_r(and_r(v418, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v423 = and_r(v420, clt_r(v418, splat(4294967294u32 as u32)));
								v424 = and_r(v403, v423);
								v425 = any(&v424);
								if v425 {
									'b97: {
										v559 = and_r(v418, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v561 = ceq_r(v559, splat(0u32 as u32));
										v562 = and_r(v424, v561);
										v563 = (4294967295u32 as u64);
										v564 = bic_r(v424, v562);
										v565 = any(&v564);
										if v565 {
											v574 = sub_r(v559, splat(1u32 as u32));
											v575 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v564, v11, v12, v11, 0u32, v574);
											v578 = eq64(and_r(v575, splat64(1u64 as u64)), splat64(0u64 as u64));
											v579 = and_r(v564, v578);
											v581 = bsl_w(v579, cat_w(v574, R([vdupq_n_u32(0); 8])), splat64(v563 as u64));
											v582 = orr_r(v562, v579);
											v583 = bic_r(v564, v582);
											v584 = any(&v583);
											if v584 {
												v588 = lo::<8, 16>(shr64(v575, (2u64 as u32) % 64));
												v591 = cge_r(sub_r(v588, splat(1u32 as u32)), v559);
												v592 = and_r(v583, v591);
												v593 = bsl_w(v592, splat64(v563 as u64), v581);
												v594 = orr_r(v582, v592);
												v595 = bic_r(v583, v594);
												v596 = any(&v595);
												if v596 {
													v599 = sub_r(v559, v588);
													v602 = ne64(and_r(v575, splat64(2u64 as u64)), splat64(0u64 as u64));
													v603 = and_r(v595, v602);
													v604 = cat_w(v599, R([vdupq_n_u32(0); 8]));
													v605 = bsl_w(v603, v604, v593);
													v606 = orr_r(v594, v603);
													v607 = bic_r(v595, v606);
													v609 = ceq_r(v599, splat(0u32 as u32));
													v610 = and_r(v607, v609);
													v611 = bsl_w(v610, splat64(v563 as u64), v605);
													v612 = orr_r(v606, v610);
													v613 = bic_r(v607, v612);
													v616 = bsl_w(v613, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v604), v611);
													(v619, v620, v621, v622) = (v424, v616, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												} else {
													(v619, v620, v621, v622) = (v424, v593, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												}
											} else {
												(v619, v620, v621, v622) = (v424, v581, splat64(v32 as u64), splat64(v32 as u64));
												break 'b97;
											}
										} else {
											(v619, v620, v621, v622) = (v424, splat64(v563 as u64), splat64(v32 as u64), splat64(v32 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v623 = any(&v619);
											if v623 {
												v628 = 1u64.wrapping_shl(32u64 as u32);
												v631 = ne64(and_r(v620, splat64(v628 as u64)), splat64(0u64 as u64));
												v632 = and_r(v619, v631);
												v633 = any(&v632);
												if v633 {
													'b120: {
														v636 = lo::<8, 16>(v620);
														v638 = ceq_r(v636, splat(0u32 as u32));
														v639 = and_r(v632, v638);
														v640 = bsl_w(v639, splat64(v563 as u64), v621);
														v641 = bic_r(v632, v639);
														v642 = any(&v641);
														if v642 {
															v645 = sub_r(v636, splat(1u32 as u32));
															v646 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v641, v11, v12, v11, 0u32, v645);
															v647 = bsl_w(v641, v646, v622);
															v650 = eq64(and_r(v647, splat64(1u64 as u64)), splat64(0u64 as u64));
															v651 = and_r(v641, v650);
															v653 = bsl_w(v651, cat_w(v645, R([vdupq_n_u32(0); 8])), v640);
															v654 = orr_r(v639, v651);
															v655 = bic_r(v641, v654);
															v656 = any(&v655);
															if v656 {
																v664 = lo::<8, 16>(shr64(v647, (2u64 as u32) % 64));
																v667 = cge_r(sub_r(v664, splat(1u32 as u32)), v636);
																v668 = and_r(v655, v667);
																v669 = bsl_w(v668, splat64(v563 as u64), v653);
																v670 = orr_r(v654, v668);
																v671 = bic_r(v655, v670);
																v672 = any(&v671);
																if v672 {
																	v675 = sub_r(v636, v664);
																	v678 = ne64(and_r(v647, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v679 = and_r(v671, v678);
																	v680 = cat_w(v675, R([vdupq_n_u32(0); 8]));
																	v681 = bsl_w(v679, v680, v669);
																	v682 = orr_r(v670, v679);
																	v683 = bic_r(v671, v682);
																	v685 = ceq_r(v675, splat(0u32 as u32));
																	v686 = and_r(v683, v685);
																	v687 = bsl_w(v686, splat64(v563 as u64), v681);
																	v688 = orr_r(v682, v686);
																	v689 = bic_r(v683, v688);
																	v691 = bsl_w(v689, orr_r(splat64(v628 as u64), v680), v687);
																	(v659, v660) = (v691, v647);
																	break 'b120;
																} else {
																	(v659, v660) = (v669, v647);
																	break 'b120;
																}
															} else {
																(v659, v660) = (v653, v647);
																break 'b120;
															}
														} else {
															(v659, v660) = (v640, v622);
															break 'b120;
														}
													}
													v661 = bsl_w(v632, v659, v620);
													(v619, v620, v621, v622) = (v632, v661, v659, v660);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v626 = bsl_r(v424, (lo::<8, 16>(v620)), v418);
										v568 = v626;
										break 'b92;
									}
								} else {
									v568 = v418;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v568); let ys = [0; 32]; let b = bits(&v403); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
	let mut v140: bool;
	let mut v141: R<8>;
	let mut v142: u32;
	let mut v120: R<8>;
	let mut v144: u32;
	let mut v135: R<8>;
	let mut v152: R<8>;
	let mut v153: bool;
	let mut v154: R<8>;
	let mut v155: bool;
	let mut v158: u32;
	let mut v148: bool;
	let mut v167: R<8>;
	let mut v170: R<8>;
	let mut v173: R<8>;
	let mut v174: bool;
	let mut v177: R<8>;
	let mut v178: bool;
	let mut v182: R<16>;
	let mut v184: R<8>;
	let mut v185: R<8>;
	let mut v186: u64;
	let mut v187: R<8>;
	let mut v188: bool;
	let mut v312: R<8>;
	let mut v313: R<8>;
	let mut v314: u64;
	let mut v315: R<8>;
	let mut v316: bool;
	let mut v319: R<8>;
	let mut v191: R<8>;
	let mut v192: R<16>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v198: R<16>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: bool;
	let mut v236: R<8>;
	let mut v237: R<16>;
	let mut v238: R<16>;
	let mut v239: R<16>;
	let mut v324: R<8>;
	let mut v325: R<16>;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v331: R<16>;
	let mut v332: R<8>;
	let mut v333: R<8>;
	let mut v334: bool;
	let mut v337: R<16>;
	let mut v321: R<8>;
	let mut v322: bool;
	let mut v205: R<8>;
	let mut v208: R<8>;
	let mut v209: R<8>;
	let mut v210: R<16>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: bool;
	let mut v240: bool;
	let mut v355: R<8>;
	let mut v358: R<8>;
	let mut v359: R<8>;
	let mut v360: R<16>;
	let mut v361: R<8>;
	let mut v362: R<8>;
	let mut v363: bool;
	let mut v339: R<16>;
	let mut v343: R<8>;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v348: R<8>;
	let mut v352: R<8>;
	let mut v386: R<8>;
	let mut v389: R<16>;
	let mut v393: R<8>;
	let mut v216: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: R<16>;
	let mut v222: R<16>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<16>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v233: R<16>;
	let mut v245: u64;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v250: bool;
	let mut v366: R<8>;
	let mut v369: R<8>;
	let mut v370: R<8>;
	let mut v371: R<16>;
	let mut v372: R<16>;
	let mut v373: R<8>;
	let mut v374: R<8>;
	let mut v376: R<8>;
	let mut v377: R<8>;
	let mut v378: R<16>;
	let mut v379: R<8>;
	let mut v380: R<8>;
	let mut v383: R<16>;
	let mut v397: R<8>;
	let mut v398: R<8>;
	let mut v399: bool;
	let mut v253: R<8>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<16>;
	let mut v258: R<8>;
	let mut v259: bool;
	let mut v243: R<8>;
	let mut v403: R<8>;
	let mut v404: R<8>;
	let mut v405: R<8>;
	let mut v406: R<8>;
	let mut v407: R<8>;
	let mut v408: R<16>;
	let mut v409: R<16>;
	let mut v410: R<8>;
	let mut v262: R<8>;
	let mut v263: R<16>;
	let mut v264: R<16>;
	let mut v267: R<8>;
	let mut v268: R<8>;
	let mut v270: R<16>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v276: R<16>;
	let mut v277: R<16>;
	let mut v411: bool;
	let mut v281: R<8>;
	let mut v284: R<8>;
	let mut v285: R<8>;
	let mut v286: R<16>;
	let mut v287: R<8>;
	let mut v288: R<8>;
	let mut v289: bool;
	let mut v278: R<16>;
	let mut v423: bool;
	let mut v413: R<8>;
	let mut v292: R<8>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: R<16>;
	let mut v298: R<16>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v302: R<8>;
	let mut v303: R<8>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v306: R<8>;
	let mut v308: R<16>;
	let mut v427: R<8>;
	let mut v430: R<8>;
	let mut v433: R<8>;
	let mut v415: R<8>;
	let mut v418: R<8>;
	let mut v419: R<8>;
	let mut v420: bool;
	let mut v434: R<8>;
	let mut v435: R<8>;
	let mut v436: bool;
	let mut v554: R<8>;
	let mut v556: R<8>;
	let mut v557: R<8>;
	let mut v558: u64;
	let mut v559: R<8>;
	let mut v560: bool;
	let mut v563: R<8>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v444: R<8>;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v453: R<8>;
	let mut v454: R<8>;
	let mut v455: R<8>;
	let mut v456: bool;
	let mut v569: R<8>;
	let mut v570: R<16>;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v576: R<16>;
	let mut v577: R<8>;
	let mut v578: R<8>;
	let mut v579: bool;
	let mut v614: R<8>;
	let mut v615: R<16>;
	let mut v616: R<16>;
	let mut v617: R<16>;
	let mut v567: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v466: R<8>;
	let mut v583: R<8>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<16>;
	let mut v589: R<8>;
	let mut v590: R<8>;
	let mut v591: bool;
	let mut v618: bool;
	let mut v468: R<8>;
	let mut v469: R<8>;
	let mut v470: bool;
	let mut v594: R<8>;
	let mut v597: R<8>;
	let mut v598: R<8>;
	let mut v599: R<16>;
	let mut v600: R<16>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v604: R<8>;
	let mut v605: R<8>;
	let mut v606: R<16>;
	let mut v607: R<8>;
	let mut v608: R<8>;
	let mut v611: R<16>;
	let mut v623: u64;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: bool;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v475: u64;
	let mut v476: R<16>;
	let mut v477: R<8>;
	let mut v478: bool;
	let mut v481: R<8>;
	let mut v482: R<16>;
	let mut v483: R<16>;
	let mut v484: R<8>;
	let mut v631: R<8>;
	let mut v633: R<8>;
	let mut v634: R<8>;
	let mut v635: R<16>;
	let mut v636: R<8>;
	let mut v637: bool;
	let mut v621: R<8>;
	let mut v489: R<8>;
	let mut v490: R<16>;
	let mut v491: R<16>;
	let mut v494: R<8>;
	let mut v495: R<8>;
	let mut v497: R<16>;
	let mut v498: R<8>;
	let mut v499: R<8>;
	let mut v500: bool;
	let mut v503: R<16>;
	let mut v504: R<16>;
	let mut v485: R<8>;
	let mut v486: R<8>;
	let mut v487: bool;
	let mut v640: R<8>;
	let mut v641: R<16>;
	let mut v642: R<16>;
	let mut v645: R<8>;
	let mut v646: R<8>;
	let mut v648: R<16>;
	let mut v649: R<8>;
	let mut v650: R<8>;
	let mut v651: bool;
	let mut v654: R<16>;
	let mut v655: R<16>;
	let mut v518: R<8>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v523: R<16>;
	let mut v524: R<8>;
	let mut v525: R<8>;
	let mut v526: bool;
	let mut v508: R<8>;
	let mut v509: R<8>;
	let mut v510: R<8>;
	let mut v511: R<8>;
	let mut v514: R<8>;
	let mut v515: R<8>;
	let mut v550: R<8>;
	let mut v659: R<8>;
	let mut v662: R<8>;
	let mut v663: R<8>;
	let mut v664: R<16>;
	let mut v665: R<8>;
	let mut v666: R<8>;
	let mut v667: bool;
	let mut v656: R<16>;
	let mut v529: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: R<16>;
	let mut v535: R<16>;
	let mut v536: R<8>;
	let mut v537: R<8>;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v541: R<16>;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v546: R<16>;
	let mut v670: R<8>;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v675: R<16>;
	let mut v676: R<16>;
	let mut v677: R<8>;
	let mut v678: R<8>;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v682: R<16>;
	let mut v683: R<8>;
	let mut v684: R<8>;
	let mut v686: R<16>;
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
			(v140, v141, v142) = (v30, v22, 0u32);
			'l25: loop {
				'b30: {
					v144 = (if true { AtomicU32::from_ptr((v74.wrapping_add(128u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
					if ((v144 >= v77)) {
						(v152, v153) = (v10, true);
						break 'b30;
					} else {
						(v152, v153) = (v141, v140);
						break 'b30;
					}
				}
				'b35: {
					v154 = bic_r(v10, v152);
					v155 = any(&v154);
					if v155 {
						v158 = if any(&v154) { v142.wrapping_add(1u32) } else { v142 };
						if v155 {
							if ((v158 < 65536u32)) {
								(v140, v141, v142) = (v153, v152, v158);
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
					v148 = (!(if any(&v154) { false } else { v153 }));
					if v148 {
						{ let b = bits(&v10); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15.wrapping_add(384u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						break 'b40;
					} else {
						break 'b40;
					}
				}
				v170 = sub_r(v68, v69);
				if v148 {
					v173 = clt_r(v68, splat(v37 as u32));
					v174 = any(&v173);
					if v174 {
						'b54: {
							v182 = add64(splat64(v13 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v184 = ceq_r(v68, splat(0u32 as u32));
							v185 = and_r(v173, v184);
							v186 = (4294967295u32 as u64);
							v187 = bic_r(v173, v185);
							v188 = any(&v187);
							if v188 {
								v191 = sub_r(v68, splat(1u32 as u32));
								v192 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v187, v11, v12, v11, 0u32, v191);
								v195 = eq64(and_r(v192, splat64(1u64 as u64)), splat64(0u64 as u64));
								v196 = and_r(v187, v195);
								v198 = bsl_w(v196, cat_w(v191, R([vdupq_n_u32(0); 8])), splat64(v186 as u64));
								v199 = orr_r(v185, v196);
								v200 = bic_r(v187, v199);
								v201 = any(&v200);
								if v201 {
									v205 = lo::<8, 16>(shr64(v192, (2u64 as u32) % 64));
									v208 = cge_r(sub_r(v205, splat(1u32 as u32)), v68);
									v209 = and_r(v200, v208);
									v210 = bsl_w(v209, splat64(v186 as u64), v198);
									v211 = orr_r(v199, v209);
									v212 = bic_r(v200, v211);
									v213 = any(&v212);
									if v213 {
										v216 = sub_r(v68, v205);
										v219 = ne64(and_r(v192, splat64(2u64 as u64)), splat64(0u64 as u64));
										v220 = and_r(v212, v219);
										v221 = cat_w(v216, R([vdupq_n_u32(0); 8]));
										v222 = bsl_w(v220, v221, v210);
										v223 = orr_r(v211, v220);
										v224 = bic_r(v212, v223);
										v226 = ceq_r(v216, splat(0u32 as u32));
										v227 = and_r(v224, v226);
										v228 = bsl_w(v227, splat64(v186 as u64), v222);
										v229 = orr_r(v223, v227);
										v230 = bic_r(v224, v229);
										v233 = bsl_w(v230, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v221), v228);
										(v236, v237, v238, v239) = (v173, v233, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									} else {
										(v236, v237, v238, v239) = (v173, v210, splat64(v32 as u64), splat64(v32 as u64));
										break 'b54;
									}
								} else {
									(v236, v237, v238, v239) = (v173, v198, splat64(v32 as u64), splat64(v32 as u64));
									break 'b54;
								}
							} else {
								(v236, v237, v238, v239) = (v173, splat64(v186 as u64), splat64(v32 as u64), splat64(v32 as u64));
								break 'b54;
							}
						}
						'l54: loop {
							'b69: {
								v240 = any(&v236);
								if v240 {
									v245 = 1u64.wrapping_shl(32u64 as u32);
									v248 = ne64(and_r(v237, splat64(v245 as u64)), splat64(0u64 as u64));
									v249 = and_r(v236, v248);
									v250 = any(&v249);
									if v250 {
										'b77: {
											v253 = lo::<8, 16>(v237);
											v255 = ceq_r(v253, splat(0u32 as u32));
											v256 = and_r(v249, v255);
											v257 = bsl_w(v256, splat64(v186 as u64), v238);
											v258 = bic_r(v249, v256);
											v259 = any(&v258);
											if v259 {
												v262 = sub_r(v253, splat(1u32 as u32));
												v263 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v258, v11, v12, v11, 0u32, v262);
												v264 = bsl_w(v258, v263, v239);
												v267 = eq64(and_r(v264, splat64(1u64 as u64)), splat64(0u64 as u64));
												v268 = and_r(v258, v267);
												v270 = bsl_w(v268, cat_w(v262, R([vdupq_n_u32(0); 8])), v257);
												v271 = orr_r(v256, v268);
												v272 = bic_r(v258, v271);
												v273 = any(&v272);
												if v273 {
													v281 = lo::<8, 16>(shr64(v264, (2u64 as u32) % 64));
													v284 = cge_r(sub_r(v281, splat(1u32 as u32)), v253);
													v285 = and_r(v272, v284);
													v286 = bsl_w(v285, splat64(v186 as u64), v270);
													v287 = orr_r(v271, v285);
													v288 = bic_r(v272, v287);
													v289 = any(&v288);
													if v289 {
														v292 = sub_r(v253, v281);
														v295 = ne64(and_r(v264, splat64(2u64 as u64)), splat64(0u64 as u64));
														v296 = and_r(v288, v295);
														v297 = cat_w(v292, R([vdupq_n_u32(0); 8]));
														v298 = bsl_w(v296, v297, v286);
														v299 = orr_r(v287, v296);
														v300 = bic_r(v288, v299);
														v302 = ceq_r(v292, splat(0u32 as u32));
														v303 = and_r(v300, v302);
														v304 = bsl_w(v303, splat64(v186 as u64), v298);
														v305 = orr_r(v299, v303);
														v306 = bic_r(v300, v305);
														v308 = bsl_w(v306, orr_r(splat64(v245 as u64), v297), v304);
														(v276, v277) = (v308, v264);
														break 'b77;
													} else {
														(v276, v277) = (v286, v264);
														break 'b77;
													}
												} else {
													(v276, v277) = (v270, v264);
													break 'b77;
												}
											} else {
												(v276, v277) = (v257, v239);
												break 'b77;
											}
										}
										v278 = bsl_w(v249, v276, v237);
										(v236, v237, v238, v239) = (v249, v278, v276, v277);
										continue 'l54;
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8((lo::<8, 16>(v237))); let ys = [0; 32]; let b = bits(&v173); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							return;
						}
					} else {
						return;
					}
				} else {
					'b51: {
						v177 = clt_r(v68, splat(v37 as u32));
						v178 = any(&v177);
						if v178 {
							'b57: {
								v312 = ceq_r(v68, splat(0u32 as u32));
								v313 = and_r(v177, v312);
								v314 = (4294967295u32 as u64);
								v315 = bic_r(v177, v313);
								v316 = any(&v315);
								if v316 {
									v324 = sub_r(v68, splat(1u32 as u32));
									v325 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v315, v11, v12, v11, 0u32, v324);
									v328 = eq64(and_r(v325, splat64(1u64 as u64)), splat64(0u64 as u64));
									v329 = and_r(v315, v328);
									v331 = bsl_w(v329, cat_w(v324, R([vdupq_n_u32(0); 8])), splat64(v314 as u64));
									v332 = orr_r(v313, v329);
									v333 = bic_r(v315, v332);
									v334 = any(&v333);
									if v334 {
										v355 = lo::<8, 16>(shr64(v325, (2u64 as u32) % 64));
										v358 = cge_r(sub_r(v355, splat(1u32 as u32)), v68);
										v359 = and_r(v333, v358);
										v360 = bsl_w(v359, splat64(v314 as u64), v331);
										v361 = orr_r(v332, v359);
										v362 = bic_r(v333, v361);
										v363 = any(&v362);
										if v363 {
											v366 = sub_r(v68, v355);
											v369 = ne64(and_r(v325, splat64(2u64 as u64)), splat64(0u64 as u64));
											v370 = and_r(v362, v369);
											v371 = cat_w(v366, R([vdupq_n_u32(0); 8]));
											v372 = bsl_w(v370, v371, v360);
											v373 = orr_r(v361, v370);
											v374 = bic_r(v362, v373);
											v376 = ceq_r(v366, splat(0u32 as u32));
											v377 = and_r(v374, v376);
											v378 = bsl_w(v377, splat64(v314 as u64), v372);
											v379 = orr_r(v373, v377);
											v380 = bic_r(v374, v379);
											v383 = bsl_w(v380, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v371), v378);
											v337 = v383;
											break 'b57;
										} else {
											v337 = v360;
											break 'b57;
										}
									} else {
										v337 = v331;
										break 'b57;
									}
								} else {
									v337 = splat64(v314 as u64);
									break 'b57;
								}
							}
							v339 = v337;
							v343 = ne64(and_r(v339, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
							v344 = bic_r(v177, v343);
							v345 = lo::<8, 16>(v339);
							v348 = bsl_r(v177, bsl_r(v344, v345, orr_r(splat(2147483648u32 as u32), v345)), splat(4294967295u32 as u32));
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v348); let ys = [0; 32]; let b = bits(&v177); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							v319 = v348;
							break 'b51;
						} else {
							v319 = splat(4294967295u32 as u32);
							break 'b51;
						}
					}
					'b66: {
						v321 = ceq_r(v70, splat(31u32 as u32));
						v322 = any(&v321);
						if v322 {
							v386 = R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
							v389 = add64(splat64(v14 as u64), mul64(cat_w(v386, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let a = at(0u64.wrapping_add((v14 as u64)), v386, 4); let xs = words8(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))); let ys = [0; 32]; let b = bits(&v321); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs8(o) };
							break 'b66;
						} else {
							break 'b66;
						}
					}
					v397 = cge_r(v68, splat(v37 as u32));
					v398 = bic_r(v10, v397);
					v399 = any(&v398);
					if v399 {
						(v403, v404, v405, v406, v407, v408, v409, v410) = (v398, splat(0u32 as u32), v319, splat(v23 as u32), splat(if v30 { u32::MAX } else { 0 }), splat64(v32 as u64), splat64(v32 as u64), splat(v23 as u32));
						'l74: loop {
							'b84: {
								v411 = any(&v403);
								if v411 {
									'b85: {
										v423 = (words8(clt_r(v404, splat(7u32 as u32)))[first(&v403) & 31] != 0);
										if v423 {
											v427 = cne_r(and_r(v405, splat(2147483648u32 as u32)), splat(0u32 as u32));
											v430 = bsl_r(v403, and_r(v427, clt_r(v405, splat(4294967294u32 as u32))), splat(if v423 { u32::MAX } else { 0 }));
											v433 = v430;
											break 'b85;
										} else {
											v433 = splat(if v423 { u32::MAX } else { 0 });
											break 'b85;
										}
									}
									v434 = v433;
									v435 = and_r(v403, v434);
									v436 = any(&v435);
									if v436 {
										'b98: {
											v439 = and_r(v405, splat(2147483648u32.wrapping_sub(1u32) as u32));
											v440 = R(core::array::from_fn(|r| vshlq_u32(v439.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
											v444 = { let a = at(0u64.wrapping_add((v14 as u64)), v440, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v435); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
											v445 = bsl_r(v435, v444, v406);
											v446 = cge_r(v439, v170);
											v453 = bsl_r(v435, orr_r(v446, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v445.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v439.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v407);
											v454 = v453;
											v455 = and_r(v435, v454);
											v456 = any(&v455);
											if v456 {
												v462 = { let a = at(0u64.wrapping_add((v13 as u64)), v439, 4); let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v455); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
												v463 = bsl_r(v455, v462, splat(4294967294u32 as u32));
												v466 = v463;
												break 'b98;
											} else {
												v466 = splat(4294967294u32 as u32);
												break 'b98;
											}
										}
										'b110: {
											v468 = ceq_r(v466, splat(4294967294u32 as u32));
											v469 = and_r(v435, v468);
											v470 = any(&v469);
											if v470 {
												'b115: {
													v473 = ceq_r(v439, splat(0u32 as u32));
													v474 = and_r(v469, v473);
													v475 = (4294967295u32 as u64);
													v476 = bsl_w(v474, splat64(v475 as u64), v408);
													v477 = bic_r(v469, v474);
													v478 = any(&v477);
													if v478 {
														v489 = sub_r(v439, splat(1u32 as u32));
														v490 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v477, v11, v12, v11, 0u32, v489);
														v491 = bsl_w(v477, v490, v409);
														v494 = eq64(and_r(v491, splat64(1u64 as u64)), splat64(0u64 as u64));
														v495 = and_r(v477, v494);
														v497 = bsl_w(v495, cat_w(v489, R([vdupq_n_u32(0); 8])), v476);
														v498 = orr_r(v474, v495);
														v499 = bic_r(v477, v498);
														v500 = any(&v499);
														if v500 {
															v518 = lo::<8, 16>(shr64(v491, (2u64 as u32) % 64));
															v521 = cge_r(sub_r(v518, splat(1u32 as u32)), v439);
															v522 = and_r(v499, v521);
															v523 = bsl_w(v522, splat64(v475 as u64), v497);
															v524 = orr_r(v498, v522);
															v525 = bic_r(v499, v524);
															v526 = any(&v525);
															if v526 {
																v529 = sub_r(v439, v518);
																v532 = ne64(and_r(v491, splat64(2u64 as u64)), splat64(0u64 as u64));
																v533 = and_r(v525, v532);
																v534 = cat_w(v529, R([vdupq_n_u32(0); 8]));
																v535 = bsl_w(v533, v534, v523);
																v536 = orr_r(v524, v533);
																v537 = bic_r(v525, v536);
																v539 = ceq_r(v529, splat(0u32 as u32));
																v540 = and_r(v537, v539);
																v541 = bsl_w(v540, splat64(v475 as u64), v535);
																v542 = orr_r(v536, v540);
																v543 = bic_r(v537, v542);
																v546 = bsl_w(v543, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v534), v541);
																(v503, v504) = (v546, v491);
																break 'b115;
															} else {
																(v503, v504) = (v523, v491);
																break 'b115;
															}
														} else {
															(v503, v504) = (v497, v491);
															break 'b115;
														}
													} else {
														(v503, v504) = (v476, v409);
														break 'b115;
													}
												}
												v508 = ne64(and_r(v503, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
												v509 = and_r(v469, v508);
												v510 = bic_r(v469, v508);
												v511 = lo::<8, 16>(v503);
												v514 = bsl_r(v510, v511, bsl_r(v509, orr_r(splat(2147483648u32 as u32), v511), v410));
												v515 = bsl_r(v469, v514, v466);
												(v481, v482, v483, v484) = (v515, v503, v504, v514);
												break 'b110;
											} else {
												(v481, v482, v483, v484) = (v466, v408, v409, v410);
												break 'b110;
											}
										}
										v485 = bsl_r(v435, v481, v405);
										v486 = bic_r(v435, v397);
										v487 = any(&v486);
										if v487 {
											v550 = bsl_r(v486, add_r(v404, splat(1u32 as u32)), v404);
											(v403, v404, v405, v406, v407, v408, v409, v410) = (v486, v550, v485, v445, v453, v482, v483, v484);
											continue 'l74;
										} else {
											v413 = v485;
											break 'b84;
										}
									} else {
										v413 = v405;
										break 'b84;
									}
								} else {
									v413 = v405;
									break 'b84;
								}
							}
							'b92: {
								v415 = cne_r(and_r(v413, splat(2147483648u32 as u32)), splat(0u32 as u32));
								v418 = and_r(v415, clt_r(v413, splat(4294967294u32 as u32)));
								v419 = and_r(v398, v418);
								v420 = any(&v419);
								if v420 {
									'b97: {
										v554 = and_r(v413, splat(2147483648u32.wrapping_sub(1u32) as u32));
										v556 = ceq_r(v554, splat(0u32 as u32));
										v557 = and_r(v419, v556);
										v558 = (4294967295u32 as u64);
										v559 = bic_r(v419, v557);
										v560 = any(&v559);
										if v560 {
											v569 = sub_r(v554, splat(1u32 as u32));
											v570 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v559, v11, v12, v11, 0u32, v569);
											v573 = eq64(and_r(v570, splat64(1u64 as u64)), splat64(0u64 as u64));
											v574 = and_r(v559, v573);
											v576 = bsl_w(v574, cat_w(v569, R([vdupq_n_u32(0); 8])), splat64(v558 as u64));
											v577 = orr_r(v557, v574);
											v578 = bic_r(v559, v577);
											v579 = any(&v578);
											if v579 {
												v583 = lo::<8, 16>(shr64(v570, (2u64 as u32) % 64));
												v586 = cge_r(sub_r(v583, splat(1u32 as u32)), v554);
												v587 = and_r(v578, v586);
												v588 = bsl_w(v587, splat64(v558 as u64), v576);
												v589 = orr_r(v577, v587);
												v590 = bic_r(v578, v589);
												v591 = any(&v590);
												if v591 {
													v594 = sub_r(v554, v583);
													v597 = ne64(and_r(v570, splat64(2u64 as u64)), splat64(0u64 as u64));
													v598 = and_r(v590, v597);
													v599 = cat_w(v594, R([vdupq_n_u32(0); 8]));
													v600 = bsl_w(v598, v599, v588);
													v601 = orr_r(v589, v598);
													v602 = bic_r(v590, v601);
													v604 = ceq_r(v594, splat(0u32 as u32));
													v605 = and_r(v602, v604);
													v606 = bsl_w(v605, splat64(v558 as u64), v600);
													v607 = orr_r(v601, v605);
													v608 = bic_r(v602, v607);
													v611 = bsl_w(v608, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v599), v606);
													(v614, v615, v616, v617) = (v419, v611, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												} else {
													(v614, v615, v616, v617) = (v419, v588, splat64(v32 as u64), splat64(v32 as u64));
													break 'b97;
												}
											} else {
												(v614, v615, v616, v617) = (v419, v576, splat64(v32 as u64), splat64(v32 as u64));
												break 'b97;
											}
										} else {
											(v614, v615, v616, v617) = (v419, splat64(v558 as u64), splat64(v32 as u64), splat64(v32 as u64));
											break 'b97;
										}
									}
									'l97: loop {
										'b107: {
											v618 = any(&v614);
											if v618 {
												v623 = 1u64.wrapping_shl(32u64 as u32);
												v626 = ne64(and_r(v615, splat64(v623 as u64)), splat64(0u64 as u64));
												v627 = and_r(v614, v626);
												v628 = any(&v627);
												if v628 {
													'b120: {
														v631 = lo::<8, 16>(v615);
														v633 = ceq_r(v631, splat(0u32 as u32));
														v634 = and_r(v627, v633);
														v635 = bsl_w(v634, splat64(v558 as u64), v616);
														v636 = bic_r(v627, v634);
														v637 = any(&v636);
														if v637 {
															v640 = sub_r(v631, splat(1u32 as u32));
															v641 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v636, v11, v12, v11, 0u32, v640);
															v642 = bsl_w(v636, v641, v617);
															v645 = eq64(and_r(v642, splat64(1u64 as u64)), splat64(0u64 as u64));
															v646 = and_r(v636, v645);
															v648 = bsl_w(v646, cat_w(v640, R([vdupq_n_u32(0); 8])), v635);
															v649 = orr_r(v634, v646);
															v650 = bic_r(v636, v649);
															v651 = any(&v650);
															if v651 {
																v659 = lo::<8, 16>(shr64(v642, (2u64 as u32) % 64));
																v662 = cge_r(sub_r(v659, splat(1u32 as u32)), v631);
																v663 = and_r(v650, v662);
																v664 = bsl_w(v663, splat64(v558 as u64), v648);
																v665 = orr_r(v649, v663);
																v666 = bic_r(v650, v665);
																v667 = any(&v666);
																if v667 {
																	v670 = sub_r(v631, v659);
																	v673 = ne64(and_r(v642, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v674 = and_r(v666, v673);
																	v675 = cat_w(v670, R([vdupq_n_u32(0); 8]));
																	v676 = bsl_w(v674, v675, v664);
																	v677 = orr_r(v665, v674);
																	v678 = bic_r(v666, v677);
																	v680 = ceq_r(v670, splat(0u32 as u32));
																	v681 = and_r(v678, v680);
																	v682 = bsl_w(v681, splat64(v558 as u64), v676);
																	v683 = orr_r(v677, v681);
																	v684 = bic_r(v678, v683);
																	v686 = bsl_w(v684, orr_r(splat64(v623 as u64), v675), v682);
																	(v654, v655) = (v686, v642);
																	break 'b120;
																} else {
																	(v654, v655) = (v664, v642);
																	break 'b120;
																}
															} else {
																(v654, v655) = (v648, v642);
																break 'b120;
															}
														} else {
															(v654, v655) = (v635, v617);
															break 'b120;
														}
													}
													v656 = bsl_w(v627, v654, v615);
													(v614, v615, v616, v617) = (v627, v656, v654, v655);
													continue 'l97;
												} else {
													break 'b107;
												}
											} else {
												break 'b107;
											}
										}
										v621 = bsl_r(v419, (lo::<8, 16>(v615)), v413);
										v563 = v621;
										break 'b92;
									}
								} else {
									v563 = v413;
									break 'b92;
								}
							}
							{ let a = at(0u64.wrapping_add((v13 as u64)), v68, 4); let xs = words8(v563); let ys = [0; 32]; let b = bits(&v398); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
