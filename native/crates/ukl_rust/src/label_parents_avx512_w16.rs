//! `label_parents` at 16 lanes (1 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<2>) -> [u64; 16] {
	let x = words2(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 16] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 16]) -> R<2> {
	regs2(core::array::from_fn(|j| if j < 16 { a[j] as u32 } else { (a[j - 16] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<1>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
unsafe fn at(b: u64, i: R<1>, s: u64) -> [u64; 16] {
	let i = words1(i);
	core::array::from_fn(|j| b.wrapping_add((i[j] as u64).wrapping_mul(s)))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<2> {
	r64(core::array::from_fn(|j| (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned()))
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<2>) {
	let a = l64(v);
	for j in 0..16 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<2> {
	r64(core::array::from_fn(|j| b.wrapping_add((j as u64).wrapping_mul(s))))
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
unsafe fn cpy(t: [u64; 16], f: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
unsafe fn zro(t: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
unsafe fn cpyb(t: u64, f: u64, k: &R<1>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 16 * n);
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
unsafe fn zrob(t: u64, k: &R<1>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 16 * n);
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b1_clif_f16_get(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v73: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v107: R<1>;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v111: R<1>;
	let mut v131: R<1>;
	let mut v129: R<1>;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: bool;
	let mut v184: R<1>;
	let mut v182: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v227: R<1>;
	let mut v237: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u64;
	let mut v246: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v259: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v276: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v320: R<1>;
	let mut v318: R<1>;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v333: R<2>;
	let mut v337: R<2>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v360: R<2>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v38 = 4u32.wrapping_mul(a3);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v38 as u32) % 32) as i32))))), splat(15u32 as u32));
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v47 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v48 = mul_r(v42, v47);
		v53 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v54 = add_r(v48, v53);
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
				v64 = sub_r(v62, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = splat(16u32 as u32);
					break 'b8;
				} else {
					v107 = lda_u32(add64(a1, splat64((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v109 = v107;
					break 'b8;
				}
			}
			v111 = add_r(v54, mul_r(v68, v109));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = cge_r(v40, splat(8u32 as u32));
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = bsl_w(v76, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v40, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64));
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), v40);
		v85 = cat_w(v73, R([vdupq_n_u32(0); 1]));
		v92 = lda_u64(add64(a0, add64(v85, cat_w(v84, R([vdupq_n_u32(0); 1])))), v10);
		v95 = and_r(v92, v82);
		v97 = eq64(v95, v82);
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				v116 = (v115 == 12u32);
				v118 = v116;
				if v118 {
					v131 = splat(16u32 as u32);
					break 'b12;
				} else {
					v129 = lda_u32(add64(a1, splat64((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = splat(16u32 as u32);
					break 'b15;
				} else {
					v142 = lda_u32(add64(a1, splat64((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = cat_w(v144, R([vdupq_n_u32(0); 1]));
				v148 = add64(v146, cat_w(v145, R([vdupq_n_u32(0); 1])));
				if v100 {
					v152 = lda_u32(add64(a0, v148), v98);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 1]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<1, 2>(and_r(v156, splat64(v158 as u64)));
				v163 = add64(v146, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				if v100 {
					v167 = lda_u32(add64(a0, v163), v98);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 1]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<1, 2>(and_r(v171, splat64(v158 as u64)));
				v175 = false;
				if v175 {
					v184 = splat(16u32 as u32);
					break 'b24;
				} else {
					v182 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v184, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v195 = ceq_r(v193, splat(0u32 as u32));
				v196 = bic_r(v98, v195);
				v197 = any(&v196);
				if v197 {
					'b32: {
						v201 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
						v203 = clt_r(v201, v173);
						v204 = bic_r(v196, v203);
						v205 = bsl_r(v204, v173, v201);
						v206 = cat_w(v131, R([vdupq_n_u32(0); 1]));
						v208 = add64(v206, cat_w(v205, R([vdupq_n_u32(0); 1])));
						if v197 {
							if v197 {
								v231 = lda_u16(add64(a0, v208), v196);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 1]));
								v224 = v232;
								break 'b32;
							} else {
								v224 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v224 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v227 = bsl_r(v196, (lo::<1, 2>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v211 = v227;
					break 'b29;
				} else {
					v211 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = add_r(v160, mul_r(splat(2u32 as u32), v193));
				v215 = clt_r(v213, v173);
				v216 = bic_r(v98, v215);
				v217 = bsl_r(v216, v173, v213);
				v218 = cat_w(v131, R([vdupq_n_u32(0); 1]));
				v220 = add64(v218, cat_w(v217, R([vdupq_n_u32(0); 1])));
				if v100 {
					if v100 {
						v250 = lda_u16(add64(a0, v220), v98);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 1]));
						v237 = v251;
						break 'b37;
					} else {
						v237 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v237 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v239 = lo::<1, 2>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v254, v255, v256) = (v98, v211, v211);
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v262 = clt_r(v255, v239);
						v263 = and_r(v254, v262);
						v264 = any(&v263);
						if v264 {
							v267 = add_r(v241, v255);
							v269 = clt_r(v267, v173);
							v270 = bic_r(v263, v269);
							v276 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v270, v173, v267), R([vdupq_n_u32(0); 1])))), v263);
							v277 = (v243 as u64);
							v278 = orr_r(v276, splat64(v277 as u64));
							v279 = v246;
							v282 = sub64(v278, and_r(v279, splat64(((!v277)) as u64)));
							v284 = and_r(mvn_r(v276), v279);
							v286 = mvn_r(eor_r(v276, v279));
							v290 = and_r(splat64(v277 as u64), orr_r(v284, and_r(v286, mvn_r(v282))));
							v291 = sub_r(v239, v255);
							v293 = cge_r(v291, splat(8u32 as u32));
							v294 = bic_r(v263, v293);
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<1, 2>(v303))), v256);
							if v264 {
								v310 = bsl_r(v263, add_r(v255, splat(8u32 as u32)), v255);
								(v254, v255, v256) = (v263, v310, v306);
								continue 'l38;
							} else {
								v259 = v306;
								break 'b43;
							}
						} else {
							v259 = v256;
							break 'b43;
						}
					} else {
						v259 = v256;
						break 'b43;
					}
				}
				'b48: {
					if v175 {
						v320 = splat(16u32 as u32);
						break 'b48;
					} else {
						v318 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
						v320 = v318;
						break 'b48;
					}
				}
				'b53: {
					v322 = (v114.wrapping_add(16u32) & 31u32);
					v324 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((v322 as u32) % 32) as i32))))), splat(15u32 as u32));
					v327 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v329 = clt_r(v327, v173);
					v330 = bic_r(v98, v329);
					v333 = add64(v218, cat_w(bsl_r(v330, v173, v327), R([vdupq_n_u32(0); 1])));
					if v100 {
						if v100 {
							v364 = lda_u16(add64(a0, v333), v98);
							v365 = cat_w(v364, R([vdupq_n_u32(0); 1]));
							v337 = v365;
							break 'b53;
						} else {
							v337 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v337 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v340 = add_r(v241, (lo::<1, 2>(and_r(v337, splat64(65535u64 as u64)))));
				v342 = add_r(v340, mul_r(v259, v324));
				v344 = clt_r(v342, v173);
				v345 = bic_r(v98, v344);
				v351 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v345, v173, v342), R([vdupq_n_u32(0); 1])))), v98);
				v353 = cge_r(v324, splat(8u32 as u32));
				v354 = bic_r(v98, v353);
				v360 = and_r(v351, bsl_w(v354, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64)));
				v121 = v360;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b2_clif_f16_get(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v73: R<1>;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v111: R<1>;
	let mut v131: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: u32;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: bool;
	let mut v184: u32;
	let mut v182: u32;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v211: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v220: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v227: R<1>;
	let mut v237: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u64;
	let mut v246: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v259: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v276: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v320: u32;
	let mut v318: u32;
	let mut v324: u32;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v337: R<2>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v360: R<2>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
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
				v64 = sub_r(splat(v62 as u32), R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = 16u32;
					break 'b8;
				} else {
					v107 = (((a1.wrapping_add((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = v107;
					break 'b8;
				}
			}
			v111 = add_r(v54, mul_r(v68, splat(v109 as u32)));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = splat(if ((v40 >= 8u32)) { u32::MAX } else { 0 });
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = if any(&v76) { 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 };
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v40 as u32));
		v85 = cat_w(v73, R([vdupq_n_u32(0); 1]));
		v92 = lda_u64(add64(splat64(a0 as u64), add64(v85, cat_w(v84, R([vdupq_n_u32(0); 1])))), v10);
		v95 = and_r(v92, splat64(v82 as u64));
		v97 = eq64(v95, splat64(v82 as u64));
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				v116 = (v115 == 12u32);
				v118 = v116;
				if v118 {
					v131 = 16u32;
					break 'b12;
				} else {
					v129 = (((a1.wrapping_add((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = 16u32;
					break 'b15;
				} else {
					v142 = (((a1.wrapping_add((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = (v144 as u64);
				v148 = add64(splat64(v146 as u64), cat_w(v145, R([vdupq_n_u32(0); 1])));
				if v100 {
					v152 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v145), 1);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 1]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<1, 2>(and_r(v156, splat64(v158 as u64)));
				v161 = add_r(v145, splat(4u32 as u32));
				v163 = add64(splat64(v146 as u64), cat_w(v161, R([vdupq_n_u32(0); 1])));
				if v100 {
					v167 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v161), 1);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 1]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<1, 2>(and_r(v171, splat64(v158 as u64)));
				v175 = false;
				if v175 {
					v184 = 16u32;
					break 'b24;
				} else {
					v182 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(splat(v184.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v195 = ceq_r(v193, splat(0u32 as u32));
				v196 = bic_r(v98, v195);
				v197 = any(&v196);
				if v197 {
					'b32: {
						v201 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
						v203 = clt_r(v201, v173);
						v204 = bic_r(v196, v203);
						v205 = bsl_r(v204, v173, v201);
						v206 = (v131 as u64);
						v208 = add64(splat64(v206 as u64), cat_w(v205, R([vdupq_n_u32(0); 1])));
						if v197 {
							if v197 {
								v231 = ld_u16((0u64.wrapping_add((v206 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v196, v205), 1);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 1]));
								v224 = v232;
								break 'b32;
							} else {
								v224 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v224 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v227 = bsl_r(v196, (lo::<1, 2>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v211 = v227;
					break 'b29;
				} else {
					v211 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = add_r(v160, mul_r(splat(2u32 as u32), v193));
				v215 = clt_r(v213, v173);
				v216 = bic_r(v98, v215);
				v217 = bsl_r(v216, v173, v213);
				v218 = (v131 as u64);
				v220 = add64(splat64(v218 as u64), cat_w(v217, R([vdupq_n_u32(0); 1])));
				if v100 {
					if v100 {
						v250 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v217), 1);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 1]));
						v237 = v251;
						break 'b37;
					} else {
						v237 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v237 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v239 = lo::<1, 2>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v254, v255, v256) = (v98, v211, v211);
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v262 = clt_r(v255, v239);
						v263 = and_r(v254, v262);
						v264 = any(&v263);
						if v264 {
							v267 = add_r(v241, v255);
							v269 = clt_r(v267, v173);
							v270 = bic_r(v263, v269);
							v271 = bsl_r(v270, v173, v267);
							v276 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v263, v271), 1);
							v277 = (v243 as u64);
							v278 = orr_r(v276, splat64(v277 as u64));
							v279 = v246;
							v282 = sub64(v278, and_r(v279, splat64(((!v277)) as u64)));
							v284 = and_r(mvn_r(v276), v279);
							v286 = mvn_r(eor_r(v276, v279));
							v290 = and_r(splat64(v277 as u64), orr_r(v284, and_r(v286, mvn_r(v282))));
							v291 = sub_r(v239, v255);
							v293 = cge_r(v291, splat(8u32 as u32));
							v294 = bic_r(v263, v293);
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<1, 2>(v303))), v256);
							if v264 {
								v310 = bsl_r(v263, add_r(v255, splat(8u32 as u32)), v255);
								(v254, v255, v256) = (v263, v310, v306);
								continue 'l38;
							} else {
								v259 = v306;
								break 'b43;
							}
						} else {
							v259 = v256;
							break 'b43;
						}
					} else {
						v259 = v256;
						break 'b43;
					}
				}
				'b48: {
					if v175 {
						v320 = 16u32;
						break 'b48;
					} else {
						v318 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v320 = v318;
						break 'b48;
					}
				}
				'b53: {
					v324 = (v320.wrapping_shr(((v114.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v327 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v329 = clt_r(v327, v173);
					v330 = bic_r(v98, v329);
					v331 = bsl_r(v330, v173, v327);
					v333 = add64(splat64(v218 as u64), cat_w(v331, R([vdupq_n_u32(0); 1])));
					if v100 {
						if v100 {
							v364 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v331), 1);
							v365 = cat_w(v364, R([vdupq_n_u32(0); 1]));
							v337 = v365;
							break 'b53;
						} else {
							v337 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v337 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v340 = add_r(v241, (lo::<1, 2>(and_r(v337, splat64(65535u64 as u64)))));
				v342 = add_r(v340, mul_r(v259, splat(v324 as u32)));
				v344 = clt_r(v342, v173);
				v345 = bic_r(v98, v344);
				v346 = bsl_r(v345, v173, v342);
				v351 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v346), 1);
				v353 = splat(if ((v324 >= 8u32)) { u32::MAX } else { 0 });
				v354 = bic_r(v98, v353);
				v360 = and_r(v351, bsl_w(v354, splat64(1u64.wrapping_shl(((v324.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v77 as u64)));
				v121 = v360;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
}

/// `label_parents`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p0(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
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
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v45: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v79: u32;
	let mut v84: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v207: u64;
	let mut v208: u64;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: R<1>;
	let mut v216: u64;
	let mut v217: R<1>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v222: bool;
	let mut v225: R<1>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v438: R<1>;
	let mut v244: u64;
	let mut v245: u64;
	let mut v247: u32;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v443: u32;
	let mut v256: R<1>;
	let mut v259: R<2>;
	let mut v261: bool;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v273: u64;
	let mut v274: u64;
	let mut v276: u32;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v290: bool;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v302: u64;
	let mut v303: u64;
	let mut v305: u32;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v317: R<2>;
	let mut v319: bool;
	let mut v321: u64;
	let mut v323: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: u64;
	let mut v332: u64;
	let mut v334: u32;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v346: R<2>;
	let mut v348: bool;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v360: u64;
	let mut v361: u64;
	let mut v363: u32;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v375: R<2>;
	let mut v377: bool;
	let mut v379: u64;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v389: u64;
	let mut v390: u64;
	let mut v392: u32;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v404: R<2>;
	let mut v406: bool;
	let mut v408: u64;
	let mut v410: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v418: u64;
	let mut v419: u64;
	let mut v421: u32;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<2>;
	let mut v430: R<1>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	'b5: {
		v13 = k;
		v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as u64);
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v31 = R([vdupq_n_u32(0); 1]);
		v32 = (cx.tg as u64).wrapping_add(0);
		v33 = (cx.tg as u64).wrapping_add(8192);
		v45 = 0u64;
		v56 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return 4294967295;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return 4294967295;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (cx.fp as u64).wrapping_add(12032);
	v93 = (cx.fp as u64).wrapping_add(29440);
	(((v93 as u64)) as *mut u64).write_unaligned(v17);
	v95 = (cx.fp as u64).wrapping_add(29448);
	(((v95 as u64)) as *mut u64).write_unaligned(v18);
	v97 = (cx.fp as u64).wrapping_add(29456);
	(((v97 as u64)) as *mut u64).write_unaligned(v19);
	v99 = (cx.fp as u64).wrapping_add(29464);
	(((v99 as u64)) as *mut u64).write_unaligned(v20);
	v101 = (cx.fp as u64).wrapping_add(29472);
	(((v101 as u64)) as *mut u64).write_unaligned(v21);
	v103 = (cx.fp as u64).wrapping_add(29480);
	(((v103 as u64)) as *mut u64).write_unaligned(v22);
	v105 = (cx.fp as u64).wrapping_add(29488);
	(((v105 as u64)) as *mut u64).write_unaligned(v23);
	v107 = (cx.fp as u64).wrapping_add(29496);
	(((v107 as u64)) as *mut u64).write_unaligned(v24);
	v109 = (cx.fp as u64).wrapping_add(29504);
	(((v109 as u64)) as *mut u64).write_unaligned(v25);
	v111 = (cx.fp as u64).wrapping_add(31744);
	core::ptr::copy((v93 as u64) as *const u8, (v111 as u64) as *mut u8, 72);
	v113 = (cx.fp as u64).wrapping_add(17152);
	core::ptr::copy((v111 as u64) as *const u8, (v113 as u64) as *mut u8, 72);
	v115 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v113 as u64) as *const u8, (v115 as u64) as *mut u8, 72);
	v117 = (cx.fp as u64).wrapping_add(29952);
	core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 72);
	v119 = (cx.fp as u64).wrapping_add(30024);
	v122 = (((v56 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v119 as u64)) as *mut u64).write_unaligned(v14.wrapping_add(((((v122 & ((!63u64)))) as u64))));
	v128 = (cx.fp as u64).wrapping_add(32768);
	core::ptr::copy((v117 as u64) as *const u8, (v128 as u64) as *mut u8, 80);
	v130 = (cx.fp as u64).wrapping_add(14592);
	core::ptr::copy((v128 as u64) as *const u8, (v130 as u64) as *mut u8, 80);
	core::ptr::copy((v130 as u64) as *const u8, (v92 as u64) as *mut u8, 80);
	if ((v56 == 0u32)) {
		return 4294967295;
	} else {
		(v137, v138, v139) = (v13, splat(v56 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v140 = any(&v137);
				if v140 {
					v184 = cgt_r(sub_r(v138, v139), splat(1u32 as u32));
					v185 = and_r(v137, v184);
					v186 = any(&v185);
					if v186 {
						v190 = R(core::array::from_fn(|r| vshlq_u32(add_r(v139, v138).0[r], vdupq_n_s32(-1))));
						v195 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v185, v190), 136);
						v196 = R(core::array::from_fn(|r| vshlq_u32(v195.0[r], vdupq_n_s32(-5))));
						v200 = cle_r(add_r(v196, mul_r(splat(2u32 as u32), v190)), v89);
						v201 = and_r(v185, v200);
						v202 = bic_r(v185, v200);
						v203 = bsl_r(v201, v190, v139);
						v204 = bsl_r(v202, v190, v138);
						(v137, v138, v139) = (v185, v204, v203);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v144 = add64(splat64(v14 as u64), mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v146 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v13, v139), 136);
				v147 = R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-5))));
				v149 = add_r(v147, mul_r(splat(2u32 as u32), v139));
				v151 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v13, v139), 136);
				v152 = sub_r(v89, v149);
				v153 = cge_r(v89, v149);
				v154 = clt_r(v89, splat(v58 as u32));
				v155 = and_r(v153, v154);
				v156 = mul_r(v152, splat(32u32 as u32));
				v160 = ceq_r(and_r(v155, clt_r(v156, v151)), R([vdupq_n_u32(0); 1]));
				v161 = bic_r(v13, v160);
				v164 = cle_r(add_r(v156, splat(32u32 as u32)), v151);
				v165 = bic_r(v161, v164);
				v170 = bsl_r(v161, bsl_r(v165, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v151, v156).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v172 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v13, v139), 136);
				v173 = v92.wrapping_add(64u64);
				v174 = (((v173 as u64)) as *const u64).read_unaligned();
				v176 = (((v174.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v178 = ceq_r(splat(v176 as u32), v172);
				v179 = and_r(v13, v178);
				v180 = any(&v179);
				if v180 {
					v207 = (((v92 as u64)) as *const u64).read_unaligned();
					v208 = (((v173 as u64)) as *const u64).read_unaligned();
					v210 = (((v208.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v212 = v207.wrapping_sub(((v210 as u64)));
					(v215, v216) = (v179, v212);
					break 'b20;
				} else {
					(v215, v216) = (v31, v45);
					break 'b20;
				}
			}
			'b23: {
				v217 = bic_r(v13, v215);
				if ((v176 == 0u32)) {
					v220 = bsl_w(v217, splat64(0u64 as u64), splat64(v216 as u64));
					v224 = v220;
					break 'b23;
				} else {
					v222 = any(&v217);
					if v222 {
						'b31: {
							v234 = (((v173 as u64)) as *const u64).read_unaligned();
							v236 = (((v234.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v238 = ceq_r(splat(v236 as u32), v172);
							v239 = and_r(v217, v238);
							v240 = any(&v239);
							if v240 {
								v244 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v245 = (((v173 as u64)) as *const u64).read_unaligned();
								v247 = (((v245.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v250 = bsl_w(v239, splat64(v244.wrapping_sub(((v247 as u64))) as u64), splat64(v216 as u64));
								v251 = orr_r(v215, v239);
								(v254, v255) = (v251, v250);
								break 'b31;
							} else {
								(v254, v255) = (v215, splat64(v216 as u64));
								break 'b31;
							}
						}
						v256 = bic_r(v217, v254);
						if ((v236 == 0u32)) {
							v259 = bsl_w(v256, splat64(0u64 as u64), v255);
							v224 = v259;
							break 'b23;
						} else {
							v261 = any(&v256);
							if v261 {
								'b38: {
									v263 = (((v173 as u64)) as *const u64).read_unaligned();
									v265 = (((v263.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v267 = ceq_r(splat(v265 as u32), v172);
									v268 = and_r(v256, v267);
									v269 = any(&v268);
									if v269 {
										v273 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v274 = (((v173 as u64)) as *const u64).read_unaligned();
										v276 = (((v274.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v279 = bsl_w(v268, splat64(v273.wrapping_sub(((v276 as u64))) as u64), v255);
										v280 = orr_r(v254, v268);
										(v283, v284) = (v280, v279);
										break 'b38;
									} else {
										(v283, v284) = (v254, v255);
										break 'b38;
									}
								}
								v285 = bic_r(v256, v283);
								if ((v265 == 0u32)) {
									v288 = bsl_w(v285, splat64(0u64 as u64), v284);
									v224 = v288;
									break 'b23;
								} else {
									v290 = any(&v285);
									if v290 {
										'b45: {
											v292 = (((v173 as u64)) as *const u64).read_unaligned();
											v294 = (((v292.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v296 = ceq_r(splat(v294 as u32), v172);
											v297 = and_r(v285, v296);
											v298 = any(&v297);
											if v298 {
												v302 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v303 = (((v173 as u64)) as *const u64).read_unaligned();
												v305 = (((v303.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v308 = bsl_w(v297, splat64(v302.wrapping_sub(((v305 as u64))) as u64), v284);
												v309 = orr_r(v283, v297);
												(v312, v313) = (v309, v308);
												break 'b45;
											} else {
												(v312, v313) = (v283, v284);
												break 'b45;
											}
										}
										v314 = bic_r(v285, v312);
										if ((v294 == 0u32)) {
											v317 = bsl_w(v314, splat64(0u64 as u64), v313);
											v224 = v317;
											break 'b23;
										} else {
											v319 = any(&v314);
											if v319 {
												'b52: {
													v321 = (((v173 as u64)) as *const u64).read_unaligned();
													v323 = (((v321.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v325 = ceq_r(splat(v323 as u32), v172);
													v326 = and_r(v314, v325);
													v327 = any(&v326);
													if v327 {
														v331 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v332 = (((v173 as u64)) as *const u64).read_unaligned();
														v334 = (((v332.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v337 = bsl_w(v326, splat64(v331.wrapping_sub(((v334 as u64))) as u64), v313);
														v338 = orr_r(v312, v326);
														(v341, v342) = (v338, v337);
														break 'b52;
													} else {
														(v341, v342) = (v312, v313);
														break 'b52;
													}
												}
												v343 = bic_r(v314, v341);
												if ((v323 == 0u32)) {
													v346 = bsl_w(v343, splat64(0u64 as u64), v342);
													v224 = v346;
													break 'b23;
												} else {
													v348 = any(&v343);
													if v348 {
														'b59: {
															v350 = (((v173 as u64)) as *const u64).read_unaligned();
															v352 = (((v350.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v354 = ceq_r(splat(v352 as u32), v172);
															v355 = and_r(v343, v354);
															v356 = any(&v355);
															if v356 {
																v360 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v361 = (((v173 as u64)) as *const u64).read_unaligned();
																v363 = (((v361.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v366 = bsl_w(v355, splat64(v360.wrapping_sub(((v363 as u64))) as u64), v342);
																v367 = orr_r(v341, v355);
																(v370, v371) = (v367, v366);
																break 'b59;
															} else {
																(v370, v371) = (v341, v342);
																break 'b59;
															}
														}
														v372 = bic_r(v343, v370);
														if ((v352 == 0u32)) {
															v375 = bsl_w(v372, splat64(0u64 as u64), v371);
															v224 = v375;
															break 'b23;
														} else {
															v377 = any(&v372);
															if v377 {
																'b66: {
																	v379 = (((v173 as u64)) as *const u64).read_unaligned();
																	v381 = (((v379.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v383 = ceq_r(splat(v381 as u32), v172);
																	v384 = and_r(v372, v383);
																	v385 = any(&v384);
																	if v385 {
																		v389 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v390 = (((v173 as u64)) as *const u64).read_unaligned();
																		v392 = (((v390.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v395 = bsl_w(v384, splat64(v389.wrapping_sub(((v392 as u64))) as u64), v371);
																		v396 = orr_r(v370, v384);
																		(v399, v400) = (v396, v395);
																		break 'b66;
																	} else {
																		(v399, v400) = (v370, v371);
																		break 'b66;
																	}
																}
																v401 = bic_r(v372, v399);
																if ((v381 == 0u32)) {
																	v404 = bsl_w(v401, splat64(0u64 as u64), v400);
																	v224 = v404;
																	break 'b23;
																} else {
																	v406 = any(&v401);
																	if v406 {
																		'b73: {
																			v408 = (((v173 as u64)) as *const u64).read_unaligned();
																			v410 = (((v408.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v412 = ceq_r(splat(v410 as u32), v172);
																			v413 = and_r(v401, v412);
																			v414 = any(&v413);
																			if v414 {
																				v418 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v419 = (((v173 as u64)) as *const u64).read_unaligned();
																				v421 = (((v419.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v424 = bsl_w(v413, splat64(v418.wrapping_sub(((v421 as u64))) as u64), v400);
																				v425 = orr_r(v399, v413);
																				(v428, v429) = (v425, v424);
																				break 'b73;
																			} else {
																				(v428, v429) = (v399, v400);
																				break 'b73;
																			}
																		}
																		v430 = bic_r(v401, v428);
																		if ((v410 == 0u32)) {
																			v433 = bsl_w(v430, splat64(0u64 as u64), v429);
																			v224 = v433;
																			break 'b23;
																		} else {
																			v435 = bsl_w(v430, splat64(0u64 as u64), v429);
																			v224 = v435;
																			break 'b23;
																		}
																	} else {
																		v224 = v400;
																		break 'b23;
																	}
																}
															} else {
																v224 = v371;
																break 'b23;
															}
														}
													} else {
														v224 = v342;
														break 'b23;
													}
												}
											} else {
												v224 = v313;
												break 'b23;
											}
										}
									} else {
										v224 = v284;
										break 'b23;
									}
								}
							} else {
								v224 = v255;
								break 'b23;
							}
						}
					} else {
						v224 = splat64(v216 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v225 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v13, v139), 136);
				v227 = add64(v224, cat_w(v225, R([vdupq_n_u32(0); 1])));
				v228 = v90.wrapping_mul(64u32);
				v230 = ceq_r(v91, splat(0u32 as u32));
				v231 = and_r(v13, v230);
				v232 = any(&v231);
				if v232 {
					{ let a = [(v33.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v231); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v13);
			(st.add(80) as *mut u32).write_unaligned(v56);
			(st.add(96) as *mut u64).write_unaligned(v92);
			(st.add(112) as *mut R<2>).write_unaligned(v144);
			(st.add(240) as *mut R<1>).write_unaligned(v149);
			(st.add(304) as *mut R<1>).write_unaligned(v154);
			(st.add(368) as *mut R<1>).write_unaligned(v156);
			(st.add(432) as *mut R<1>).write_unaligned(v170);
			(st.add(496) as *mut u64).write_unaligned(v173);
			(st.add(512) as *mut R<2>).write_unaligned(v227);
			(st.add(640) as *mut u32).write_unaligned(v228);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(441, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v56: u32;
	let mut v92: u64;
	let mut v144: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v170: R<1>;
	let mut v173: u64;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v443: u32;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v459: u64;
	let mut v460: u64;
	let mut v461: R<1>;
	let mut v462: u64;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: u64;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v474: R<1>;
	let mut v483: R<2>;
	let mut v487: R<2>;
	let mut v485: R<2>;
	let mut v475: u32;
	let mut v481: bool;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v690: u32;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v456: u32;
	let mut v528: R<2>;
	let mut v534: bool;
	let mut v536: u64;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: u64;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v546: u64;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: u64;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v605: R<1>;
	let mut v606: R<2>;
	let mut v558: R<2>;
	let mut v562: R<2>;
	let mut v560: R<2>;
	let mut v607: bool;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v568: R<2>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v612: u64;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v610: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v602: R<2>;
	let mut v628: R<1>;
	let mut v629: u64;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: u64;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v648: R<2>;
	let mut v646: R<2>;
	let mut v642: R<2>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<2>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v671: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<2>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v687: R<2>;
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v33 = (cx.tg as u64).wrapping_add(8192);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v56 = (st.add(80) as *const u32).read_unaligned();
	v92 = (st.add(96) as *const u64).read_unaligned();
	v144 = (st.add(112) as *const R<2>).read_unaligned();
	v149 = (st.add(240) as *const R<1>).read_unaligned();
	v154 = (st.add(304) as *const R<1>).read_unaligned();
	v156 = (st.add(368) as *const R<1>).read_unaligned();
	v170 = (st.add(432) as *const R<1>).read_unaligned();
	v173 = (st.add(496) as *const u64).read_unaligned();
	v227 = (st.add(512) as *const R<2>).read_unaligned();
	v228 = (st.add(640) as *const u32).read_unaligned();
	v443 = 0u32;
	'l1: loop {
		'b6: {
			v444 = add_r(v156, splat(v443 as u32));
			v447 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((v443 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v450 = and_r(v447, cgt_r(v444, splat(0u32 as u32)));
			v451 = and_r(v13, v450);
			v452 = any(&v451);
			if v452 {
				'b7: {
					v459 = v92.wrapping_add(72u64);
					v460 = (((v459 as u64)) as *const u64).read_unaligned();
					v461 = sub_r(v444, splat(1u32 as u32));
					v462 = (l64(v227)[first(&v451) & 15] as u64);
					v464 = eq64(v227, splat64(v462 as u64));
					v465 = bic_r(v451, v464);
					v466 = (l64(v144)[first(&v451) & 15] as u64);
					v468 = eq64(v144, splat64(v466 as u64));
					v469 = bic_r(v451, v468);
					v470 = orr_r(v465, v469);
					v471 = any(&v470);
					if v471 {
						v483 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v451, v227, v144, v460, 0u32, v461);
						v487 = v483;
						break 'b7;
					} else {
						v485 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v451, v462, v466, v460, 0u32, v461);
						v487 = v485;
						break 'b7;
					}
				}
				v488 = lo::<1, 2>(v487);
				v491 = ceq_r(and_r(v488, splat(1u32 as u32)), splat(0u32 as u32));
				v492 = bic_r(v451, v491);
				v495 = cne_r(and_r(v488, splat(2u32 as u32)), splat(0u32 as u32));
				v496 = bic_r(v492, v495);
				v498 = sub_r(v444, R(core::array::from_fn(|r| vshlq_u32(v488.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v502 = bsl_r(v451, bsl_r(v492, bsl_r(v496, orr_r(splat(2147483648u32 as u32), v498), v498), v461), splat(4294967295u32 as u32));
				v504 = cne_r(and_r(v502, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v505 = v504;
				v506 = and_r(v451, v505);
				v508 = and_r(v502, splat(((!2147483648u32)) as u32));
				v513 = and_r(v504, clt_r(add_r(v149, R(core::array::from_fn(|r| vshlq_u32(v508.0[r], vdupq_n_s32(-5))))), splat(v228 as u32)));
				v514 = and_r(v451, v513);
				v515 = any(&v514);
				if v515 {
					'b19: {
						v518 = { let b = bits(&v514); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v520 = clt_r(v518, splat(256u32 as u32));
						v521 = and_r(v514, v520);
						v522 = bic_r(v514, v520);
						v523 = any(&v521);
						if v523 {
							v528 = add64(splat64(v33 as u64), mul64(cat_w(v518, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v518); stj_u32(v521, add_r(mul_r(v91, splat(32u32 as u32)), splat(v443 as u32)), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v534 = any(&v522);
					if v534 {
						'b26: {
							v536 = (((v459 as u64)) as *const u64).read_unaligned();
							v538 = ceq_r(v508, splat(0u32 as u32));
							v539 = and_r(v522, v538);
							v540 = (4294967295u32 as u64);
							v541 = bic_r(v522, v539);
							v542 = any(&v541);
							if v542 {
								'b27: {
									v545 = sub_r(v508, splat(1u32 as u32));
									v546 = (l64(v227)[first(&v541) & 15] as u64);
									v548 = eq64(v227, splat64(v546 as u64));
									v549 = bic_r(v541, v548);
									v550 = (l64(v144)[first(&v541) & 15] as u64);
									v552 = eq64(v144, splat64(v550 as u64));
									v553 = bic_r(v541, v552);
									v554 = orr_r(v549, v553);
									v555 = any(&v554);
									if v555 {
										v558 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v541, v227, v144, v536, 0u32, v545);
										v562 = v558;
										break 'b27;
									} else {
										v560 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v541, v546, v550, v536, 0u32, v545);
										v562 = v560;
										break 'b27;
									}
								}
								v565 = eq64(and_r(v562, splat64(1u64 as u64)), splat64(0u64 as u64));
								v566 = and_r(v541, v565);
								v568 = bsl_w(v566, cat_w(v545, R([vdupq_n_u32(0); 1])), splat64(v540 as u64));
								v569 = orr_r(v539, v566);
								v570 = bic_r(v541, v569);
								v571 = any(&v570);
								if v571 {
									v574 = lo::<1, 2>(shr64(v562, (2u64 as u32) % 64));
									v577 = cge_r(sub_r(v574, splat(1u32 as u32)), v508);
									v578 = and_r(v570, v577);
									v579 = bsl_w(v578, splat64(v540 as u64), v568);
									v580 = orr_r(v569, v578);
									v581 = bic_r(v570, v580);
									v582 = any(&v581);
									if v582 {
										v585 = sub_r(v508, v574);
										v588 = ne64(and_r(v562, splat64(2u64 as u64)), splat64(0u64 as u64));
										v589 = and_r(v581, v588);
										v590 = cat_w(v585, R([vdupq_n_u32(0); 1]));
										v591 = bsl_w(v589, v590, v579);
										v592 = orr_r(v580, v589);
										v593 = bic_r(v581, v592);
										v595 = ceq_r(v585, splat(0u32 as u32));
										v596 = and_r(v593, v595);
										v597 = bsl_w(v596, splat64(v540 as u64), v591);
										v598 = orr_r(v592, v596);
										v599 = bic_r(v593, v598);
										v602 = bsl_w(v599, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v590), v597);
										(v605, v606) = (v522, v602);
										break 'b26;
									} else {
										(v605, v606) = (v522, v579);
										break 'b26;
									}
								} else {
									(v605, v606) = (v522, v568);
									break 'b26;
								}
							} else {
								(v605, v606) = (v522, splat64(v540 as u64));
								break 'b26;
							}
						}
						'l26: loop {
							'b34: {
								v607 = any(&v605);
								if v607 {
									v612 = 1u64.wrapping_shl(32u64 as u32);
									v615 = ne64(and_r(v606, splat64(v612 as u64)), splat64(0u64 as u64));
									v616 = and_r(v605, v615);
									v617 = any(&v616);
									if v617 {
										'b41: {
											v620 = lo::<1, 2>(v606);
											v622 = ceq_r(v620, splat(0u32 as u32));
											v623 = and_r(v616, v622);
											v624 = bic_r(v616, v623);
											v625 = any(&v624);
											if v625 {
												'b42: {
													v628 = sub_r(v620, splat(1u32 as u32));
													v629 = (l64(v227)[first(&v624) & 15] as u64);
													v631 = eq64(v227, splat64(v629 as u64));
													v632 = bic_r(v624, v631);
													v633 = (l64(v144)[first(&v624) & 15] as u64);
													v635 = eq64(v144, splat64(v633 as u64));
													v636 = bic_r(v624, v635);
													v637 = orr_r(v632, v636);
													v638 = any(&v637);
													if v638 {
														v644 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v624, v227, v144, v536, 0u32, v628);
														v648 = v644;
														break 'b42;
													} else {
														v646 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v624, v629, v633, v536, 0u32, v628);
														v648 = v646;
														break 'b42;
													}
												}
												v651 = eq64(and_r(v648, splat64(1u64 as u64)), splat64(0u64 as u64));
												v652 = and_r(v624, v651);
												v654 = bsl_w(v652, cat_w(v628, R([vdupq_n_u32(0); 1])), splat64(v540 as u64));
												v655 = orr_r(v623, v652);
												v656 = bic_r(v624, v655);
												v657 = any(&v656);
												if v657 {
													v660 = lo::<1, 2>(shr64(v648, (2u64 as u32) % 64));
													v663 = cge_r(sub_r(v660, splat(1u32 as u32)), v620);
													v664 = and_r(v656, v663);
													v665 = bsl_w(v664, splat64(v540 as u64), v654);
													v666 = orr_r(v655, v664);
													v667 = bic_r(v656, v666);
													v668 = any(&v667);
													if v668 {
														v671 = sub_r(v620, v660);
														v674 = ne64(and_r(v648, splat64(2u64 as u64)), splat64(0u64 as u64));
														v675 = and_r(v667, v674);
														v676 = cat_w(v671, R([vdupq_n_u32(0); 1]));
														v677 = bsl_w(v675, v676, v665);
														v678 = orr_r(v666, v675);
														v679 = bic_r(v667, v678);
														v681 = ceq_r(v671, splat(0u32 as u32));
														v682 = and_r(v679, v681);
														v683 = bsl_w(v682, splat64(v540 as u64), v677);
														v684 = orr_r(v678, v682);
														v685 = bic_r(v679, v684);
														v687 = bsl_w(v685, orr_r(splat64(v612 as u64), v676), v683);
														v641 = v687;
														break 'b41;
													} else {
														v641 = v665;
														break 'b41;
													}
												} else {
													v641 = v654;
													break 'b41;
												}
											} else {
												v641 = splat64(v540 as u64);
												break 'b41;
											}
										}
										v642 = bsl_w(v616, v641, v606);
										(v605, v606) = (v616, v642);
										continue 'l26;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v610 = bsl_r(v522, (lo::<1, 2>(v606)), v502);
							v474 = v610;
							break 'b6;
						}
					} else {
						v474 = v502;
						break 'b6;
					}
				} else {
					v474 = v502;
					break 'b6;
				}
			} else {
				v474 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		'b14: {
			v475 = v443.wrapping_mul(64u32);
			stj_u32(v13, v474, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v475 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v481 = any(&v13);
			if v481 {
				v690 = v443.wrapping_add(1u32);
				if v481 {
					if ((v690 < 32u32)) {
						v443 = v690;
						continue 'l1;
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(80) as *mut u32).write_unaligned(v56);
		(st.add(96) as *mut u64).write_unaligned(v92);
		(st.add(240) as *mut R<1>).write_unaligned(v149);
		(st.add(304) as *mut R<1>).write_unaligned(v154);
		(st.add(496) as *mut u64).write_unaligned(v173);
		(st.add(640) as *mut u32).write_unaligned(v228);
		(st.add(656) as *mut bool).write_unaligned(v481);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(454, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v56: u32;
	let mut v92: u64;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v173: u64;
	let mut v228: u32;
	let mut v481: bool;
	let mut v33: u64;
	let mut v91: R<1>;
	let mut v14: u64;
	let mut v32: u64;
	let mut v31: R<1>;
	let mut v45: u64;
	let mut v456: u32;
	let mut v700: u32;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v1156: u32;
	let mut v725: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v754: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v729: R<2>;
	let mut v732: R<1>;
	let mut v735: R<2>;
	let mut v737: R<1>;
	let mut v738: u64;
	let mut v740: u32;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v771: u64;
	let mut v772: u64;
	let mut v774: u32;
	let mut v776: u64;
	let mut v779: R<1>;
	let mut v780: u64;
	let mut v781: R<1>;
	let mut v784: R<2>;
	let mut v788: R<2>;
	let mut v786: bool;
	let mut v789: R<1>;
	let mut v791: R<2>;
	let mut v793: u64;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: u64;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v804: u64;
	let mut v806: u32;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v1007: R<1>;
	let mut v1008: u64;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: u64;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: bool;
	let mut v1067: R<1>;
	let mut v1068: R<2>;
	let mut v814: u64;
	let mut v815: u64;
	let mut v817: u32;
	let mut v820: R<2>;
	let mut v821: R<1>;
	let mut v824: R<1>;
	let mut v825: R<2>;
	let mut v1020: R<2>;
	let mut v1024: R<2>;
	let mut v1022: R<2>;
	let mut v1069: bool;
	let mut v826: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1030: R<2>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1074: u64;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: bool;
	let mut v829: R<2>;
	let mut v831: bool;
	let mut v1036: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<2>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1082: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: bool;
	let mut v833: u64;
	let mut v835: u32;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: bool;
	let mut v1047: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<2>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1064: R<2>;
	let mut v1090: R<1>;
	let mut v1091: u64;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: u64;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v1103: R<2>;
	let mut v1153: R<1>;
	let mut v843: u64;
	let mut v844: u64;
	let mut v846: u32;
	let mut v849: R<2>;
	let mut v850: R<1>;
	let mut v853: R<1>;
	let mut v854: R<2>;
	let mut v1106: R<2>;
	let mut v1110: R<2>;
	let mut v1108: R<2>;
	let mut v1104: R<2>;
	let mut v855: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1116: R<2>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: bool;
	let mut v858: R<2>;
	let mut v860: bool;
	let mut v1122: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<2>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: bool;
	let mut v862: u64;
	let mut v864: u32;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v1133: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<2>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1149: R<2>;
	let mut v872: u64;
	let mut v873: u64;
	let mut v875: u32;
	let mut v878: R<2>;
	let mut v879: R<1>;
	let mut v882: R<1>;
	let mut v883: R<2>;
	let mut v884: R<1>;
	let mut v887: R<2>;
	let mut v889: bool;
	let mut v891: u64;
	let mut v893: u32;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v901: u64;
	let mut v902: u64;
	let mut v904: u32;
	let mut v907: R<2>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v912: R<2>;
	let mut v913: R<1>;
	let mut v916: R<2>;
	let mut v918: bool;
	let mut v920: u64;
	let mut v922: u32;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v930: u64;
	let mut v931: u64;
	let mut v933: u32;
	let mut v936: R<2>;
	let mut v937: R<1>;
	let mut v940: R<1>;
	let mut v941: R<2>;
	let mut v942: R<1>;
	let mut v945: R<2>;
	let mut v947: bool;
	let mut v949: u64;
	let mut v951: u32;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: bool;
	let mut v959: u64;
	let mut v960: u64;
	let mut v962: u32;
	let mut v965: R<2>;
	let mut v966: R<1>;
	let mut v969: R<1>;
	let mut v970: R<2>;
	let mut v971: R<1>;
	let mut v974: R<2>;
	let mut v976: bool;
	let mut v978: u64;
	let mut v980: u32;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: bool;
	let mut v988: u64;
	let mut v989: u64;
	let mut v991: u32;
	let mut v994: R<2>;
	let mut v995: R<1>;
	let mut v998: R<1>;
	let mut v999: R<2>;
	let mut v1000: R<1>;
	let mut v1003: R<2>;
	let mut v1005: R<2>;
	v33 = (cx.tg as u64).wrapping_add(8192);
	v91 = iota(cx.lid0);
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v32 = (cx.tg as u64).wrapping_add(0);
	v31 = R([vdupq_n_u32(0); 1]);
	v45 = 0u64;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v56 = (st.add(80) as *const u32).read_unaligned();
	v92 = (st.add(96) as *const u64).read_unaligned();
	v149 = (st.add(240) as *const R<1>).read_unaligned();
	v154 = (st.add(304) as *const R<1>).read_unaligned();
	v173 = (st.add(496) as *const u64).read_unaligned();
	v228 = (st.add(640) as *const u32).read_unaligned();
	v481 = (st.add(656) as *const bool).read_unaligned();
	'b3: {
		v456 = (if true { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v456 < 256u32)) {
			v700 = v456;
			break 'b3;
		} else {
			v700 = 256u32;
			break 'b3;
		}
	}
	(v702, v703) = (v13, v91);
	'l4: loop {
		'b9: {
			v704 = any(&v702);
			if v704 {
				v709 = clt_r(v703, splat(v700 as u32));
				v710 = and_r(v702, v709);
				v711 = any(&v710);
				if v711 {
					v717 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v710, v703), 4);
					v718 = R(core::array::from_fn(|r| vshlq_u32(v717.0[r], vdupq_n_s32(-5))));
					v719 = add_r(splat(v228 as u32), v718);
					(v722, v723, v724) = (v710, splat(v56 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v725 = any(&v722);
							if v725 {
								v748 = cgt_r(sub_r(v723, v724), splat(1u32 as u32));
								v749 = and_r(v722, v748);
								v750 = any(&v749);
								if v750 {
									v754 = R(core::array::from_fn(|r| vshlq_u32(add_r(v724, v723).0[r], vdupq_n_s32(-1))));
									v759 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v749, v754), 136);
									v760 = R(core::array::from_fn(|r| vshlq_u32(v759.0[r], vdupq_n_s32(-5))));
									v764 = cle_r(add_r(v760, mul_r(splat(2u32 as u32), v754)), v719);
									v765 = and_r(v749, v764);
									v766 = bic_r(v749, v764);
									v767 = bsl_r(v765, v754, v724);
									v768 = bsl_r(v766, v754, v723);
									(v722, v723, v724) = (v749, v768, v767);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v729 = add64(splat64(v14 as u64), mul64(cat_w(v724, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v732 = add_r(mul_r(and_r(v717, splat(31)), splat(64u32 as u32)), v718);
							v735 = add64(splat64(v32 as u64), mul64(cat_w(v732, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v737 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v710, v724), 136);
							v738 = (((v173 as u64)) as *const u64).read_unaligned();
							v740 = (((v738.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v742 = ceq_r(splat(v740 as u32), v737);
							v743 = and_r(v710, v742);
							v744 = any(&v743);
							if v744 {
								v771 = (((v92 as u64)) as *const u64).read_unaligned();
								v772 = (((v173 as u64)) as *const u64).read_unaligned();
								v774 = (((v772.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v776 = v771.wrapping_sub(((v774 as u64)));
								(v779, v780) = (v743, v776);
								break 'b18;
							} else {
								(v779, v780) = (v31, v45);
								break 'b18;
							}
						}
						'b21: {
							v781 = bic_r(v710, v779);
							if ((v740 == 0u32)) {
								v784 = bsl_w(v781, splat64(0u64 as u64), splat64(v780 as u64));
								v788 = v784;
								break 'b21;
							} else {
								v786 = any(&v781);
								if v786 {
									'b31: {
										v804 = (((v173 as u64)) as *const u64).read_unaligned();
										v806 = (((v804.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v808 = ceq_r(splat(v806 as u32), v737);
										v809 = and_r(v781, v808);
										v810 = any(&v809);
										if v810 {
											v814 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v815 = (((v173 as u64)) as *const u64).read_unaligned();
											v817 = (((v815.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v820 = bsl_w(v809, splat64(v814.wrapping_sub(((v817 as u64))) as u64), splat64(v780 as u64));
											v821 = orr_r(v779, v809);
											(v824, v825) = (v821, v820);
											break 'b31;
										} else {
											(v824, v825) = (v779, splat64(v780 as u64));
											break 'b31;
										}
									}
									v826 = bic_r(v781, v824);
									if ((v806 == 0u32)) {
										v829 = bsl_w(v826, splat64(0u64 as u64), v825);
										v788 = v829;
										break 'b21;
									} else {
										v831 = any(&v826);
										if v831 {
											'b55: {
												v833 = (((v173 as u64)) as *const u64).read_unaligned();
												v835 = (((v833.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v837 = ceq_r(splat(v835 as u32), v737);
												v838 = and_r(v826, v837);
												v839 = any(&v838);
												if v839 {
													v843 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v844 = (((v173 as u64)) as *const u64).read_unaligned();
													v846 = (((v844.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v849 = bsl_w(v838, splat64(v843.wrapping_sub(((v846 as u64))) as u64), v825);
													v850 = orr_r(v824, v838);
													(v853, v854) = (v850, v849);
													break 'b55;
												} else {
													(v853, v854) = (v824, v825);
													break 'b55;
												}
											}
											v855 = bic_r(v826, v853);
											if ((v835 == 0u32)) {
												v858 = bsl_w(v855, splat64(0u64 as u64), v854);
												v788 = v858;
												break 'b21;
											} else {
												v860 = any(&v855);
												if v860 {
													'b67: {
														v862 = (((v173 as u64)) as *const u64).read_unaligned();
														v864 = (((v862.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v866 = ceq_r(splat(v864 as u32), v737);
														v867 = and_r(v855, v866);
														v868 = any(&v867);
														if v868 {
															v872 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v873 = (((v173 as u64)) as *const u64).read_unaligned();
															v875 = (((v873.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v878 = bsl_w(v867, splat64(v872.wrapping_sub(((v875 as u64))) as u64), v854);
															v879 = orr_r(v853, v867);
															(v882, v883) = (v879, v878);
															break 'b67;
														} else {
															(v882, v883) = (v853, v854);
															break 'b67;
														}
													}
													v884 = bic_r(v855, v882);
													if ((v864 == 0u32)) {
														v887 = bsl_w(v884, splat64(0u64 as u64), v883);
														v788 = v887;
														break 'b21;
													} else {
														v889 = any(&v884);
														if v889 {
															'b74: {
																v891 = (((v173 as u64)) as *const u64).read_unaligned();
																v893 = (((v891.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v895 = ceq_r(splat(v893 as u32), v737);
																v896 = and_r(v884, v895);
																v897 = any(&v896);
																if v897 {
																	v901 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v902 = (((v173 as u64)) as *const u64).read_unaligned();
																	v904 = (((v902.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v907 = bsl_w(v896, splat64(v901.wrapping_sub(((v904 as u64))) as u64), v883);
																	v908 = orr_r(v882, v896);
																	(v911, v912) = (v908, v907);
																	break 'b74;
																} else {
																	(v911, v912) = (v882, v883);
																	break 'b74;
																}
															}
															v913 = bic_r(v884, v911);
															if ((v893 == 0u32)) {
																v916 = bsl_w(v913, splat64(0u64 as u64), v912);
																v788 = v916;
																break 'b21;
															} else {
																v918 = any(&v913);
																if v918 {
																	'b81: {
																		v920 = (((v173 as u64)) as *const u64).read_unaligned();
																		v922 = (((v920.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v924 = ceq_r(splat(v922 as u32), v737);
																		v925 = and_r(v913, v924);
																		v926 = any(&v925);
																		if v926 {
																			v930 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v931 = (((v173 as u64)) as *const u64).read_unaligned();
																			v933 = (((v931.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v936 = bsl_w(v925, splat64(v930.wrapping_sub(((v933 as u64))) as u64), v912);
																			v937 = orr_r(v911, v925);
																			(v940, v941) = (v937, v936);
																			break 'b81;
																		} else {
																			(v940, v941) = (v911, v912);
																			break 'b81;
																		}
																	}
																	v942 = bic_r(v913, v940);
																	if ((v922 == 0u32)) {
																		v945 = bsl_w(v942, splat64(0u64 as u64), v941);
																		v788 = v945;
																		break 'b21;
																	} else {
																		v947 = any(&v942);
																		if v947 {
																			'b88: {
																				v949 = (((v173 as u64)) as *const u64).read_unaligned();
																				v951 = (((v949.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v953 = ceq_r(splat(v951 as u32), v737);
																				v954 = and_r(v942, v953);
																				v955 = any(&v954);
																				if v955 {
																					v959 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v960 = (((v173 as u64)) as *const u64).read_unaligned();
																					v962 = (((v960.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v965 = bsl_w(v954, splat64(v959.wrapping_sub(((v962 as u64))) as u64), v941);
																					v966 = orr_r(v940, v954);
																					(v969, v970) = (v966, v965);
																					break 'b88;
																				} else {
																					(v969, v970) = (v940, v941);
																					break 'b88;
																				}
																			}
																			v971 = bic_r(v942, v969);
																			if ((v951 == 0u32)) {
																				v974 = bsl_w(v971, splat64(0u64 as u64), v970);
																				v788 = v974;
																				break 'b21;
																			} else {
																				v976 = any(&v971);
																				if v976 {
																					'b95: {
																						v978 = (((v173 as u64)) as *const u64).read_unaligned();
																						v980 = (((v978.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v982 = ceq_r(splat(v980 as u32), v737);
																						v983 = and_r(v971, v982);
																						v984 = any(&v983);
																						if v984 {
																							v988 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v989 = (((v173 as u64)) as *const u64).read_unaligned();
																							v991 = (((v989.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v994 = bsl_w(v983, splat64(v988.wrapping_sub(((v991 as u64))) as u64), v970);
																							v995 = orr_r(v969, v983);
																							(v998, v999) = (v995, v994);
																							break 'b95;
																						} else {
																							(v998, v999) = (v969, v970);
																							break 'b95;
																						}
																					}
																					v1000 = bic_r(v971, v998);
																					if ((v980 == 0u32)) {
																						v1003 = bsl_w(v1000, splat64(0u64 as u64), v999);
																						v788 = v1003;
																						break 'b21;
																					} else {
																						v1005 = bsl_w(v1000, splat64(0u64 as u64), v999);
																						v788 = v1005;
																						break 'b21;
																					}
																				} else {
																					v788 = v970;
																					break 'b21;
																				}
																			}
																		} else {
																			v788 = v941;
																			break 'b21;
																		}
																	}
																} else {
																	v788 = v912;
																	break 'b21;
																}
															}
														} else {
															v788 = v883;
															break 'b21;
														}
													}
												} else {
													v788 = v854;
													break 'b21;
												}
											}
										} else {
											v788 = v825;
											break 'b21;
										}
									}
								} else {
									v788 = splat64(v780 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v789 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v710, v724), 136);
							v791 = add64(v788, cat_w(v789, R([vdupq_n_u32(0); 1])));
							v793 = (((v92.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v794 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v710, v732), 4);
							v796 = and_r(v794, splat(((!2147483648u32)) as u32));
							v798 = ceq_r(v796, splat(0u32 as u32));
							v799 = and_r(v710, v798);
							v800 = (4294967295u32 as u64);
							v801 = bic_r(v710, v799);
							v802 = any(&v801);
							if v802 {
								'b32: {
									v1007 = sub_r(v796, splat(1u32 as u32));
									v1008 = (l64(v791)[first(&v801) & 15] as u64);
									v1010 = eq64(v791, splat64(v1008 as u64));
									v1011 = bic_r(v801, v1010);
									v1012 = (l64(v729)[first(&v801) & 15] as u64);
									v1014 = eq64(v729, splat64(v1012 as u64));
									v1015 = bic_r(v801, v1014);
									v1016 = orr_r(v1011, v1015);
									v1017 = any(&v1016);
									if v1017 {
										v1020 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v801, v791, v729, v793, 0u32, v1007);
										v1024 = v1020;
										break 'b32;
									} else {
										v1022 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v801, v1008, v1012, v793, 0u32, v1007);
										v1024 = v1022;
										break 'b32;
									}
								}
								v1027 = eq64(and_r(v1024, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1028 = and_r(v801, v1027);
								v1030 = bsl_w(v1028, cat_w(v1007, R([vdupq_n_u32(0); 1])), splat64(v800 as u64));
								v1031 = orr_r(v799, v1028);
								v1032 = bic_r(v801, v1031);
								v1033 = any(&v1032);
								if v1033 {
									v1036 = lo::<1, 2>(shr64(v1024, (2u64 as u32) % 64));
									v1039 = cge_r(sub_r(v1036, splat(1u32 as u32)), v796);
									v1040 = and_r(v1032, v1039);
									v1041 = bsl_w(v1040, splat64(v800 as u64), v1030);
									v1042 = orr_r(v1031, v1040);
									v1043 = bic_r(v1032, v1042);
									v1044 = any(&v1043);
									if v1044 {
										v1047 = sub_r(v796, v1036);
										v1050 = ne64(and_r(v1024, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1051 = and_r(v1043, v1050);
										v1052 = cat_w(v1047, R([vdupq_n_u32(0); 1]));
										v1053 = bsl_w(v1051, v1052, v1041);
										v1054 = orr_r(v1042, v1051);
										v1055 = bic_r(v1043, v1054);
										v1057 = ceq_r(v1047, splat(0u32 as u32));
										v1058 = and_r(v1055, v1057);
										v1059 = bsl_w(v1058, splat64(v800 as u64), v1053);
										v1060 = orr_r(v1054, v1058);
										v1061 = bic_r(v1055, v1060);
										v1064 = bsl_w(v1061, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1052), v1059);
										(v1067, v1068) = (v710, v1064);
										break 'b30;
									} else {
										(v1067, v1068) = (v710, v1041);
										break 'b30;
									}
								} else {
									(v1067, v1068) = (v710, v1030);
									break 'b30;
								}
							} else {
								(v1067, v1068) = (v710, splat64(v800 as u64));
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1069 = any(&v1067);
								if v1069 {
									v1074 = 1u64.wrapping_shl(32u64 as u32);
									v1077 = ne64(and_r(v1068, splat64(v1074 as u64)), splat64(0u64 as u64));
									v1078 = and_r(v1067, v1077);
									v1079 = any(&v1078);
									if v1079 {
										'b54: {
											v1082 = lo::<1, 2>(v1068);
											v1084 = ceq_r(v1082, splat(0u32 as u32));
											v1085 = and_r(v1078, v1084);
											v1086 = bic_r(v1078, v1085);
											v1087 = any(&v1086);
											if v1087 {
												'b56: {
													v1090 = sub_r(v1082, splat(1u32 as u32));
													v1091 = (l64(v791)[first(&v1086) & 15] as u64);
													v1093 = eq64(v791, splat64(v1091 as u64));
													v1094 = bic_r(v1086, v1093);
													v1095 = (l64(v729)[first(&v1086) & 15] as u64);
													v1097 = eq64(v729, splat64(v1095 as u64));
													v1098 = bic_r(v1086, v1097);
													v1099 = orr_r(v1094, v1098);
													v1100 = any(&v1099);
													if v1100 {
														v1106 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1086, v791, v729, v793, 0u32, v1090);
														v1110 = v1106;
														break 'b56;
													} else {
														v1108 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1086, v1091, v1095, v793, 0u32, v1090);
														v1110 = v1108;
														break 'b56;
													}
												}
												v1113 = eq64(and_r(v1110, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1114 = and_r(v1086, v1113);
												v1116 = bsl_w(v1114, cat_w(v1090, R([vdupq_n_u32(0); 1])), splat64(v800 as u64));
												v1117 = orr_r(v1085, v1114);
												v1118 = bic_r(v1086, v1117);
												v1119 = any(&v1118);
												if v1119 {
													v1122 = lo::<1, 2>(shr64(v1110, (2u64 as u32) % 64));
													v1125 = cge_r(sub_r(v1122, splat(1u32 as u32)), v1082);
													v1126 = and_r(v1118, v1125);
													v1127 = bsl_w(v1126, splat64(v800 as u64), v1116);
													v1128 = orr_r(v1117, v1126);
													v1129 = bic_r(v1118, v1128);
													v1130 = any(&v1129);
													if v1130 {
														v1133 = sub_r(v1082, v1122);
														v1136 = ne64(and_r(v1110, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1137 = and_r(v1129, v1136);
														v1138 = cat_w(v1133, R([vdupq_n_u32(0); 1]));
														v1139 = bsl_w(v1137, v1138, v1127);
														v1140 = orr_r(v1128, v1137);
														v1141 = bic_r(v1129, v1140);
														v1143 = ceq_r(v1133, splat(0u32 as u32));
														v1144 = and_r(v1141, v1143);
														v1145 = bsl_w(v1144, splat64(v800 as u64), v1139);
														v1146 = orr_r(v1140, v1144);
														v1147 = bic_r(v1141, v1146);
														v1149 = bsl_w(v1147, orr_r(splat64(v1074 as u64), v1138), v1145);
														v1103 = v1149;
														break 'b54;
													} else {
														v1103 = v1127;
														break 'b54;
													}
												} else {
													v1103 = v1116;
													break 'b54;
												}
											} else {
												v1103 = splat64(v800 as u64);
												break 'b54;
											}
										}
										v1104 = bsl_w(v1078, v1103, v1068);
										(v1067, v1068) = (v1078, v1104);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							{ let i = words1(v732); stj_u32(v710, (lo::<1, 2>(v1068)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v711 {
								v1153 = bsl_r(v710, add_r(v703, splat(64u32 as u32)), v703);
								(v702, v703) = (v710, v1153);
								continue 'l4;
							} else {
								break 'b9;
							}
						}
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(240) as *mut R<1>).write_unaligned(v149);
		(st.add(304) as *mut R<1>).write_unaligned(v154);
		(st.add(640) as *mut u32).write_unaligned(v228);
		(st.add(656) as *mut bool).write_unaligned(v481);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(706, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v228: u32;
	let mut v481: bool;
	let mut v1156: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v149 = (st.add(240) as *const R<1>).read_unaligned();
	v154 = (st.add(304) as *const R<1>).read_unaligned();
	v228 = (st.add(640) as *const u32).read_unaligned();
	v481 = (st.add(656) as *const bool).read_unaligned();
	v1156 = 0u32;
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(240) as *mut R<1>).write_unaligned(v149);
	(st.add(304) as *mut R<1>).write_unaligned(v154);
	(st.add(640) as *mut u32).write_unaligned(v228);
	(st.add(656) as *mut bool).write_unaligned(v481);
	(st.add(672) as *mut u32).write_unaligned(v1156);
	return 4;
}

/// `label_parents`'s region 4 (Join(219)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v228: u32;
	let mut v481: bool;
	let mut v1156: u32;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v1163: u32;
	let mut v1164: u32;
	let mut v1165: R<1>;
	let mut v1168: R<2>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: bool;
	let mut v1184: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: bool;
	let mut v1197: R<1>;
	let mut v1199: R<1>;
	let mut v1203: R<1>;
	let mut v1207: u32;
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v149 = (st.add(240) as *const R<1>).read_unaligned();
	v154 = (st.add(304) as *const R<1>).read_unaligned();
	v228 = (st.add(640) as *const u32).read_unaligned();
	v481 = (st.add(656) as *const bool).read_unaligned();
	v1156 = (st.add(672) as *const u32).read_unaligned();
	'b4: {
		if v481 {
			v1163 = 0u32;
			'l3: loop {
				'b11: {
					v1164 = v1163.wrapping_mul(64u32);
					v1165 = add_r(splat(v1164 as u32), v91);
					v1168 = add64(splat64(v32 as u64), mul64(cat_w(v1165, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1169 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v13, v1165), 4);
					v1170 = ceq_r(v1169, splat(4294967295u32 as u32));
					v1174 = orr_r(v1170, ceq_r(and_r(v1169, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1175 = and_r(v13, v1174);
					v1176 = bic_r(v13, v1175);
					v1177 = any(&v1176);
					if v1177 {
						v1184 = and_r(v1169, splat(((!2147483648u32)) as u32));
						v1186 = add_r(v149, R(core::array::from_fn(|r| vshlq_u32(v1184.0[r], vdupq_n_s32(-5)))));
						v1187 = cge_r(v1186, splat(v228 as u32));
						v1191 = and_r(v1187, clt_r(v1186, splat(v228.wrapping_add(64u32) as u32)));
						v1192 = and_r(v1176, v1191);
						v1193 = any(&v1192);
						if v1193 {
							v1197 = mul_r(and_r(v1184, splat(31)), splat(64u32 as u32));
							v1199 = add_r(v1197, sub_r(v1186, splat(v228 as u32)));
							v1203 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1192, v1199), 4);
							stj_u32(v1192, v1203, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v1164 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v481 {
					v1207 = v1163.wrapping_add(1u32);
					if v481 {
						if ((v1207 < 32u32)) {
							v1163 = v1207;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	if v481 {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(240) as *mut R<1>).write_unaligned(v149);
		(st.add(304) as *mut R<1>).write_unaligned(v154);
		(st.add(640) as *mut u32).write_unaligned(v228);
		(st.add(656) as *mut bool).write_unaligned(v481);
		(st.add(672) as *mut u32).write_unaligned(v1156);
		return 6;
	} else {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(240) as *mut R<1>).write_unaligned(v149);
		(st.add(304) as *mut R<1>).write_unaligned(v154);
		(st.add(640) as *mut u32).write_unaligned(v228);
		(st.add(656) as *mut bool).write_unaligned(v481);
		(st.add(672) as *mut u32).write_unaligned(v1156);
		return 5;
	}
}

/// `label_parents`'s region 5 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v228: u32;
	let mut v481: bool;
	let mut v1156: u32;
	let mut v89: R<1>;
	let mut v15: u64;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v1218: u32;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: bool;
	let mut v1228: u32;
	let mut v1230: R<1>;
	let mut v1233: R<2>;
	let mut v1234: u32;
	let mut v1235: R<1>;
	let mut v1239: R<1>;
	let mut v1244: u32;
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v149 = (st.add(240) as *const R<1>).read_unaligned();
	v154 = (st.add(304) as *const R<1>).read_unaligned();
	v228 = (st.add(640) as *const u32).read_unaligned();
	v481 = (st.add(656) as *const bool).read_unaligned();
	v1156 = (st.add(672) as *const u32).read_unaligned();
	'b5: {
		if v481 {
			v1218 = v1156.wrapping_add(1u32);
			if v481 {
				if ((v1218 < 3u32)) {
					v1156 = v1218;
					(st.add(16) as *mut R<1>).write_unaligned(v13);
					(st.add(240) as *mut R<1>).write_unaligned(v149);
					(st.add(304) as *mut R<1>).write_unaligned(v154);
					(st.add(640) as *mut u32).write_unaligned(v228);
					(st.add(656) as *mut bool).write_unaligned(v481);
					(st.add(672) as *mut u32).write_unaligned(v1156);
					return 4;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v1158 = v154;
	v1159 = and_r(v13, v1158);
	v1160 = any(&v1159);
	if v1160 {
		if v1160 {
			v1228 = 0u32;
			'l12: loop {
				v1230 = add_r(mul_r(v89, splat(32u32 as u32)), splat(v1228 as u32));
				v1233 = add64(splat64(v15 as u64), mul64(cat_w(v1230, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v1234 = v1228.wrapping_mul(64u32);
				v1235 = add_r(splat(v1234 as u32), v91);
				v1239 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1159, v1235), 4);
				{ let i = words1(v1230); stj_u32(v1159, v1239, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v1160 {
					v1244 = v1228.wrapping_add(1u32);
					if v1160 {
						if ((v1244 < 32u32)) {
							v1228 = v1244;
							continue 'l12;
						} else {
							return 4294967295;
						}
					} else {
						return 4294967295;
					}
				} else {
					return 4294967295;
				}
			}
		} else {
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `label_parents`'s region 6 (Split(1215, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v228: u32;
	let mut v481: bool;
	let mut v1156: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v149 = (st.add(240) as *const R<1>).read_unaligned();
	v154 = (st.add(304) as *const R<1>).read_unaligned();
	v228 = (st.add(640) as *const u32).read_unaligned();
	v481 = (st.add(656) as *const bool).read_unaligned();
	v1156 = (st.add(672) as *const u32).read_unaligned();
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(240) as *mut R<1>).write_unaligned(v149);
	(st.add(304) as *mut R<1>).write_unaligned(v154);
	(st.add(640) as *mut u32).write_unaligned(v228);
	(st.add(656) as *mut bool).write_unaligned(v481);
	(st.add(672) as *mut u32).write_unaligned(v1156);
	return 5;
}

/// `label_parents`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_label_parents_p0(cx, k, st),
		1 => b0_label_parents_p1(cx, k, st),
		2 => b0_label_parents_p2(cx, k, st),
		3 => b0_label_parents_p3(cx, k, st),
		4 => b0_label_parents_p4(cx, k, st),
		5 => b0_label_parents_p5(cx, k, st),
		6 => b0_label_parents_p6(cx, k, st),
		_ => 4294967295,
	}
}

/// `label_parents`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f0(cx: Cx, st: *mut u8) -> u32 {
	let mut v13: R<1>;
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
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v45: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v79: u32;
	let mut v84: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v189: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v206: u64;
	let mut v207: u64;
	let mut v209: u32;
	let mut v211: u64;
	let mut v214: R<1>;
	let mut v215: u64;
	let mut v216: R<1>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v232: u64;
	let mut v234: u32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v436: R<1>;
	let mut v242: u64;
	let mut v243: u64;
	let mut v245: u32;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v441: u32;
	let mut v254: R<1>;
	let mut v257: R<2>;
	let mut v259: bool;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v271: u64;
	let mut v272: u64;
	let mut v274: u32;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v286: R<2>;
	let mut v288: bool;
	let mut v290: u64;
	let mut v292: u32;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u32;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v312: R<1>;
	let mut v315: R<2>;
	let mut v317: bool;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v329: u64;
	let mut v330: u64;
	let mut v332: u32;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v344: R<2>;
	let mut v346: bool;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u32;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v373: R<2>;
	let mut v375: bool;
	let mut v377: u64;
	let mut v379: u32;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v387: u64;
	let mut v388: u64;
	let mut v390: u32;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v402: R<2>;
	let mut v404: bool;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v416: u64;
	let mut v417: u64;
	let mut v419: u32;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 1]);
		v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as u64);
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v31 = R([vdupq_n_u32(0); 1]);
		v32 = (cx.tg as u64).wrapping_add(0);
		v33 = (cx.tg as u64).wrapping_add(8192);
		v45 = 0u64;
		v56 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return 4294967295;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return 4294967295;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (cx.fp as u64).wrapping_add(12032);
	v93 = (cx.fp as u64).wrapping_add(29440);
	(((v93 as u64)) as *mut u64).write_unaligned(v17);
	v95 = (cx.fp as u64).wrapping_add(29448);
	(((v95 as u64)) as *mut u64).write_unaligned(v18);
	v97 = (cx.fp as u64).wrapping_add(29456);
	(((v97 as u64)) as *mut u64).write_unaligned(v19);
	v99 = (cx.fp as u64).wrapping_add(29464);
	(((v99 as u64)) as *mut u64).write_unaligned(v20);
	v101 = (cx.fp as u64).wrapping_add(29472);
	(((v101 as u64)) as *mut u64).write_unaligned(v21);
	v103 = (cx.fp as u64).wrapping_add(29480);
	(((v103 as u64)) as *mut u64).write_unaligned(v22);
	v105 = (cx.fp as u64).wrapping_add(29488);
	(((v105 as u64)) as *mut u64).write_unaligned(v23);
	v107 = (cx.fp as u64).wrapping_add(29496);
	(((v107 as u64)) as *mut u64).write_unaligned(v24);
	v109 = (cx.fp as u64).wrapping_add(29504);
	(((v109 as u64)) as *mut u64).write_unaligned(v25);
	v111 = (cx.fp as u64).wrapping_add(31744);
	core::ptr::copy((v93 as u64) as *const u8, (v111 as u64) as *mut u8, 72);
	v113 = (cx.fp as u64).wrapping_add(17152);
	core::ptr::copy((v111 as u64) as *const u8, (v113 as u64) as *mut u8, 72);
	v115 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v113 as u64) as *const u8, (v115 as u64) as *mut u8, 72);
	v117 = (cx.fp as u64).wrapping_add(29952);
	core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 72);
	v119 = (cx.fp as u64).wrapping_add(30024);
	v122 = (((v56 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v119 as u64)) as *mut u64).write_unaligned(v14.wrapping_add(((((v122 & ((!63u64)))) as u64))));
	v128 = (cx.fp as u64).wrapping_add(32768);
	core::ptr::copy((v117 as u64) as *const u8, (v128 as u64) as *mut u8, 80);
	v130 = (cx.fp as u64).wrapping_add(14592);
	core::ptr::copy((v128 as u64) as *const u8, (v130 as u64) as *mut u8, 80);
	core::ptr::copy((v130 as u64) as *const u8, (v92 as u64) as *mut u8, 80);
	if ((v56 == 0u32)) {
		return 4294967295;
	} else {
		(v137, v138, v139) = (v13, splat(v56 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v140 = any(&v137);
				if v140 {
					v183 = cgt_r(sub_r(v138, v139), splat(1u32 as u32));
					v184 = and_r(v137, v183);
					v185 = any(&v184);
					if v185 {
						v189 = R(core::array::from_fn(|r| vshlq_u32(add_r(v139, v138).0[r], vdupq_n_s32(-1))));
						v194 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v184, v189), 136);
						v195 = R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-5))));
						v199 = cle_r(add_r(v195, mul_r(splat(2u32 as u32), v189)), v89);
						v200 = and_r(v184, v199);
						v201 = bic_r(v184, v199);
						v202 = bsl_r(v200, v189, v139);
						v203 = bsl_r(v201, v189, v138);
						(v137, v138, v139) = (v184, v203, v202);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v144 = add64(splat64(v14 as u64), mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v146 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, v139, 136);
				v147 = R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-5))));
				v149 = add_r(v147, mul_r(splat(2u32 as u32), v139));
				v151 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(4u64)) as *const u8, v139, 136);
				v152 = sub_r(v89, v149);
				v153 = cge_r(v89, v149);
				v154 = clt_r(v89, splat(v58 as u32));
				v155 = and_r(v153, v154);
				v156 = mul_r(v152, splat(32u32 as u32));
				v160 = ceq_r(and_r(v155, clt_r(v156, v151)), R([vdupq_n_u32(0); 1]));
				v161 = bic_r(v13, v160);
				v164 = cle_r(add_r(v156, splat(32u32 as u32)), v151);
				v165 = bic_r(v161, v164);
				v170 = bsl_r(v161, bsl_r(v165, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v151, v156).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v172 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, v139, 136);
				v173 = v92.wrapping_add(64u64);
				v174 = (((v173 as u64)) as *const u64).read_unaligned();
				v176 = (((v174.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v178 = ceq_r(splat(v176 as u32), v172);
				v179 = any(&v178);
				if v179 {
					v206 = (((v92 as u64)) as *const u64).read_unaligned();
					v207 = (((v173 as u64)) as *const u64).read_unaligned();
					v209 = (((v207.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v211 = v206.wrapping_sub(((v209 as u64)));
					(v214, v215) = (v178, v211);
					break 'b20;
				} else {
					(v214, v215) = (v31, v45);
					break 'b20;
				}
			}
			'b23: {
				v216 = bic_r(v13, v214);
				if ((v176 == 0u32)) {
					v219 = bsl_w(v216, splat64(0u64 as u64), splat64(v215 as u64));
					v223 = v219;
					break 'b23;
				} else {
					v221 = any(&v216);
					if v221 {
						'b31: {
							v232 = (((v173 as u64)) as *const u64).read_unaligned();
							v234 = (((v232.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v236 = ceq_r(splat(v234 as u32), v172);
							v237 = and_r(v216, v236);
							v238 = any(&v237);
							if v238 {
								v242 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v243 = (((v173 as u64)) as *const u64).read_unaligned();
								v245 = (((v243.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v248 = bsl_w(v237, splat64(v242.wrapping_sub(((v245 as u64))) as u64), splat64(v215 as u64));
								v249 = orr_r(v214, v237);
								(v252, v253) = (v249, v248);
								break 'b31;
							} else {
								(v252, v253) = (v214, splat64(v215 as u64));
								break 'b31;
							}
						}
						v254 = bic_r(v216, v252);
						if ((v234 == 0u32)) {
							v257 = bsl_w(v254, splat64(0u64 as u64), v253);
							v223 = v257;
							break 'b23;
						} else {
							v259 = any(&v254);
							if v259 {
								'b38: {
									v261 = (((v173 as u64)) as *const u64).read_unaligned();
									v263 = (((v261.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v265 = ceq_r(splat(v263 as u32), v172);
									v266 = and_r(v254, v265);
									v267 = any(&v266);
									if v267 {
										v271 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v272 = (((v173 as u64)) as *const u64).read_unaligned();
										v274 = (((v272.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v277 = bsl_w(v266, splat64(v271.wrapping_sub(((v274 as u64))) as u64), v253);
										v278 = orr_r(v252, v266);
										(v281, v282) = (v278, v277);
										break 'b38;
									} else {
										(v281, v282) = (v252, v253);
										break 'b38;
									}
								}
								v283 = bic_r(v254, v281);
								if ((v263 == 0u32)) {
									v286 = bsl_w(v283, splat64(0u64 as u64), v282);
									v223 = v286;
									break 'b23;
								} else {
									v288 = any(&v283);
									if v288 {
										'b45: {
											v290 = (((v173 as u64)) as *const u64).read_unaligned();
											v292 = (((v290.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v294 = ceq_r(splat(v292 as u32), v172);
											v295 = and_r(v283, v294);
											v296 = any(&v295);
											if v296 {
												v300 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v301 = (((v173 as u64)) as *const u64).read_unaligned();
												v303 = (((v301.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v306 = bsl_w(v295, splat64(v300.wrapping_sub(((v303 as u64))) as u64), v282);
												v307 = orr_r(v281, v295);
												(v310, v311) = (v307, v306);
												break 'b45;
											} else {
												(v310, v311) = (v281, v282);
												break 'b45;
											}
										}
										v312 = bic_r(v283, v310);
										if ((v292 == 0u32)) {
											v315 = bsl_w(v312, splat64(0u64 as u64), v311);
											v223 = v315;
											break 'b23;
										} else {
											v317 = any(&v312);
											if v317 {
												'b52: {
													v319 = (((v173 as u64)) as *const u64).read_unaligned();
													v321 = (((v319.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v323 = ceq_r(splat(v321 as u32), v172);
													v324 = and_r(v312, v323);
													v325 = any(&v324);
													if v325 {
														v329 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v330 = (((v173 as u64)) as *const u64).read_unaligned();
														v332 = (((v330.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v335 = bsl_w(v324, splat64(v329.wrapping_sub(((v332 as u64))) as u64), v311);
														v336 = orr_r(v310, v324);
														(v339, v340) = (v336, v335);
														break 'b52;
													} else {
														(v339, v340) = (v310, v311);
														break 'b52;
													}
												}
												v341 = bic_r(v312, v339);
												if ((v321 == 0u32)) {
													v344 = bsl_w(v341, splat64(0u64 as u64), v340);
													v223 = v344;
													break 'b23;
												} else {
													v346 = any(&v341);
													if v346 {
														'b59: {
															v348 = (((v173 as u64)) as *const u64).read_unaligned();
															v350 = (((v348.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v352 = ceq_r(splat(v350 as u32), v172);
															v353 = and_r(v341, v352);
															v354 = any(&v353);
															if v354 {
																v358 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v359 = (((v173 as u64)) as *const u64).read_unaligned();
																v361 = (((v359.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v364 = bsl_w(v353, splat64(v358.wrapping_sub(((v361 as u64))) as u64), v340);
																v365 = orr_r(v339, v353);
																(v368, v369) = (v365, v364);
																break 'b59;
															} else {
																(v368, v369) = (v339, v340);
																break 'b59;
															}
														}
														v370 = bic_r(v341, v368);
														if ((v350 == 0u32)) {
															v373 = bsl_w(v370, splat64(0u64 as u64), v369);
															v223 = v373;
															break 'b23;
														} else {
															v375 = any(&v370);
															if v375 {
																'b66: {
																	v377 = (((v173 as u64)) as *const u64).read_unaligned();
																	v379 = (((v377.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v381 = ceq_r(splat(v379 as u32), v172);
																	v382 = and_r(v370, v381);
																	v383 = any(&v382);
																	if v383 {
																		v387 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v388 = (((v173 as u64)) as *const u64).read_unaligned();
																		v390 = (((v388.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v393 = bsl_w(v382, splat64(v387.wrapping_sub(((v390 as u64))) as u64), v369);
																		v394 = orr_r(v368, v382);
																		(v397, v398) = (v394, v393);
																		break 'b66;
																	} else {
																		(v397, v398) = (v368, v369);
																		break 'b66;
																	}
																}
																v399 = bic_r(v370, v397);
																if ((v379 == 0u32)) {
																	v402 = bsl_w(v399, splat64(0u64 as u64), v398);
																	v223 = v402;
																	break 'b23;
																} else {
																	v404 = any(&v399);
																	if v404 {
																		'b73: {
																			v406 = (((v173 as u64)) as *const u64).read_unaligned();
																			v408 = (((v406.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v410 = ceq_r(splat(v408 as u32), v172);
																			v411 = and_r(v399, v410);
																			v412 = any(&v411);
																			if v412 {
																				v416 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v417 = (((v173 as u64)) as *const u64).read_unaligned();
																				v419 = (((v417.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v422 = bsl_w(v411, splat64(v416.wrapping_sub(((v419 as u64))) as u64), v398);
																				v423 = orr_r(v397, v411);
																				(v426, v427) = (v423, v422);
																				break 'b73;
																			} else {
																				(v426, v427) = (v397, v398);
																				break 'b73;
																			}
																		}
																		v428 = bic_r(v399, v426);
																		if ((v408 == 0u32)) {
																			v431 = bsl_w(v428, splat64(0u64 as u64), v427);
																			v223 = v431;
																			break 'b23;
																		} else {
																			v433 = bsl_w(v428, splat64(0u64 as u64), v427);
																			v223 = v433;
																			break 'b23;
																		}
																	} else {
																		v223 = v398;
																		break 'b23;
																	}
																}
															} else {
																v223 = v369;
																break 'b23;
															}
														}
													} else {
														v223 = v340;
														break 'b23;
													}
												}
											} else {
												v223 = v311;
												break 'b23;
											}
										}
									} else {
										v223 = v282;
										break 'b23;
									}
								}
							} else {
								v223 = v253;
								break 'b23;
							}
						}
					} else {
						v223 = splat64(v215 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v224 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, v139, 136);
				v226 = add64(v223, cat_w(v224, R([vdupq_n_u32(0); 1])));
				v227 = v90.wrapping_mul(64u32);
				v229 = ceq_r(v91, splat(0u32 as u32));
				v230 = any(&v229);
				if v230 {
					{ let a = [(v33.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v229); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(688) as *mut u32).write_unaligned(v56);
			(st.add(704) as *mut u64).write_unaligned(v92);
			(st.add(720) as *mut R<2>).write_unaligned(v144);
			(st.add(848) as *mut R<1>).write_unaligned(v149);
			(st.add(912) as *mut R<1>).write_unaligned(v154);
			(st.add(976) as *mut R<1>).write_unaligned(v156);
			(st.add(1040) as *mut R<1>).write_unaligned(v170);
			(st.add(1104) as *mut u64).write_unaligned(v173);
			(st.add(1120) as *mut R<2>).write_unaligned(v226);
			(st.add(1248) as *mut u32).write_unaligned(v227);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(439, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v56: u32;
	let mut v92: u64;
	let mut v144: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v170: R<1>;
	let mut v173: u64;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v33: u64;
	let mut v441: u32;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v451: u64;
	let mut v452: u64;
	let mut v453: R<1>;
	let mut v454: u64;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: u64;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v466: R<1>;
	let mut v476: R<2>;
	let mut v480: R<2>;
	let mut v478: R<2>;
	let mut v467: u32;
	let mut v473: u32;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v686: u32;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v521: R<2>;
	let mut v527: bool;
	let mut v529: u64;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: u64;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v538: R<1>;
	let mut v539: u64;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: u64;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v598: R<1>;
	let mut v599: R<2>;
	let mut v551: R<2>;
	let mut v555: R<2>;
	let mut v553: R<2>;
	let mut v600: bool;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<2>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v605: u64;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v603: R<1>;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v595: R<2>;
	let mut v621: R<1>;
	let mut v622: u64;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: u64;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v641: R<2>;
	let mut v639: R<2>;
	let mut v635: R<2>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<2>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: R<2>;
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v33 = (cx.tg as u64).wrapping_add(8192);
	v56 = (st.add(688) as *const u32).read_unaligned();
	v92 = (st.add(704) as *const u64).read_unaligned();
	v144 = (st.add(720) as *const R<2>).read_unaligned();
	v149 = (st.add(848) as *const R<1>).read_unaligned();
	v154 = (st.add(912) as *const R<1>).read_unaligned();
	v156 = (st.add(976) as *const R<1>).read_unaligned();
	v170 = (st.add(1040) as *const R<1>).read_unaligned();
	v173 = (st.add(1104) as *const u64).read_unaligned();
	v226 = (st.add(1120) as *const R<2>).read_unaligned();
	v227 = (st.add(1248) as *const u32).read_unaligned();
	v441 = 0u32;
	'l1: loop {
		'b6: {
			v442 = add_r(v156, splat(v441 as u32));
			v445 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((v441 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v448 = and_r(v445, cgt_r(v442, splat(0u32 as u32)));
			v449 = any(&v448);
			if v449 {
				'b7: {
					v451 = v92.wrapping_add(72u64);
					v452 = (((v451 as u64)) as *const u64).read_unaligned();
					v453 = sub_r(v442, splat(1u32 as u32));
					v454 = (l64(v226)[first(&v448) & 15] as u64);
					v456 = eq64(v226, splat64(v454 as u64));
					v457 = bic_r(v448, v456);
					v458 = (l64(v144)[first(&v448) & 15] as u64);
					v460 = eq64(v144, splat64(v458 as u64));
					v461 = bic_r(v448, v460);
					v462 = orr_r(v457, v461);
					v463 = any(&v462);
					if v463 {
						v476 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v448, v226, v144, v452, 0u32, v453);
						v480 = v476;
						break 'b7;
					} else {
						v478 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v448, v454, v458, v452, 0u32, v453);
						v480 = v478;
						break 'b7;
					}
				}
				v481 = lo::<1, 2>(v480);
				v484 = ceq_r(and_r(v481, splat(1u32 as u32)), splat(0u32 as u32));
				v485 = bic_r(v448, v484);
				v488 = cne_r(and_r(v481, splat(2u32 as u32)), splat(0u32 as u32));
				v489 = bic_r(v485, v488);
				v491 = sub_r(v442, R(core::array::from_fn(|r| vshlq_u32(v481.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v495 = bsl_r(v448, bsl_r(v485, bsl_r(v489, orr_r(splat(2147483648u32 as u32), v491), v491), v453), splat(4294967295u32 as u32));
				v497 = cne_r(and_r(v495, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v498 = v497;
				v499 = and_r(v448, v498);
				v501 = and_r(v495, splat(((!2147483648u32)) as u32));
				v506 = and_r(v497, clt_r(add_r(v149, R(core::array::from_fn(|r| vshlq_u32(v501.0[r], vdupq_n_s32(-5))))), splat(v227 as u32)));
				v507 = and_r(v448, v506);
				v508 = any(&v507);
				if v508 {
					'b14: {
						v511 = { let b = bits(&v507); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v513 = clt_r(v511, splat(256u32 as u32));
						v514 = and_r(v507, v513);
						v515 = bic_r(v507, v513);
						v516 = any(&v514);
						if v516 {
							v521 = add64(splat64(v33 as u64), mul64(cat_w(v511, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v511); stj_u32(v514, add_r(mul_r(v91, splat(32u32 as u32)), splat(v441 as u32)), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v527 = any(&v515);
					if v527 {
						'b21: {
							v529 = (((v451 as u64)) as *const u64).read_unaligned();
							v531 = ceq_r(v501, splat(0u32 as u32));
							v532 = and_r(v515, v531);
							v533 = (4294967295u32 as u64);
							v534 = bic_r(v515, v532);
							v535 = any(&v534);
							if v535 {
								'b22: {
									v538 = sub_r(v501, splat(1u32 as u32));
									v539 = (l64(v226)[first(&v534) & 15] as u64);
									v541 = eq64(v226, splat64(v539 as u64));
									v542 = bic_r(v534, v541);
									v543 = (l64(v144)[first(&v534) & 15] as u64);
									v545 = eq64(v144, splat64(v543 as u64));
									v546 = bic_r(v534, v545);
									v547 = orr_r(v542, v546);
									v548 = any(&v547);
									if v548 {
										v551 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v534, v226, v144, v529, 0u32, v538);
										v555 = v551;
										break 'b22;
									} else {
										v553 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v534, v539, v543, v529, 0u32, v538);
										v555 = v553;
										break 'b22;
									}
								}
								v558 = eq64(and_r(v555, splat64(1u64 as u64)), splat64(0u64 as u64));
								v559 = and_r(v534, v558);
								v561 = bsl_w(v559, cat_w(v538, R([vdupq_n_u32(0); 1])), splat64(v533 as u64));
								v562 = orr_r(v532, v559);
								v563 = bic_r(v534, v562);
								v564 = any(&v563);
								if v564 {
									v567 = lo::<1, 2>(shr64(v555, (2u64 as u32) % 64));
									v570 = cge_r(sub_r(v567, splat(1u32 as u32)), v501);
									v571 = and_r(v563, v570);
									v572 = bsl_w(v571, splat64(v533 as u64), v561);
									v573 = orr_r(v562, v571);
									v574 = bic_r(v563, v573);
									v575 = any(&v574);
									if v575 {
										v578 = sub_r(v501, v567);
										v581 = ne64(and_r(v555, splat64(2u64 as u64)), splat64(0u64 as u64));
										v582 = and_r(v574, v581);
										v583 = cat_w(v578, R([vdupq_n_u32(0); 1]));
										v584 = bsl_w(v582, v583, v572);
										v585 = orr_r(v573, v582);
										v586 = bic_r(v574, v585);
										v588 = ceq_r(v578, splat(0u32 as u32));
										v589 = and_r(v586, v588);
										v590 = bsl_w(v589, splat64(v533 as u64), v584);
										v591 = orr_r(v585, v589);
										v592 = bic_r(v586, v591);
										v595 = bsl_w(v592, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v583), v590);
										(v598, v599) = (v515, v595);
										break 'b21;
									} else {
										(v598, v599) = (v515, v572);
										break 'b21;
									}
								} else {
									(v598, v599) = (v515, v561);
									break 'b21;
								}
							} else {
								(v598, v599) = (v515, splat64(v533 as u64));
								break 'b21;
							}
						}
						'l21: loop {
							'b29: {
								v600 = any(&v598);
								if v600 {
									v605 = 1u64.wrapping_shl(32u64 as u32);
									v608 = ne64(and_r(v599, splat64(v605 as u64)), splat64(0u64 as u64));
									v609 = and_r(v598, v608);
									v610 = any(&v609);
									if v610 {
										'b36: {
											v613 = lo::<1, 2>(v599);
											v615 = ceq_r(v613, splat(0u32 as u32));
											v616 = and_r(v609, v615);
											v617 = bic_r(v609, v616);
											v618 = any(&v617);
											if v618 {
												'b37: {
													v621 = sub_r(v613, splat(1u32 as u32));
													v622 = (l64(v226)[first(&v617) & 15] as u64);
													v624 = eq64(v226, splat64(v622 as u64));
													v625 = bic_r(v617, v624);
													v626 = (l64(v144)[first(&v617) & 15] as u64);
													v628 = eq64(v144, splat64(v626 as u64));
													v629 = bic_r(v617, v628);
													v630 = orr_r(v625, v629);
													v631 = any(&v630);
													if v631 {
														v637 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v617, v226, v144, v529, 0u32, v621);
														v641 = v637;
														break 'b37;
													} else {
														v639 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v617, v622, v626, v529, 0u32, v621);
														v641 = v639;
														break 'b37;
													}
												}
												v644 = eq64(and_r(v641, splat64(1u64 as u64)), splat64(0u64 as u64));
												v645 = and_r(v617, v644);
												v647 = bsl_w(v645, cat_w(v621, R([vdupq_n_u32(0); 1])), splat64(v533 as u64));
												v648 = orr_r(v616, v645);
												v649 = bic_r(v617, v648);
												v650 = any(&v649);
												if v650 {
													v653 = lo::<1, 2>(shr64(v641, (2u64 as u32) % 64));
													v656 = cge_r(sub_r(v653, splat(1u32 as u32)), v613);
													v657 = and_r(v649, v656);
													v658 = bsl_w(v657, splat64(v533 as u64), v647);
													v659 = orr_r(v648, v657);
													v660 = bic_r(v649, v659);
													v661 = any(&v660);
													if v661 {
														v664 = sub_r(v613, v653);
														v667 = ne64(and_r(v641, splat64(2u64 as u64)), splat64(0u64 as u64));
														v668 = and_r(v660, v667);
														v669 = cat_w(v664, R([vdupq_n_u32(0); 1]));
														v670 = bsl_w(v668, v669, v658);
														v671 = orr_r(v659, v668);
														v672 = bic_r(v660, v671);
														v674 = ceq_r(v664, splat(0u32 as u32));
														v675 = and_r(v672, v674);
														v676 = bsl_w(v675, splat64(v533 as u64), v670);
														v677 = orr_r(v671, v675);
														v678 = bic_r(v672, v677);
														v680 = bsl_w(v678, orr_r(splat64(v605 as u64), v669), v676);
														v634 = v680;
														break 'b36;
													} else {
														v634 = v658;
														break 'b36;
													}
												} else {
													v634 = v647;
													break 'b36;
												}
											} else {
												v634 = splat64(v533 as u64);
												break 'b36;
											}
										}
										v635 = bsl_w(v609, v634, v599);
										(v598, v599) = (v609, v635);
										continue 'l21;
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v603 = bsl_r(v515, (lo::<1, 2>(v599)), v495);
							v466 = v603;
							break 'b6;
						}
					} else {
						v466 = v495;
						break 'b6;
					}
				} else {
					v466 = v495;
					break 'b6;
				}
			} else {
				v466 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		v467 = v441.wrapping_mul(64u32);
		{ let v: R<1> = v466; for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v467 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
		v473 = v441.wrapping_add(1u32);
		if ((v473 < 32u32)) {
			v441 = v473;
			continue 'l1;
		} else {
			(st.add(688) as *mut u32).write_unaligned(v56);
			(st.add(704) as *mut u64).write_unaligned(v92);
			(st.add(848) as *mut R<1>).write_unaligned(v149);
			(st.add(912) as *mut R<1>).write_unaligned(v154);
			(st.add(1104) as *mut u64).write_unaligned(v173);
			(st.add(1248) as *mut u32).write_unaligned(v227);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(684, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let mut v56: u32;
	let mut v92: u64;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v173: u64;
	let mut v227: u32;
	let mut v33: u64;
	let mut v13: R<1>;
	let mut v91: R<1>;
	let mut v14: u64;
	let mut v32: u64;
	let mut v31: R<1>;
	let mut v45: u64;
	let mut v686: u32;
	let mut v691: u32;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v1147: u32;
	let mut v716: bool;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v745: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v720: R<2>;
	let mut v723: R<1>;
	let mut v726: R<2>;
	let mut v728: R<1>;
	let mut v729: u64;
	let mut v731: u32;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v762: u64;
	let mut v763: u64;
	let mut v765: u32;
	let mut v767: u64;
	let mut v770: R<1>;
	let mut v771: u64;
	let mut v772: R<1>;
	let mut v775: R<2>;
	let mut v779: R<2>;
	let mut v777: bool;
	let mut v780: R<1>;
	let mut v782: R<2>;
	let mut v784: u64;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: u64;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v795: u64;
	let mut v797: u32;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v998: R<1>;
	let mut v999: u64;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: u64;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: bool;
	let mut v1058: R<1>;
	let mut v1059: R<2>;
	let mut v805: u64;
	let mut v806: u64;
	let mut v808: u32;
	let mut v811: R<2>;
	let mut v812: R<1>;
	let mut v815: R<1>;
	let mut v816: R<2>;
	let mut v1011: R<2>;
	let mut v1015: R<2>;
	let mut v1013: R<2>;
	let mut v1060: bool;
	let mut v817: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1021: R<2>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: bool;
	let mut v1065: u64;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: bool;
	let mut v820: R<2>;
	let mut v822: bool;
	let mut v1027: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<2>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: bool;
	let mut v1073: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v824: u64;
	let mut v826: u32;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v1038: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<2>;
	let mut v1044: R<2>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<2>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1055: R<2>;
	let mut v1081: R<1>;
	let mut v1082: u64;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: u64;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: bool;
	let mut v1094: R<2>;
	let mut v1144: R<1>;
	let mut v834: u64;
	let mut v835: u64;
	let mut v837: u32;
	let mut v840: R<2>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v845: R<2>;
	let mut v1097: R<2>;
	let mut v1101: R<2>;
	let mut v1099: R<2>;
	let mut v1095: R<2>;
	let mut v846: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1107: R<2>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: bool;
	let mut v849: R<2>;
	let mut v851: bool;
	let mut v1113: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<2>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: bool;
	let mut v853: u64;
	let mut v855: u32;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v1124: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<2>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1140: R<2>;
	let mut v863: u64;
	let mut v864: u64;
	let mut v866: u32;
	let mut v869: R<2>;
	let mut v870: R<1>;
	let mut v873: R<1>;
	let mut v874: R<2>;
	let mut v875: R<1>;
	let mut v878: R<2>;
	let mut v880: bool;
	let mut v882: u64;
	let mut v884: u32;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v892: u64;
	let mut v893: u64;
	let mut v895: u32;
	let mut v898: R<2>;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v903: R<2>;
	let mut v904: R<1>;
	let mut v907: R<2>;
	let mut v909: bool;
	let mut v911: u64;
	let mut v913: u32;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v921: u64;
	let mut v922: u64;
	let mut v924: u32;
	let mut v927: R<2>;
	let mut v928: R<1>;
	let mut v931: R<1>;
	let mut v932: R<2>;
	let mut v933: R<1>;
	let mut v936: R<2>;
	let mut v938: bool;
	let mut v940: u64;
	let mut v942: u32;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v950: u64;
	let mut v951: u64;
	let mut v953: u32;
	let mut v956: R<2>;
	let mut v957: R<1>;
	let mut v960: R<1>;
	let mut v961: R<2>;
	let mut v962: R<1>;
	let mut v965: R<2>;
	let mut v967: bool;
	let mut v969: u64;
	let mut v971: u32;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: bool;
	let mut v979: u64;
	let mut v980: u64;
	let mut v982: u32;
	let mut v985: R<2>;
	let mut v986: R<1>;
	let mut v989: R<1>;
	let mut v990: R<2>;
	let mut v991: R<1>;
	let mut v994: R<2>;
	let mut v996: R<2>;
	v33 = (cx.tg as u64).wrapping_add(8192);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v91 = iota(cx.lid0);
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v32 = (cx.tg as u64).wrapping_add(0);
	v31 = R([vdupq_n_u32(0); 1]);
	v45 = 0u64;
	v56 = (st.add(688) as *const u32).read_unaligned();
	v92 = (st.add(704) as *const u64).read_unaligned();
	v149 = (st.add(848) as *const R<1>).read_unaligned();
	v154 = (st.add(912) as *const R<1>).read_unaligned();
	v173 = (st.add(1104) as *const u64).read_unaligned();
	v227 = (st.add(1248) as *const u32).read_unaligned();
	'b3: {
		v686 = (if true { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v686 < 256u32)) {
			v691 = v686;
			break 'b3;
		} else {
			v691 = 256u32;
			break 'b3;
		}
	}
	(v693, v694) = (v13, v91);
	'l4: loop {
		'b9: {
			v695 = any(&v693);
			if v695 {
				v700 = clt_r(v694, splat(v691 as u32));
				v701 = and_r(v693, v700);
				v702 = any(&v701);
				if v702 {
					v708 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v701, v694), 4);
					v709 = R(core::array::from_fn(|r| vshlq_u32(v708.0[r], vdupq_n_s32(-5))));
					v710 = add_r(splat(v227 as u32), v709);
					(v713, v714, v715) = (v701, splat(v56 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v716 = any(&v713);
							if v716 {
								v739 = cgt_r(sub_r(v714, v715), splat(1u32 as u32));
								v740 = and_r(v713, v739);
								v741 = any(&v740);
								if v741 {
									v745 = R(core::array::from_fn(|r| vshlq_u32(add_r(v715, v714).0[r], vdupq_n_s32(-1))));
									v750 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v740, v745), 136);
									v751 = R(core::array::from_fn(|r| vshlq_u32(v750.0[r], vdupq_n_s32(-5))));
									v755 = cle_r(add_r(v751, mul_r(splat(2u32 as u32), v745)), v710);
									v756 = and_r(v740, v755);
									v757 = bic_r(v740, v755);
									v758 = bsl_r(v756, v745, v715);
									v759 = bsl_r(v757, v745, v714);
									(v713, v714, v715) = (v740, v759, v758);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v720 = add64(splat64(v14 as u64), mul64(cat_w(v715, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v723 = add_r(mul_r(and_r(v708, splat(31)), splat(64u32 as u32)), v709);
							v726 = add64(splat64(v32 as u64), mul64(cat_w(v723, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v728 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v701, v715), 136);
							v729 = (((v173 as u64)) as *const u64).read_unaligned();
							v731 = (((v729.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v733 = ceq_r(splat(v731 as u32), v728);
							v734 = and_r(v701, v733);
							v735 = any(&v734);
							if v735 {
								v762 = (((v92 as u64)) as *const u64).read_unaligned();
								v763 = (((v173 as u64)) as *const u64).read_unaligned();
								v765 = (((v763.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v767 = v762.wrapping_sub(((v765 as u64)));
								(v770, v771) = (v734, v767);
								break 'b18;
							} else {
								(v770, v771) = (v31, v45);
								break 'b18;
							}
						}
						'b21: {
							v772 = bic_r(v701, v770);
							if ((v731 == 0u32)) {
								v775 = bsl_w(v772, splat64(0u64 as u64), splat64(v771 as u64));
								v779 = v775;
								break 'b21;
							} else {
								v777 = any(&v772);
								if v777 {
									'b31: {
										v795 = (((v173 as u64)) as *const u64).read_unaligned();
										v797 = (((v795.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v799 = ceq_r(splat(v797 as u32), v728);
										v800 = and_r(v772, v799);
										v801 = any(&v800);
										if v801 {
											v805 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v806 = (((v173 as u64)) as *const u64).read_unaligned();
											v808 = (((v806.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v811 = bsl_w(v800, splat64(v805.wrapping_sub(((v808 as u64))) as u64), splat64(v771 as u64));
											v812 = orr_r(v770, v800);
											(v815, v816) = (v812, v811);
											break 'b31;
										} else {
											(v815, v816) = (v770, splat64(v771 as u64));
											break 'b31;
										}
									}
									v817 = bic_r(v772, v815);
									if ((v797 == 0u32)) {
										v820 = bsl_w(v817, splat64(0u64 as u64), v816);
										v779 = v820;
										break 'b21;
									} else {
										v822 = any(&v817);
										if v822 {
											'b55: {
												v824 = (((v173 as u64)) as *const u64).read_unaligned();
												v826 = (((v824.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v828 = ceq_r(splat(v826 as u32), v728);
												v829 = and_r(v817, v828);
												v830 = any(&v829);
												if v830 {
													v834 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v835 = (((v173 as u64)) as *const u64).read_unaligned();
													v837 = (((v835.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v840 = bsl_w(v829, splat64(v834.wrapping_sub(((v837 as u64))) as u64), v816);
													v841 = orr_r(v815, v829);
													(v844, v845) = (v841, v840);
													break 'b55;
												} else {
													(v844, v845) = (v815, v816);
													break 'b55;
												}
											}
											v846 = bic_r(v817, v844);
											if ((v826 == 0u32)) {
												v849 = bsl_w(v846, splat64(0u64 as u64), v845);
												v779 = v849;
												break 'b21;
											} else {
												v851 = any(&v846);
												if v851 {
													'b67: {
														v853 = (((v173 as u64)) as *const u64).read_unaligned();
														v855 = (((v853.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v857 = ceq_r(splat(v855 as u32), v728);
														v858 = and_r(v846, v857);
														v859 = any(&v858);
														if v859 {
															v863 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v864 = (((v173 as u64)) as *const u64).read_unaligned();
															v866 = (((v864.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v869 = bsl_w(v858, splat64(v863.wrapping_sub(((v866 as u64))) as u64), v845);
															v870 = orr_r(v844, v858);
															(v873, v874) = (v870, v869);
															break 'b67;
														} else {
															(v873, v874) = (v844, v845);
															break 'b67;
														}
													}
													v875 = bic_r(v846, v873);
													if ((v855 == 0u32)) {
														v878 = bsl_w(v875, splat64(0u64 as u64), v874);
														v779 = v878;
														break 'b21;
													} else {
														v880 = any(&v875);
														if v880 {
															'b74: {
																v882 = (((v173 as u64)) as *const u64).read_unaligned();
																v884 = (((v882.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v886 = ceq_r(splat(v884 as u32), v728);
																v887 = and_r(v875, v886);
																v888 = any(&v887);
																if v888 {
																	v892 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v893 = (((v173 as u64)) as *const u64).read_unaligned();
																	v895 = (((v893.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v898 = bsl_w(v887, splat64(v892.wrapping_sub(((v895 as u64))) as u64), v874);
																	v899 = orr_r(v873, v887);
																	(v902, v903) = (v899, v898);
																	break 'b74;
																} else {
																	(v902, v903) = (v873, v874);
																	break 'b74;
																}
															}
															v904 = bic_r(v875, v902);
															if ((v884 == 0u32)) {
																v907 = bsl_w(v904, splat64(0u64 as u64), v903);
																v779 = v907;
																break 'b21;
															} else {
																v909 = any(&v904);
																if v909 {
																	'b81: {
																		v911 = (((v173 as u64)) as *const u64).read_unaligned();
																		v913 = (((v911.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v915 = ceq_r(splat(v913 as u32), v728);
																		v916 = and_r(v904, v915);
																		v917 = any(&v916);
																		if v917 {
																			v921 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v922 = (((v173 as u64)) as *const u64).read_unaligned();
																			v924 = (((v922.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v927 = bsl_w(v916, splat64(v921.wrapping_sub(((v924 as u64))) as u64), v903);
																			v928 = orr_r(v902, v916);
																			(v931, v932) = (v928, v927);
																			break 'b81;
																		} else {
																			(v931, v932) = (v902, v903);
																			break 'b81;
																		}
																	}
																	v933 = bic_r(v904, v931);
																	if ((v913 == 0u32)) {
																		v936 = bsl_w(v933, splat64(0u64 as u64), v932);
																		v779 = v936;
																		break 'b21;
																	} else {
																		v938 = any(&v933);
																		if v938 {
																			'b88: {
																				v940 = (((v173 as u64)) as *const u64).read_unaligned();
																				v942 = (((v940.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v944 = ceq_r(splat(v942 as u32), v728);
																				v945 = and_r(v933, v944);
																				v946 = any(&v945);
																				if v946 {
																					v950 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v951 = (((v173 as u64)) as *const u64).read_unaligned();
																					v953 = (((v951.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v956 = bsl_w(v945, splat64(v950.wrapping_sub(((v953 as u64))) as u64), v932);
																					v957 = orr_r(v931, v945);
																					(v960, v961) = (v957, v956);
																					break 'b88;
																				} else {
																					(v960, v961) = (v931, v932);
																					break 'b88;
																				}
																			}
																			v962 = bic_r(v933, v960);
																			if ((v942 == 0u32)) {
																				v965 = bsl_w(v962, splat64(0u64 as u64), v961);
																				v779 = v965;
																				break 'b21;
																			} else {
																				v967 = any(&v962);
																				if v967 {
																					'b95: {
																						v969 = (((v173 as u64)) as *const u64).read_unaligned();
																						v971 = (((v969.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v973 = ceq_r(splat(v971 as u32), v728);
																						v974 = and_r(v962, v973);
																						v975 = any(&v974);
																						if v975 {
																							v979 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v980 = (((v173 as u64)) as *const u64).read_unaligned();
																							v982 = (((v980.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v985 = bsl_w(v974, splat64(v979.wrapping_sub(((v982 as u64))) as u64), v961);
																							v986 = orr_r(v960, v974);
																							(v989, v990) = (v986, v985);
																							break 'b95;
																						} else {
																							(v989, v990) = (v960, v961);
																							break 'b95;
																						}
																					}
																					v991 = bic_r(v962, v989);
																					if ((v971 == 0u32)) {
																						v994 = bsl_w(v991, splat64(0u64 as u64), v990);
																						v779 = v994;
																						break 'b21;
																					} else {
																						v996 = bsl_w(v991, splat64(0u64 as u64), v990);
																						v779 = v996;
																						break 'b21;
																					}
																				} else {
																					v779 = v961;
																					break 'b21;
																				}
																			}
																		} else {
																			v779 = v932;
																			break 'b21;
																		}
																	}
																} else {
																	v779 = v903;
																	break 'b21;
																}
															}
														} else {
															v779 = v874;
															break 'b21;
														}
													}
												} else {
													v779 = v845;
													break 'b21;
												}
											}
										} else {
											v779 = v816;
											break 'b21;
										}
									}
								} else {
									v779 = splat64(v771 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v780 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v701, v715), 136);
							v782 = add64(v779, cat_w(v780, R([vdupq_n_u32(0); 1])));
							v784 = (((v92.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v785 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v701, v723), 4);
							v787 = and_r(v785, splat(((!2147483648u32)) as u32));
							v789 = ceq_r(v787, splat(0u32 as u32));
							v790 = and_r(v701, v789);
							v791 = (4294967295u32 as u64);
							v792 = bic_r(v701, v790);
							v793 = any(&v792);
							if v793 {
								'b32: {
									v998 = sub_r(v787, splat(1u32 as u32));
									v999 = (l64(v782)[first(&v792) & 15] as u64);
									v1001 = eq64(v782, splat64(v999 as u64));
									v1002 = bic_r(v792, v1001);
									v1003 = (l64(v720)[first(&v792) & 15] as u64);
									v1005 = eq64(v720, splat64(v1003 as u64));
									v1006 = bic_r(v792, v1005);
									v1007 = orr_r(v1002, v1006);
									v1008 = any(&v1007);
									if v1008 {
										v1011 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v792, v782, v720, v784, 0u32, v998);
										v1015 = v1011;
										break 'b32;
									} else {
										v1013 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v792, v999, v1003, v784, 0u32, v998);
										v1015 = v1013;
										break 'b32;
									}
								}
								v1018 = eq64(and_r(v1015, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1019 = and_r(v792, v1018);
								v1021 = bsl_w(v1019, cat_w(v998, R([vdupq_n_u32(0); 1])), splat64(v791 as u64));
								v1022 = orr_r(v790, v1019);
								v1023 = bic_r(v792, v1022);
								v1024 = any(&v1023);
								if v1024 {
									v1027 = lo::<1, 2>(shr64(v1015, (2u64 as u32) % 64));
									v1030 = cge_r(sub_r(v1027, splat(1u32 as u32)), v787);
									v1031 = and_r(v1023, v1030);
									v1032 = bsl_w(v1031, splat64(v791 as u64), v1021);
									v1033 = orr_r(v1022, v1031);
									v1034 = bic_r(v1023, v1033);
									v1035 = any(&v1034);
									if v1035 {
										v1038 = sub_r(v787, v1027);
										v1041 = ne64(and_r(v1015, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1042 = and_r(v1034, v1041);
										v1043 = cat_w(v1038, R([vdupq_n_u32(0); 1]));
										v1044 = bsl_w(v1042, v1043, v1032);
										v1045 = orr_r(v1033, v1042);
										v1046 = bic_r(v1034, v1045);
										v1048 = ceq_r(v1038, splat(0u32 as u32));
										v1049 = and_r(v1046, v1048);
										v1050 = bsl_w(v1049, splat64(v791 as u64), v1044);
										v1051 = orr_r(v1045, v1049);
										v1052 = bic_r(v1046, v1051);
										v1055 = bsl_w(v1052, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1043), v1050);
										(v1058, v1059) = (v701, v1055);
										break 'b30;
									} else {
										(v1058, v1059) = (v701, v1032);
										break 'b30;
									}
								} else {
									(v1058, v1059) = (v701, v1021);
									break 'b30;
								}
							} else {
								(v1058, v1059) = (v701, splat64(v791 as u64));
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1060 = any(&v1058);
								if v1060 {
									v1065 = 1u64.wrapping_shl(32u64 as u32);
									v1068 = ne64(and_r(v1059, splat64(v1065 as u64)), splat64(0u64 as u64));
									v1069 = and_r(v1058, v1068);
									v1070 = any(&v1069);
									if v1070 {
										'b54: {
											v1073 = lo::<1, 2>(v1059);
											v1075 = ceq_r(v1073, splat(0u32 as u32));
											v1076 = and_r(v1069, v1075);
											v1077 = bic_r(v1069, v1076);
											v1078 = any(&v1077);
											if v1078 {
												'b56: {
													v1081 = sub_r(v1073, splat(1u32 as u32));
													v1082 = (l64(v782)[first(&v1077) & 15] as u64);
													v1084 = eq64(v782, splat64(v1082 as u64));
													v1085 = bic_r(v1077, v1084);
													v1086 = (l64(v720)[first(&v1077) & 15] as u64);
													v1088 = eq64(v720, splat64(v1086 as u64));
													v1089 = bic_r(v1077, v1088);
													v1090 = orr_r(v1085, v1089);
													v1091 = any(&v1090);
													if v1091 {
														v1097 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1077, v782, v720, v784, 0u32, v1081);
														v1101 = v1097;
														break 'b56;
													} else {
														v1099 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1077, v1082, v1086, v784, 0u32, v1081);
														v1101 = v1099;
														break 'b56;
													}
												}
												v1104 = eq64(and_r(v1101, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1105 = and_r(v1077, v1104);
												v1107 = bsl_w(v1105, cat_w(v1081, R([vdupq_n_u32(0); 1])), splat64(v791 as u64));
												v1108 = orr_r(v1076, v1105);
												v1109 = bic_r(v1077, v1108);
												v1110 = any(&v1109);
												if v1110 {
													v1113 = lo::<1, 2>(shr64(v1101, (2u64 as u32) % 64));
													v1116 = cge_r(sub_r(v1113, splat(1u32 as u32)), v1073);
													v1117 = and_r(v1109, v1116);
													v1118 = bsl_w(v1117, splat64(v791 as u64), v1107);
													v1119 = orr_r(v1108, v1117);
													v1120 = bic_r(v1109, v1119);
													v1121 = any(&v1120);
													if v1121 {
														v1124 = sub_r(v1073, v1113);
														v1127 = ne64(and_r(v1101, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1128 = and_r(v1120, v1127);
														v1129 = cat_w(v1124, R([vdupq_n_u32(0); 1]));
														v1130 = bsl_w(v1128, v1129, v1118);
														v1131 = orr_r(v1119, v1128);
														v1132 = bic_r(v1120, v1131);
														v1134 = ceq_r(v1124, splat(0u32 as u32));
														v1135 = and_r(v1132, v1134);
														v1136 = bsl_w(v1135, splat64(v791 as u64), v1130);
														v1137 = orr_r(v1131, v1135);
														v1138 = bic_r(v1132, v1137);
														v1140 = bsl_w(v1138, orr_r(splat64(v1065 as u64), v1129), v1136);
														v1094 = v1140;
														break 'b54;
													} else {
														v1094 = v1118;
														break 'b54;
													}
												} else {
													v1094 = v1107;
													break 'b54;
												}
											} else {
												v1094 = splat64(v791 as u64);
												break 'b54;
											}
										}
										v1095 = bsl_w(v1069, v1094, v1059);
										(v1058, v1059) = (v1069, v1095);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							{ let i = words1(v723); stj_u32(v701, (lo::<1, 2>(v1059)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v702 {
								v1144 = bsl_r(v701, add_r(v694, splat(64u32 as u32)), v694);
								(v693, v694) = (v701, v1144);
								continue 'l4;
							} else {
								break 'b9;
							}
						}
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		(st.add(848) as *mut R<1>).write_unaligned(v149);
		(st.add(912) as *mut R<1>).write_unaligned(v154);
		(st.add(1248) as *mut u32).write_unaligned(v227);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(697, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v227: u32;
	let mut v1147: u32;
	v149 = (st.add(848) as *const R<1>).read_unaligned();
	v154 = (st.add(912) as *const R<1>).read_unaligned();
	v227 = (st.add(1248) as *const u32).read_unaligned();
	v1147 = 0u32;
	(st.add(848) as *mut R<1>).write_unaligned(v149);
	(st.add(912) as *mut R<1>).write_unaligned(v154);
	(st.add(1248) as *mut u32).write_unaligned(v227);
	(st.add(1264) as *mut u32).write_unaligned(v1147);
	return 4;
}

/// `label_parents`'s region 4 (Join(214)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v227: u32;
	let mut v1147: u32;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v1149: u32;
	let mut v1150: u32;
	let mut v1154: R<2>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v1165: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: bool;
	let mut v1178: R<1>;
	let mut v1180: R<1>;
	let mut v1184: R<1>;
	let mut v1188: u32;
	let mut v1193: u32;
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v149 = (st.add(848) as *const R<1>).read_unaligned();
	v154 = (st.add(912) as *const R<1>).read_unaligned();
	v227 = (st.add(1248) as *const u32).read_unaligned();
	v1147 = (st.add(1264) as *const u32).read_unaligned();
	v1149 = 0u32;
	'l1: loop {
		'b6: {
			v1150 = v1149.wrapping_mul(64u32);
			v1154 = add64(splat64(v32 as u64), mul64(cat_w(add_r(splat(v1150 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v1155 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1150 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r))));
			v1156 = ceq_r(v1155, splat(4294967295u32 as u32));
			v1160 = orr_r(v1156, ceq_r(and_r(v1155, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1161 = bic_r(v13, v1160);
			v1162 = any(&v1161);
			if v1162 {
				v1165 = and_r(v1155, splat(((!2147483648u32)) as u32));
				v1167 = add_r(v149, R(core::array::from_fn(|r| vshlq_u32(v1165.0[r], vdupq_n_s32(-5)))));
				v1168 = cge_r(v1167, splat(v227 as u32));
				v1172 = and_r(v1168, clt_r(v1167, splat(v227.wrapping_add(64u32) as u32)));
				v1173 = and_r(v1161, v1172);
				v1174 = any(&v1173);
				if v1174 {
					v1178 = mul_r(and_r(v1165, splat(31)), splat(64u32 as u32));
					v1180 = add_r(v1178, sub_r(v1167, splat(v227 as u32)));
					v1184 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1173, v1180), 4);
					{ let v: R<1> = bsl_r(v1173, v1184, v1155); for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1150 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1188 = v1149.wrapping_add(1u32);
		if ((v1188 < 32u32)) {
			v1149 = v1188;
			continue 'l1;
		} else {
			(st.add(848) as *mut R<1>).write_unaligned(v149);
			(st.add(912) as *mut R<1>).write_unaligned(v154);
			(st.add(1248) as *mut u32).write_unaligned(v227);
			(st.add(1264) as *mut u32).write_unaligned(v1147);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1192, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v227: u32;
	let mut v1147: u32;
	let mut v13: R<1>;
	let mut v89: R<1>;
	let mut v15: u64;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v1193: u32;
	let mut v1197: R<1>;
	let mut v1198: bool;
	let mut v1202: u32;
	let mut v1204: R<1>;
	let mut v1207: R<2>;
	let mut v1208: u32;
	let mut v1209: R<1>;
	let mut v1213: R<1>;
	let mut v1218: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v149 = (st.add(848) as *const R<1>).read_unaligned();
	v154 = (st.add(912) as *const R<1>).read_unaligned();
	v227 = (st.add(1248) as *const u32).read_unaligned();
	v1147 = (st.add(1264) as *const u32).read_unaligned();
	v1193 = v1147.wrapping_add(1u32);
	if ((v1193 < 3u32)) {
		v1147 = v1193;
		(st.add(848) as *mut R<1>).write_unaligned(v149);
		(st.add(912) as *mut R<1>).write_unaligned(v154);
		(st.add(1248) as *mut u32).write_unaligned(v227);
		(st.add(1264) as *mut u32).write_unaligned(v1147);
		return 4;
	} else {
		v1197 = v154;
		v1198 = any(&v1197);
		if v1198 {
			if v1198 {
				v1202 = 0u32;
				'l7: loop {
					v1204 = add_r(mul_r(v89, splat(32u32 as u32)), splat(v1202 as u32));
					v1207 = add64(splat64(v15 as u64), mul64(cat_w(v1204, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1208 = v1202.wrapping_mul(64u32);
					v1209 = add_r(splat(v1208 as u32), v91);
					v1213 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1197, v1209), 4);
					{ let i = words1(v1204); stj_u32(v1197, v1213, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v1198 {
						v1218 = v1202.wrapping_add(1u32);
						if v1198 {
							if ((v1218 < 32u32)) {
								v1202 = v1218;
								continue 'l7;
							} else {
								return 4294967295;
							}
						} else {
							return 4294967295;
						}
					} else {
						return 4294967295;
					}
				}
			} else {
				return 4294967295;
			}
		} else {
			return 4294967295;
		}
	}
}

/// `label_parents`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_label_parents_f0(cx, st),
		1 => b0_label_parents_f1(cx, st),
		2 => b0_label_parents_f2(cx, st),
		3 => b0_label_parents_f3(cx, st),
		4 => b0_label_parents_f4(cx, st),
		5 => b0_label_parents_f5(cx, st),
		_ => 4294967295,
	}
}

/// The group `l.group`'s threads, 16 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn label_parents_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1153]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(16) as usize * 66304 + 65024);
	let states = frames.add(n.div_ceil(16) as usize * 65024 + 65024);
	for c in 0..n.div_ceil(16) as usize {
		let fp = frames.add(c * 65024);
		
		(states.add(c * 1280) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(16) as usize {
			let lid0 = (c * 16) as u32;
			let st = states.add(c * 1280);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 65024), tg, argv };
			let next = if lid0 + 16 <= n { b0_label_parents_f(cx, st) } else { b0_label_parents_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}
