//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `runs_index`, called.
pub(super) unsafe fn ib2f039e33d29960a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v192: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v236: bool;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v176: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v321: u64;
	let mut v323: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v268: u64;
	let mut v269: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v327: R<4>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: u64;
	let mut v340: R<2>;
	let mut v188: R<2>;
	let mut v280: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v302: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v313: R<2>;
	let mut v318: R<2>;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = ic92312b3049b8be0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = ia1a8c8ae3b8060f7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v126, v127, v128, v129, v130) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v131 = any(&v126);
						if v131 {
							v134 = clt_r(v127, splat(v118 as u32));
							v135 = and_r(v126, v134);
							v136 = any(&v135);
							if v136 {
								'b28: {
									v140 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v127));
									v143 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v140), 1);
									v145 = eq64(v143, splat64(0u64 as u64));
									v146 = and_r(v135, v145);
									v147 = bic_r(v135, v146);
									v148 = any(&v147);
									if v148 {
										v151 = v143;
										v152 = add64(splat64(a0 as u64), v151);
										v153 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, splat64(a0 as u64), a1, v127);
										v161 = bsl_r(v147, and_r((lo::<2, 4>(shr64(mul64(v153, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v128);
										v164 = add64(v152, mul64(cat_w(v161, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v166 = { let a = l64(v164); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v147); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										v167 = bsl_r(v147, v166, v129);
										v168 = v151;
										v176 = bsl_w(v147, mul64(shr64(add64(add64(v168, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v130);
										sta_u32(add64(splat64(a0 as u64), add64(v176, v108)), v147, v167);
										(v183, v184, v185) = (v161, v167, v176);
										break 'b28;
									} else {
										(v183, v184, v185) = (v128, v129, v130);
										break 'b28;
									}
								}
								if v136 {
									v188 = bsl_r(v135, add_r(v127, splat(1u32 as u32)), v127);
									(v126, v127, v128, v129, v130) = (v135, v188, v183, v184, v185);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b21: {
				v122 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v123 = and_r(v18, v122);
				v124 = any(&v123);
				if v124 {
					v192 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v228, v229, v230, v231, v232, v233, v234, v235) = (v123, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
					'l20: loop {
						v236 = any(&v228);
						if v236 {
							v239 = clt_r(v229, splat(v192 as u32));
							v240 = and_r(v228, v239);
							v241 = any(&v240);
							if v241 {
								'b36: {
									v244 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, splat64(a0 as u64), a1, v229);
									v245 = v244;
									v246 = add_r(splat(376u32 as u32), v229);
									v249 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v240, v246), 1);
									v251 = ceq_r(v249, splat(1u32 as u32));
									v252 = v245;
									v254 = eor_r(v252, splat64(9223372036854775808u64 as u64));
									v255 = v251;
									v256 = and_r(v240, v255);
									v257 = bic_r(v240, v255);
									v259 = bsl_r(v256, (lo::<2, 4>(v254)), v230);
									v263 = bsl_r(v257, eor_r(((lo::<2, 4>(v252))), splat(2147483648u32 as u32)), v259);
									v267 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, (lo::<2, 4>(shr64(v254, (32u64 as u32) % 64))), v231));
									v268 = a0.wrapping_add(776u64);
									v269 = mul_r(splat(16u32 as u32), v229);
									v271 = add64(splat64(v268 as u64), cat_w(v269, R([vdupq_n_u32(0); 2])));
									v272 = { let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v273 = bsl_r(v240, v272, v232);
									v275 = clt_r(v263, v273);
									v276 = and_r(v240, v275);
									v277 = any(&v276);
									if v277 {
										{ let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = words2(v263); let ys = [0; 8]; let b = bits(&v276); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b36;
									} else {
										break 'b36;
									}
								}
								'b39: {
									v283 = add64(v271, splat64(4u64 as u64));
									v284 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v285 = bsl_r(v240, v284, v233);
									v287 = cgt_r(v263, v285);
									v288 = and_r(v240, v287);
									v289 = any(&v288);
									if v289 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = words2(v263); let ys = [0; 8]; let b = bits(&v288); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b39;
									} else {
										break 'b39;
									}
								}
								'b42: {
									v294 = add64(v271, splat64(8u64 as u64));
									v295 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v296 = bsl_r(v240, v295, v234);
									v298 = clt_r(v267, v296);
									v299 = and_r(v240, v298);
									v300 = any(&v299);
									if v300 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = words2(v267); let ys = [0; 8]; let b = bits(&v299); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b42;
									} else {
										break 'b42;
									}
								}
								'b45: {
									v305 = add64(v271, splat64(12u64 as u64));
									v306 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v307 = bsl_r(v240, v306, v235);
									v309 = cgt_r(v267, v307);
									v310 = and_r(v240, v309);
									v311 = any(&v310);
									if v311 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = words2(v267); let ys = [0; 8]; let b = bits(&v310); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b45;
									} else {
										break 'b45;
									}
								}
								if v241 {
									v318 = bsl_r(v240, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233, v234, v235) = (v240, v318, v263, v267, v273, v285, v296, v307);
									continue 'l20;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
				} else {
					break 'b21;
				}
			}
			'b31: {
				v196 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v198 = a0.wrapping_add(((v196 as u64)));
				v201 = add64(splat64(v198 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v203 = { let a = at(0u64.wrapping_add((v198 as u64)), v100, 4); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v206 = v203;
				v207 = ceq_r(v206, splat((0i64 as i32) as u32));
				v210 = and_r(v207, cne_r(a2, splat((0i64 as i32) as u32)));
				v211 = bic_r(v18, v210);
				v212 = bsl_r(v211, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v213 = cne_r(v206, splat((0i64 as i32) as u32));
				v217 = and_r(v213, ceq_r(add_r(v206, a2), splat((0i64 as i32) as u32)));
				v218 = bic_r(v18, v217);
				v222 = sub_r(v212, bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v224 = cne_r(v222, splat((0i64 as i32) as u32));
				v225 = and_r(v18, v224);
				v226 = any(&v225);
				if v226 {
					v321 = a0.wrapping_add(644u64);
					{ let a = [(v321 as u64); 8]; let xs = words2(v222); let ys = [0; 8]; let b = bits(&v225); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v327 = mul64(v40, sx64(a2));
			v328 = a0.wrapping_add(636u64);
			v329 = lo::<2, 4>(v327);
			v330 = { let a = [(v328 as u64); 8]; let xs = words2(v329); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v333 = clt_r(add_r(v330, v329), v330);
			v334 = bic_r(v18, v333);
			v335 = bsl_r(v334, splat(0u32 as u32), splat(1u32 as u32));
			v336 = a0.wrapping_add(640u64);
			{ let a = [(v336 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v327, (32u64 as u32) % 64))), v335)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		}
	}
}

/// `semi_change_semi_items`'s chunk of every lane.
pub(super) unsafe fn ib2f6e9250d4939b4(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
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
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0b92f1281823ff2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replaced_one`, called.
pub(super) unsafe fn ib32630aa06c6f560(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<2>, a4: u32, a5: u32, a6: R<4>, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v94: R<4>;
	let mut v98: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: u64;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: u64;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v215: bool;
	let mut v211: R<2>;
	let mut v259: R<4>;
	let mut v263: R<4>;
	let mut v108: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v110: R<2>;
	let mut v234: R<4>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v273: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v241: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v140: R<4>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v147: bool;
	let mut v142: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v302: R<4>;
	let mut v303: u64;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: u64;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v314: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v149: R<4>;
	let mut v323: R<4>;
	let mut v327: R<4>;
	let mut v428: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v316: R<2>;
	let mut v179: R<4>;
	let mut v183: R<4>;
	let mut v337: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v448: R<2>;
	let mut v449: R<4>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v193: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v455: R<4>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v522: bool;
	let mut v518: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: R<2>;
	let mut v358: R<4>;
	let mut v462: bool;
	let mut v457: R<2>;
	let mut v512: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v364: R<4>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v464: R<4>;
	let mut v542: R<2>;
	let mut v543: R<4>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<4>;
	let mut v371: bool;
	let mut v366: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<4>;
	let mut v486: u64;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<4>;
	let mut v550: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v373: R<4>;
	let mut v494: R<4>;
	let mut v498: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<4>;
	let mut v395: u64;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v403: R<4>;
	let mut v407: R<4>;
	let mut v508: R<2>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v417: R<2>;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = (l64(a0)[first(&v2)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(a2)[first(&v2)] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a6)[first(&v2)] as u64);
		v30 = eq64(a6, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = add64(a2, splat64(600u64 as u64));
			v36 = lda_u64(v35, v2);
			v38 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 2]));
			v42 = lda_u32(add64(a2, add64(v36, v38)), v2);
			v44 = ceq_r(v42, splat((0i64 as i32) as u32));
			v45 = and_r(v2, v44);
			v46 = bic_r(v2, v45);
			v47 = any(&v46);
			if v47 {
				'b10: {
					v53 = lda_u64(v35, v46);
					v57 = lda_u32(add64(a2, add64(v53, v38)), v46);
					v59 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v57.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v60 = and_r(v46, v59);
					v61 = any(&v60);
					if v61 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v61 {
										'b26: {
											v79 = fla(cx.fp as u64 + 7680, 352);
											v80 = fla(cx.fp as u64 + 18944, 352);
											v81 = (l64(a0)[first(&v60)] as u64);
											v83 = eq64(a0, splat64(v81 as u64));
											v84 = bic_r(v60, v83);
											v85 = (l64(a2)[first(&v60)] as u64);
											v87 = eq64(a2, splat64(v85 as u64));
											v88 = bic_r(v60, v87);
											v89 = orr_r(v84, v88);
											v90 = any(&v89);
											if v90 {
												if05a109fe2644e54(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v60, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v94 = fla(cx.fp as u64 + 60928, 352);
												cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 60928), &v60, 352);
												break 'b26;
											} else {
												i2f07fc889701eb37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v60, v81, a1, v85, a3, a5);
												v98 = fla(cx.fp as u64 + 60928, 352);
												cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 60928), &v60, 352);
												break 'b26;
											}
										}
										cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 18944), &v60, 352);
										v102 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v60, v79);
										(v104, v105, v106, v107) = (v60, v102, splat(0u32 as u32), splat64(v17 as u64));
										'l31: loop {
											'b43: {
												v108 = any(&v104);
												if v108 {
													v116 = cne_r(v105, splat(4294967295u32 as u32));
													v117 = and_r(v104, v116);
													v118 = any(&v117);
													if v118 {
														'b55: {
															v121 = i6f3a4c47c92acab0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v117, a0, a1, v105, a2, a3, a5);
															v122 = v121;
															v123 = and_r(v117, v122);
															v124 = any(&v123);
															if v124 {
																'b61: {
																	v128 = ne64(a6, splat64(0u64 as u64));
																	v129 = and_r(v123, v128);
																	v130 = any(&v129);
																	if v130 {
																		(v144, v145, v146) = (v129, splat(0u32 as u32), v107);
																		'l60: loop {
																			'b73: {
																				v147 = any(&v144);
																				if v147 {
																					v163 = clt_r(v145, splat(a4 as u32));
																					v164 = and_r(v144, v163);
																					v165 = any(&v164);
																					if v165 {
																						'b83: {
																							v168 = add_r(a7, v106);
																							v169 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v164, a0, splat(a1 as u32), v105);
																							v170 = fla(cx.fp as u64 + 48896, 80);
																							v171 = (l64(a0)[first(&v164)] as u64);
																							v173 = eq64(a0, splat64(v171 as u64));
																							v174 = bic_r(v164, v173);
																							v175 = any(&v174);
																							if v175 {
																								i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v164, a0, v169);
																								v179 = fla(cx.fp as u64 + 60928, 80);
																								cpyb((cx.fp as u64 + 48896), (cx.fp as u64 + 60928), &v164, 80);
																								break 'b83;
																							} else {
																								i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v164, v171, v169);
																								v183 = fla(cx.fp as u64 + 60928, 80);
																								cpyb((cx.fp as u64 + 48896), (cx.fp as u64 + 60928), &v164, 80);
																								break 'b83;
																							}
																						}
																						v186 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v164, v170, v105, v145);
																						v187 = bsl_w(v164, v186, v146);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v164, a6, v168, v145, v187);
																						v189 = bic_r(v164, v45);
																						v190 = any(&v189);
																						if v190 {
																							v193 = bsl_r(v189, add_r(v145, splat(1u32 as u32)), v145);
																							(v144, v145, v146) = (v189, v193, v187);
																							continue 'l60;
																						} else {
																							v149 = v187;
																							break 'b73;
																						}
																					} else {
																						v149 = v146;
																						break 'b73;
																					}
																				} else {
																					v149 = v146;
																					break 'b73;
																				}
																			}
																			v150 = bic_r(v129, v45);
																			v151 = add_r(a7, v106);
																			v153 = lda_u64(add64(a6, splat64(600u64 as u64)), v150);
																			sta_u32(add64(a6, add64(v153, cat_w(mul_r(splat(4u32 as u32), v151), R([vdupq_n_u32(0); 2])))), v150, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v150, a6, v151, splat((-1i64 as i32) as u32));
																			v140 = v149;
																			break 'b61;
																		}
																	} else {
																		v140 = v107;
																		break 'b61;
																	}
																}
																v142 = bsl_r(v123, add_r(v106, splat(1u32 as u32)), v106);
																(v133, v134) = (v142, v140);
																break 'b55;
															} else {
																(v133, v134) = (v106, v107);
																break 'b55;
															}
														}
														v135 = bic_r(v117, v45);
														v136 = any(&v135);
														if v136 {
															v196 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v135, v79);
															v197 = bsl_r(v135, v196, v105);
															(v104, v105, v106, v107) = (v135, v197, v133, v134);
															continue 'l31;
														} else {
															v110 = v133;
															break 'b43;
														}
													} else {
														v110 = v106;
														break 'b43;
													}
												} else {
													v110 = v106;
													break 'b43;
												}
											}
											v111 = bic_r(v60, v45);
											v112 = bsl_r(v111, v110, splat(0u32 as u32));
											v113 = orr_r(v45, v111);
											(v67, v68) = (v113, v112);
											break 'b10;
										}
									} else {
										(v67, v68) = (v45, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v72 = orr_r(v45, v60);
						(v67, v68) = (v72, splat(0u32 as u32));
						break 'b10;
					} else {
						(v67, v68) = (v45, splat(0u32 as u32));
						break 'b10;
					}
				}
				v69 = bic_r(v46, v67);
				v70 = any(&v69);
				if v70 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v204 = ne64(a6, splat64(0u64 as u64));
							v205 = and_r(v69, v204);
							v206 = any(&v205);
							if v206 {
								(v213, v214) = (v205, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v215 = any(&v213);
										if v215 {
											v229 = clt_r(v214, splat(a4 as u32));
											v230 = and_r(v213, v229);
											v231 = any(&v230);
											if v231 {
												v234 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v230, a2, a3, v214);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v230, a6, a7, v214, v234);
												v236 = bic_r(v230, v67);
												v237 = any(&v236);
												if v237 {
													v241 = bsl_r(v236, add_r(v214, splat(1u32 as u32)), v214);
													(v213, v214) = (v236, v241);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v217 = bic_r(v205, v67);
									v219 = lda_u64(add64(a6, splat64(600u64 as u64)), v217);
									sta_u32(add64(a6, add64(v219, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 2])))), v217, splat((1i64 as i32) as u32));
									ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v217, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v211 = bsl_r(v69, splat(1u32 as u32), v68);
						v51 = v211;
						break 'b5;
					} else {
						if v70 {
							'b34: {
								v244 = fla(cx.fp as u64 + 7424, 352);
								v245 = fla(cx.fp as u64 + 18688, 352);
								v246 = (l64(a0)[first(&v69)] as u64);
								v248 = eq64(a0, splat64(v246 as u64));
								v249 = bic_r(v69, v248);
								v250 = (l64(a2)[first(&v69)] as u64);
								v252 = eq64(a2, splat64(v250 as u64));
								v253 = bic_r(v69, v252);
								v254 = orr_r(v249, v253);
								v255 = any(&v254);
								if v255 {
									if05a109fe2644e54(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v259 = fla(cx.fp as u64 + 60928, 352);
									cpyb((cx.fp as u64 + 18688), (cx.fp as u64 + 60928), &v69, 352);
									break 'b34;
								} else {
									i2f07fc889701eb37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, v246, a1, v250, a3, a5);
									v263 = fla(cx.fp as u64 + 60928, 352);
									cpyb((cx.fp as u64 + 18688), (cx.fp as u64 + 60928), &v69, 352);
									break 'b34;
								}
							}
							cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 18688), &v69, 352);
							v267 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, v244);
							(v269, v270, v271, v272) = (v69, v267, v68, v67);
							'l40: loop {
								'b52: {
									v273 = any(&v269);
									if v273 {
										v281 = cne_r(v270, splat(4294967295u32 as u32));
										v282 = and_r(v269, v281);
										v283 = any(&v282);
										if v283 {
											v286 = i6f3a4c47c92acab0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v282, a0, a1, v270, a2, a3, a4);
											v287 = v286;
											v288 = and_r(v282, v287);
											v289 = bsl_r(v288, splat(0u32 as u32), v271);
											v290 = orr_r(v272, v288);
											v291 = bic_r(v282, v290);
											v292 = any(&v291);
											if v292 {
												v295 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v291, v244);
												v296 = bsl_r(v291, v295, v270);
												(v269, v270, v271, v272) = (v291, v296, v289, v290);
												continue 'l40;
											} else {
												(v275, v276) = (v290, v289);
												break 'b52;
											}
										} else {
											(v275, v276) = (v272, v271);
											break 'b52;
										}
									} else {
										(v275, v276) = (v272, v271);
										break 'b52;
									}
								}
								v277 = bic_r(v69, v275);
								v278 = any(&v277);
								if v278 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v302 = fla(cx.fp as u64 + 30208, 352);
												v303 = (l64(a0)[first(&v277)] as u64);
												v305 = eq64(a0, splat64(v303 as u64));
												v306 = bic_r(v277, v305);
												v307 = (l64(a2)[first(&v277)] as u64);
												v309 = eq64(a2, splat64(v307 as u64));
												v310 = bic_r(v277, v309);
												v311 = orr_r(v306, v310);
												v312 = any(&v311);
												if v312 {
													if05a109fe2644e54(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v277, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v323 = fla(cx.fp as u64 + 60928, 352);
													cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 60928), &v277, 352);
													break 'b74;
												} else {
													i2f07fc889701eb37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v277, v303, a1, v307, a3, a5);
													v327 = fla(cx.fp as u64 + 60928, 352);
													cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 60928), &v277, 352);
													break 'b74;
												}
											}
											cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 30208), &v277, 352);
											v331 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v277, v244);
											(v333, v334, v335, v336) = (v277, v331, splat(0u32 as u32), splat64(v17 as u64));
											'l79: loop {
												v337 = any(&v333);
												if v337 {
													v340 = cne_r(v334, splat(4294967295u32 as u32));
													v341 = and_r(v333, v340);
													v342 = any(&v341);
													if v342 {
														'b109: {
															v345 = i6f3a4c47c92acab0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v341, a0, a1, v334, a2, a3, a5);
															v346 = v345;
															v347 = and_r(v341, v346);
															v348 = any(&v347);
															if v348 {
																'b116: {
																	v352 = ne64(a6, splat64(0u64 as u64));
																	v353 = and_r(v347, v352);
																	v354 = any(&v353);
																	if v354 {
																		(v368, v369, v370) = (v353, splat(0u32 as u32), v336);
																		'l115: loop {
																			'b130: {
																				v371 = any(&v368);
																				if v371 {
																					v387 = clt_r(v369, splat(a4 as u32));
																					v388 = and_r(v368, v387);
																					v389 = any(&v388);
																					if v389 {
																						'b136: {
																							v392 = add_r(a7, v335);
																							v393 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v388, a0, splat(a1 as u32), v334);
																							v394 = fla(cx.fp as u64 + 48896, 80);
																							v395 = (l64(a0)[first(&v388)] as u64);
																							v397 = eq64(a0, splat64(v395 as u64));
																							v398 = bic_r(v388, v397);
																							v399 = any(&v398);
																							if v399 {
																								i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v388, a0, v393);
																								v403 = fla(cx.fp as u64 + 60928, 80);
																								cpyb((cx.fp as u64 + 48896), (cx.fp as u64 + 60928), &v388, 80);
																								break 'b136;
																							} else {
																								i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v388, v395, v393);
																								v407 = fla(cx.fp as u64 + 60928, 80);
																								cpyb((cx.fp as u64 + 48896), (cx.fp as u64 + 60928), &v388, 80);
																								break 'b136;
																							}
																						}
																						v410 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v388, v394, v334, v369);
																						v411 = bsl_w(v388, v410, v370);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v388, a6, v392, v369, v411);
																						v413 = bic_r(v388, v275);
																						v414 = any(&v413);
																						if v414 {
																							v417 = bsl_r(v413, add_r(v369, splat(1u32 as u32)), v369);
																							(v368, v369, v370) = (v413, v417, v411);
																							continue 'l115;
																						} else {
																							v373 = v411;
																							break 'b130;
																						}
																					} else {
																						v373 = v370;
																						break 'b130;
																					}
																				} else {
																					v373 = v370;
																					break 'b130;
																				}
																			}
																			v374 = bic_r(v353, v275);
																			v375 = add_r(a7, v335);
																			v377 = lda_u64(add64(a6, splat64(600u64 as u64)), v374);
																			sta_u32(add64(a6, add64(v377, cat_w(mul_r(splat(4u32 as u32), v375), R([vdupq_n_u32(0); 2])))), v374, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v374, a6, v375, splat((-1i64 as i32) as u32));
																			v364 = v373;
																			break 'b116;
																		}
																	} else {
																		v364 = v336;
																		break 'b116;
																	}
																}
																v366 = bsl_r(v347, add_r(v335, splat(1u32 as u32)), v335);
																(v357, v358) = (v366, v364);
																break 'b109;
															} else {
																(v357, v358) = (v335, v336);
																break 'b109;
															}
														}
														v359 = bic_r(v341, v275);
														v360 = any(&v359);
														if v360 {
															v420 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v359, v244);
															v421 = bsl_r(v359, v420, v334);
															(v333, v334, v335, v336) = (v359, v421, v357, v358);
															continue 'l79;
														} else {
															v316 = v357;
															break 'b82;
														}
													} else {
														v316 = v335;
														break 'b82;
													}
												} else {
													v316 = v335;
													break 'b82;
												}
											}
										} else {
											v314 = idb91565953ba9870(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v277, a0, splat(a1 as u32));
											(v424, v425, v426, v427) = (v277, splat(0u32 as u32), splat(0u32 as u32), splat64(v17 as u64));
											'l70: loop {
												v428 = any(&v424);
												if v428 {
													v431 = clt_r(v425, v314);
													v432 = and_r(v424, v431);
													v433 = any(&v432);
													if v433 {
														'b96: {
															v436 = ic863081afdba2877(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v432, a0, splat(a1 as u32), v425);
															v437 = v436;
															v438 = and_r(v432, v437);
															v439 = any(&v438);
															if v439 {
																'b102: {
																	v443 = ne64(a6, splat64(0u64 as u64));
																	v444 = and_r(v438, v443);
																	v445 = any(&v444);
																	if v445 {
																		(v459, v460, v461) = (v444, splat(0u32 as u32), v427);
																		'l101: loop {
																			'b121: {
																				v462 = any(&v459);
																				if v462 {
																					v478 = clt_r(v460, splat(a4 as u32));
																					v479 = and_r(v459, v478);
																					v480 = any(&v479);
																					if v480 {
																						'b131: {
																							v483 = add_r(a7, v426);
																							v484 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v479, a0, splat(a1 as u32), v425);
																							v485 = fla(cx.fp as u64 + 48896, 80);
																							v486 = (l64(a0)[first(&v479)] as u64);
																							v488 = eq64(a0, splat64(v486 as u64));
																							v489 = bic_r(v479, v488);
																							v490 = any(&v489);
																							if v490 {
																								i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v479, a0, v484);
																								v494 = fla(cx.fp as u64 + 60928, 80);
																								cpyb((cx.fp as u64 + 48896), (cx.fp as u64 + 60928), &v479, 80);
																								break 'b131;
																							} else {
																								i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v479, v486, v484);
																								v498 = fla(cx.fp as u64 + 60928, 80);
																								cpyb((cx.fp as u64 + 48896), (cx.fp as u64 + 60928), &v479, 80);
																								break 'b131;
																							}
																						}
																						v501 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v479, v485, v425, v460);
																						v502 = bsl_w(v479, v501, v461);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v479, a6, v483, v460, v502);
																						v504 = bic_r(v479, v275);
																						v505 = any(&v504);
																						if v505 {
																							v508 = bsl_r(v504, add_r(v460, splat(1u32 as u32)), v460);
																							(v459, v460, v461) = (v504, v508, v502);
																							continue 'l101;
																						} else {
																							v464 = v502;
																							break 'b121;
																						}
																					} else {
																						v464 = v461;
																						break 'b121;
																					}
																				} else {
																					v464 = v461;
																					break 'b121;
																				}
																			}
																			v465 = bic_r(v444, v275);
																			v466 = add_r(a7, v426);
																			v468 = lda_u64(add64(a6, splat64(600u64 as u64)), v465);
																			sta_u32(add64(a6, add64(v468, cat_w(mul_r(splat(4u32 as u32), v466), R([vdupq_n_u32(0); 2])))), v465, splat((-1i64 as i32) as u32));
																			ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v465, a6, v466, splat((-1i64 as i32) as u32));
																			v455 = v464;
																			break 'b102;
																		}
																	} else {
																		v455 = v427;
																		break 'b102;
																	}
																}
																v457 = bsl_r(v438, add_r(v426, splat(1u32 as u32)), v426);
																(v448, v449) = (v457, v455);
																break 'b96;
															} else {
																(v448, v449) = (v426, v427);
																break 'b96;
															}
														}
														v450 = bic_r(v432, v275);
														v451 = any(&v450);
														if v451 {
															v512 = bsl_r(v450, add_r(v425, splat(1u32 as u32)), v425);
															(v424, v425, v426, v427) = (v450, v512, v448, v449);
															continue 'l70;
														} else {
															v316 = v448;
															break 'b82;
														}
													} else {
														v316 = v426;
														break 'b82;
													}
												} else {
													v316 = v426;
													break 'b82;
												}
											}
										}
									}
									'b98: {
										v318 = ne64(a6, splat64(0u64 as u64));
										v319 = and_r(v277, v318);
										v320 = any(&v319);
										if v320 {
											(v520, v521) = (v319, splat(0u32 as u32));
											'l97: loop {
												'b114: {
													v522 = any(&v520);
													if v522 {
														v537 = clt_r(v521, splat(a4 as u32));
														v538 = and_r(v520, v537);
														v539 = any(&v538);
														if v539 {
															v542 = add_r(a7, v316);
															v543 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v538, a2, a3, v521);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v538, a6, v542, v521, v543);
															v545 = bic_r(v538, v275);
															v546 = any(&v545);
															if v546 {
																v550 = bsl_r(v545, add_r(v521, splat(1u32 as u32)), v521);
																(v520, v521) = (v545, v550);
																continue 'l97;
															} else {
																break 'b114;
															}
														} else {
															break 'b114;
														}
													} else {
														break 'b114;
													}
												}
												v524 = bic_r(v319, v275);
												v525 = add_r(a7, v316);
												v527 = lda_u64(add64(a6, splat64(600u64 as u64)), v524);
												sta_u32(add64(a6, add64(v527, cat_w(mul_r(splat(4u32 as u32), v525), R([vdupq_n_u32(0); 2])))), v524, splat((1i64 as i32) as u32));
												ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v524, a6, v525, splat((1i64 as i32) as u32));
												break 'b98;
											}
										} else {
											break 'b98;
										}
									}
									v518 = bsl_r(v277, add_r(v316, splat(1u32 as u32)), v276);
									v51 = v518;
									break 'b5;
								} else {
									v51 = v276;
									break 'b5;
								}
							}
						} else {
							v51 = v68;
							break 'b5;
						}
					}
				} else {
					v51 = v68;
					break 'b5;
				}
			} else {
				v51 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v49 = i7d35d5f05f70822c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, a1, v23, a3, a4, a5, v28, a7);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `rel_create`, called.
pub(super) unsafe fn ib3867d1e4f6041d2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v39: R<2>;
	let mut v37: R<2>;
	let mut v40: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v71: R<2>;
	let mut v78: u32;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v87: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v95: R<2>;
	let mut v99: R<2>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 2304, 4);
			{ let i = words2(iota(0)); stj_u32(v30, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v39 = v30;
			'l3: loop {
				'b9: {
					v40 = any(&v39);
					if v40 {
						v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(4 * r))));
						v57 = clt_r(v55, splat(v25 as u32));
						v58 = and_r(v39, v57);
						v59 = any(&v58);
						if v59 {
							v62 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(4 * r))));
							v63 = add_r(v26, v62);
							{ let i = words2(v63); stj_u64(v58, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v67 = bic_r(v58, v29);
							v68 = any(&v67);
							if v68 {
								v71 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(4 * r))));
								{ let i = words2(iota(0)); stj_u32(v67, add_r(v71, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v39 = v67;
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b14: {
					v42 = add_r(v26, splat(0u32 as u32));
					{ let i = words2(v42); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v46 = add_r(v26, splat(208u32 as u32));
					{ let i = words2(v46); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v52 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
					v53 = (a5 == 4294967295u32);
					if v53 {
						v78 = 0u32;
						break 'b14;
					} else {
						v78 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words2(v26); stj_u16(v30, splat(((v78 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v81 = add_r(v26, splat(32u32 as u32));
					v83 = add64(splat64(a0 as u64), cat_w(v81, R([vdupq_n_u32(0); 2])));
					if v53 {
						v87 = 0u32;
						break 'b17;
					} else {
						v87 = 1u32;
						break 'b17;
					}
				}
				{ let i = words2(v81); stj_u32(v30, splat(v87 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v89 = add_r(v26, splat(40u32 as u32));
				v90 = add_r(v26, splat(256u32 as u32));
				v91 = i0eef6a9b760dde19(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				ibf99996b00f50de3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v89, v90, a3, a4, v91);
				zrob((cx.fp as u64 + 2304), &v30, 4);
				{ let i = words2(iota(0)); stj_u32(v30, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v95 = add_r(v26, splat(72u32 as u32));
				ibf99996b00f50de3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v95, add_r(v90, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v99 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v99;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `merge_open`'s chunk of every lane.
pub(super) unsafe fn ib3a698f21d1038cf(cx: Cx) {
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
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
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u32;
	let mut v125: bool;
	let mut v139: R<2>;
	let mut v136: u32;
	let mut v137: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v140: bool;
	let mut v148: R<2>;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: u32;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v156: u32;
	let mut v150: i32;
	let mut v152: R<2>;
	let mut v180: R<4>;
	let mut v184: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v226: u32;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v227: R<4>;
	let mut v228: u64;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: u32;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v238: R<4>;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v241: R<4>;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v424: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: u32;
	let mut v448: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: R<4>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v261: R<2>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: u32;
	let mut v270: R<4>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v456: R<4>;
	let mut v461: R<2>;
	let mut v462: u32;
	let mut v463: R<2>;
	let mut v459: R<4>;
	let mut v501: R<2>;
	let mut v502: u32;
	let mut v503: R<2>;
	let mut v642: R<4>;
	let mut v643: u64;
	let mut v644: R<2>;
	let mut v645: u32;
	let mut v646: R<2>;
	let mut v647: u32;
	let mut v653: R<4>;
	let mut v654: u64;
	let mut v655: R<2>;
	let mut v656: u32;
	let mut v657: R<2>;
	let mut v658: u32;
	let mut v664: R<4>;
	let mut v665: u64;
	let mut v668: R<4>;
	let mut v669: u64;
	let mut v672: R<4>;
	let mut v673: u64;
	let mut v674: R<4>;
	let mut v675: R<2>;
	let mut v676: u32;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v281: bool;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: u32;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: u32;
	let mut v410: R<2>;
	let mut v479: R<2>;
	let mut v481: R<4>;
	let mut v484: R<4>;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v488: R<4>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v686: R<4>;
	let mut v687: u64;
	let mut v689: u32;
	let mut v691: R<2>;
	let mut v694: R<2>;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: u32;
	let mut v419: u32;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v336: R<2>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v499: bool;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: u32;
	let mut v628: R<2>;
	let mut v699: R<4>;
	let mut v701: u32;
	let mut v702: u64;
	let mut v704: R<4>;
	let mut v705: u64;
	let mut v707: u32;
	let mut v708: R<4>;
	let mut v710: R<4>;
	let mut v714: u64;
	let mut v715: u32;
	let mut v716: bool;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v391: u32;
	let mut v366: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v375: R<4>;
	let mut v379: u32;
	let mut v633: R<4>;
	let mut v634: R<2>;
	let mut v635: u32;
	let mut v636: u32;
	let mut v637: u32;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v552: R<2>;
	let mut v553: u32;
	let mut v554: R<2>;
	let mut v725: R<2>;
	let mut v721: u32;
	let mut v723: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v382: u32;
	let mut v383: u32;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: u32;
	let mut v727: i32;
	let mut v386: u64;
	let mut v387: u32;
	let mut v389: u32;
	let mut v569: R<4>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v609: u32;
	let mut v584: R<4>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v593: R<4>;
	let mut v597: u32;
	let mut v731: R<4>;
	let mut v733: R<4>;
	let mut v402: u32;
	let mut v548: R<4>;
	let mut v549: R<4>;
	let mut v600: u32;
	let mut v601: u32;
	let mut v738: u32;
	let mut v739: bool;
	let mut v604: u64;
	let mut v605: u32;
	let mut v607: u32;
	let mut v747: R<2>;
	let mut v743: u32;
	let mut v745: R<2>;
	let mut v620: u32;
	let mut v749: i32;
	let mut v753: R<4>;
	let mut v755: R<4>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = 0u32;
		v51 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v61 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v57 >= v61)) {
				return;
			} else {
				v66 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v71 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v66 >= v71)) {
					return;
				} else {
					v75 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v80 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v75 >= v80)) {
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
	v85 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v86 = iota(cx.lid0);
	v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v88 = (cx.fp as u64 + 16896);
	v89 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v91 = (cx.fp as u64 + 101376);
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v85);
	if ((v94 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v98 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v94);
			v102 = v10.wrapping_add((((v94.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v105 = v11.wrapping_add(((v94.wrapping_mul(v53) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = v13.wrapping_add(v111);
			v113 = v14.wrapping_add(v111);
			v114 = v85.wrapping_sub(v98);
			v116 = ceq_r(v86, splat(0u32 as u32));
			v117 = any(&v116);
			if v117 {
				'b17: {
					v119 = v41.wrapping_add(0u64);
					v124 = (((v112.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v125 = (v114 >= v124);
					if v125 {
						v139 = splat(if v125 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v136 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v137 = (v136 != 0u32);
							if v137 {
								v148 = splat(if v137 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v144 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v146 = bsl_r(v116, splat(if ((v144 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
								v148 = v146;
								break 'b24;
							}
						}
						v150 = (words2(and_r(v148, splat(1)))[first(&v116)] as i32);
						v152 = bsl_r(v116, splat(if ((v150 != 0)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
						v139 = v152;
						break 'b17;
					}
				}
				'b27: {
					v140 = (words2(v139)[first(&v116)] != 0);
					if v140 {
						v156 = 1u32;
						break 'b27;
					} else {
						v156 = 0u32;
						break 'b27;
					}
				}
				(((v119 as u64)) as *mut u32).write_unaligned(v156);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v130 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v131 = (v130 != 0u32);
		if v131 {
			return;
		} else {
			'b28: {
				v160 = fla(cx.fp as u64 + 29184, 208);
				v161 = fla(cx.fp as u64 + 35840, 208);
				i250a55ad7b21dd60(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v102, v105, false);
				v163 = fla(cx.fp as u64 + 103936, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 103936), &v8, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v8, 208);
				v166 = fla(cx.fp as u64 + 42496, 64);
				v167 = v102.wrapping_add(4u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v168);
				v170 = fla(cx.fp as u64 + 29388, 208);
				v171 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v172 = (((cx.fp as u64 + 29388).wrapping_add(first(&v8) as u64 * 208)) as *const u32).read_unaligned();
				v173 = fla(cx.fp as u64 + 44544, 64);
				v175 = splat(if ((v169 == v169)) { u32::MAX } else { 0 });
				v176 = bic_r(v8, v175);
				v177 = any(&v176);
				if v177 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, splat64(v169 as u64), splat(v172 as u32));
					v180 = fla(cx.fp as u64 + 87552, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 87552), &v8, 64);
					break 'b28;
				} else {
					ic16d842278ce6572(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v169, v172);
					v184 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v184 as u64); 8], &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v8, 64);
				v188 = (((v167 as u64)) as *const u32).read_unaligned();
				v189 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v88, v188);
				v190 = fla(cx.fp as u64 + 84480, 64);
				cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v8, 64);
				v192 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v193 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v194 = fla(cx.fp as u64 + 84508, 64);
				v195 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
				v196 = (((cx.fp as u64 + 84508).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v197 = fla(cx.fp as u64 + 84492, 64);
				v198 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v199 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v199)) {
					(v202, v203, v204, v205, v206, v207, v208) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l31: loop {
						'b49: {
							v209 = add_r(splat(v202 as u32), v86);
							v211 = clt_r(v209, splat(v199 as u32));
							v212 = bic_r(v8, v211);
							v214 = add_r(splat(v196 as u32), mul_r(splat(4u32 as u32), v209));
							v216 = add64(splat64(v193 as u64), cat_w(v214, R([vdupq_n_u32(0); 2])));
							v217 = ld_u32(base_on(&v211, 0u64.wrapping_add((v193 as u64))), ix_on(v211, v214), 1);
							v219 = bsl_r(v212, splat(0u32 as u32), bsl_r(v211, v217, v203));
							v220 = fla(cx.fp as u64 + 91136, 8);
							v221 = and_r(v86, splat(7));
							v222 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-3))));
							v223 = v87.checked_div(8u32).unwrap_or(0);
							if ((v223 <= 1u32)) {
								v238 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
								(v243, v244, v245) = (v219, 1u32, v204);
								'l37: loop {
									v246 = { let v = words2(v243); let l = words2(splat(v244 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v247 = iota(cx.lid0 % 32);
									v249 = cge_r(v247, splat(v244 as u32));
									v250 = bic_r(v8, v249);
									v252 = bsl_r(v250, v243, bsl_r(v249, v246, v245));
									v254 = cge_r(v221, splat(v244 as u32));
									v256 = bsl_r(v254, add_r(v243, v252), v243);
									v257 = v244.wrapping_shl(1u32 as u32);
									if ((v257 < 8u32)) {
										(v243, v244, v245) = (v256, v257, v252);
										continue 'l37;
									} else {
										v261 = { let v = words2(v256); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v261; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
										v263 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v256, v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v266 = fla(cx.fp as u64 + 93956, 8);
										v267 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
										v268 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v268 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v270 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v273, v274, v275, v276) = (v252, v205, v206, v207);
										break 'b49;
									}
								}
							} else {
								v241 = fla(cx.fp as u64 + 94208, 4);
								(v283, v284, v285) = (v219, 1u32, v205);
								'l38: loop {
									v286 = { let v = words2(v283); let l = words2(splat(v284 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v287 = iota(cx.lid0 % 32);
									v289 = cge_r(v287, splat(v284 as u32));
									v290 = bic_r(v8, v289);
									v292 = bsl_r(v290, v283, bsl_r(v289, v286, v285));
									v294 = cge_r(v221, splat(v284 as u32));
									v296 = bsl_r(v294, add_r(v283, v292), v283);
									v297 = v284.wrapping_shl(1u32 as u32);
									if ((v297 < 8u32)) {
										(v283, v284, v285) = (v296, v297, v292);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<2> = v296; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
											v303 = ceq_r(v221, splat(7u32 as u32));
											v304 = any(&v303);
											if v304 {
												v308 = add64(splat64(v41 as u64), mul64(cat_w(v222, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v309 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(v222); stj_u32(v303, v309, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v223 <= 8u32)) {
												v317 = clt_r(v221, splat(v223 as u32));
												v318 = bic_r(v8, v317);
												v322 = ld_u32(base_on(&v317, 0u64.wrapping_add((v41 as u64))), ix_on(v317, v221), 4);
												v324 = bsl_r(v318, splat(0u32 as u32), bsl_r(v317, v322, v206));
												(v334, v335, v336) = (v324, 1u32, v207);
												'l73: loop {
													v337 = { let v = words2(v334); let l = words2(splat(v335 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v339 = cge_r(v287, splat(v335 as u32));
													v340 = bic_r(v8, v339);
													v342 = bsl_r(v340, v334, bsl_r(v339, v337, v336));
													v344 = cge_r(v221, splat(v335 as u32));
													v346 = bsl_r(v344, add_r(v334, v342), v334);
													v347 = v335.wrapping_shl(1u32 as u32);
													if ((v347 < 8u32)) {
														(v334, v335, v336) = (v346, v347, v342);
														continue 'l73;
													} else {
														v351 = fla(cx.fp as u64 + 93952, 8);
														v352 = sub_r(v346, v324);
														v354 = { let v = words2(v352); let l = words2(and_r(v222, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v355 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v354, v355), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v359 = fla(cx.fp as u64 + 93956, 8);
														v360 = { let v = words2(v346); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v360, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v327, v328) = (v324, v342);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v117 {
														'b94: {
															if v117 {
																if ((0u32 < v223)) {
																	(v382, v383) = (0u32, 0u32);
																	'l101: loop {
																		v386 = v41.wrapping_add((((v382 as u64)).wrapping_mul(4u64)));
																		v387 = (((v386 as u64)) as *const u32).read_unaligned();
																		(((v386 as u64)) as *mut u32).write_unaligned(v383);
																		v389 = v383.wrapping_add(v387);
																		if v117 {
																			v402 = v382.wrapping_add(1u32);
																			if v117 {
																				if ((v402 < v223)) {
																					(v382, v383) = (v402, v389);
																					continue 'l101;
																				} else {
																					v391 = v389;
																					break 'b94;
																				}
																			} else {
																				v391 = v389;
																				break 'b94;
																			}
																		} else {
																			v391 = v389;
																			break 'b94;
																		}
																	}
																} else {
																	v391 = 0u32;
																	break 'b94;
																}
															} else {
																v391 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v391);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v366 = fla(cx.fp as u64 + 93952, 8);
												v370 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v222, 4);
												v371 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v370, v371), v219), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v375 = fla(cx.fp as u64 + 93956, 8);
												v379 = (((v41.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v379 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v327, v328) = (v206, v207);
												break 'b91;
											}
										}
										v330 = fla(cx.fp as u64 + 93952, 8);
										v331 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v273, v274, v275, v276) = (v204, v292, v327, v328);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v277 = fla(cx.fp as u64 + 95232, 8);
							v278 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v8, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v8, 8);
							v281 = any(&v211);
							if v281 {
								v410 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words2(v214); stj_u32(v211, add_r(splat(v208 as u32), v410), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v415 = fla(cx.fp as u64 + 91140, 8);
						v416 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v417 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v418 = v208.wrapping_add(v417);
						v419 = v202.wrapping_add(v87);
						if ((v419 < v199)) {
							(v202, v203, v204, v205, v206, v207, v208) = (v419, v219, v273, v274, v275, v276, v418);
							continue 'l31;
						} else {
							v226 = v418;
							break 'b32;
						}
					}
				} else {
					v226 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v227 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v228 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v229 = fla(cx.fp as u64 + 84512, 64);
				v230 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
				v231 = (((cx.fp as u64 + 84512).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v232 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v233 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v233)) {
					(v424, v425, v426, v427, v428, v429, v430) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l39: loop {
						'b67: {
							v431 = add_r(splat(v424 as u32), v86);
							v433 = clt_r(v431, splat(v233 as u32));
							v434 = bic_r(v8, v433);
							v436 = add_r(splat(v231 as u32), mul_r(splat(4u32 as u32), v431));
							v438 = add64(splat64(v228 as u64), cat_w(v436, R([vdupq_n_u32(0); 2])));
							v439 = ld_u32(base_on(&v433, 0u64.wrapping_add((v228 as u64))), ix_on(v433, v436), 1);
							v441 = bsl_r(v434, splat(0u32 as u32), bsl_r(v433, v439, v425));
							v442 = fla(cx.fp as u64 + 91136, 8);
							v443 = and_r(v86, splat(7));
							v444 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-3))));
							v445 = v87.checked_div(8u32).unwrap_or(0);
							if ((v445 <= 1u32)) {
								v456 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
								(v461, v462, v463) = (v441, 1u32, v426);
								'l52: loop {
									v464 = { let v = words2(v461); let l = words2(splat(v462 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v465 = iota(cx.lid0 % 32);
									v467 = cge_r(v465, splat(v462 as u32));
									v468 = bic_r(v8, v467);
									v470 = bsl_r(v468, v461, bsl_r(v467, v464, v463));
									v472 = cge_r(v443, splat(v462 as u32));
									v474 = bsl_r(v472, add_r(v461, v470), v461);
									v475 = v462.wrapping_shl(1u32 as u32);
									if ((v475 < 8u32)) {
										(v461, v462, v463) = (v474, v475, v470);
										continue 'l52;
									} else {
										v479 = { let v = words2(v474); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v479; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
										v481 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v474, v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v484 = fla(cx.fp as u64 + 93956, 8);
										v485 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
										v486 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v486 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v488 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v491, v492, v493, v494) = (v470, v427, v428, v429);
										break 'b67;
									}
								}
							} else {
								v459 = fla(cx.fp as u64 + 94208, 4);
								(v501, v502, v503) = (v441, 1u32, v427);
								'l53: loop {
									v504 = { let v = words2(v501); let l = words2(splat(v502 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v505 = iota(cx.lid0 % 32);
									v507 = cge_r(v505, splat(v502 as u32));
									v508 = bic_r(v8, v507);
									v510 = bsl_r(v508, v501, bsl_r(v507, v504, v503));
									v512 = cge_r(v443, splat(v502 as u32));
									v514 = bsl_r(v512, add_r(v501, v510), v501);
									v515 = v502.wrapping_shl(1u32 as u32);
									if ((v515 < 8u32)) {
										(v501, v502, v503) = (v514, v515, v510);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<2> = v514; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
											v521 = ceq_r(v443, splat(7u32 as u32));
											v522 = any(&v521);
											if v522 {
												v526 = add64(splat64(v41 as u64), mul64(cat_w(v444, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v527 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(v444); stj_u32(v521, v527, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b111: {
											if ((v445 <= 8u32)) {
												v535 = clt_r(v443, splat(v445 as u32));
												v536 = bic_r(v8, v535);
												v540 = ld_u32(base_on(&v535, 0u64.wrapping_add((v41 as u64))), ix_on(v535, v443), 4);
												v542 = bsl_r(v536, splat(0u32 as u32), bsl_r(v535, v540, v428));
												(v552, v553, v554) = (v542, 1u32, v429);
												'l97: loop {
													v555 = { let v = words2(v552); let l = words2(splat(v553 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v557 = cge_r(v505, splat(v553 as u32));
													v558 = bic_r(v8, v557);
													v560 = bsl_r(v558, v552, bsl_r(v557, v555, v554));
													v562 = cge_r(v443, splat(v553 as u32));
													v564 = bsl_r(v562, add_r(v552, v560), v552);
													v565 = v553.wrapping_shl(1u32 as u32);
													if ((v565 < 8u32)) {
														(v552, v553, v554) = (v564, v565, v560);
														continue 'l97;
													} else {
														v569 = fla(cx.fp as u64 + 93952, 8);
														v570 = sub_r(v564, v542);
														v572 = { let v = words2(v570); let l = words2(and_r(v444, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v573 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v572, v573), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v577 = fla(cx.fp as u64 + 93956, 8);
														v578 = { let v = words2(v564); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v578, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v545, v546) = (v542, v560);
														break 'b111;
													}
												}
											} else {
												'b106: {
													if v117 {
														'b114: {
															if v117 {
																if ((0u32 < v445)) {
																	(v600, v601) = (0u32, 0u32);
																	'l118: loop {
																		v604 = v41.wrapping_add((((v600 as u64)).wrapping_mul(4u64)));
																		v605 = (((v604 as u64)) as *const u32).read_unaligned();
																		(((v604 as u64)) as *mut u32).write_unaligned(v601);
																		v607 = v601.wrapping_add(v605);
																		if v117 {
																			v620 = v600.wrapping_add(1u32);
																			if v117 {
																				if ((v620 < v445)) {
																					(v600, v601) = (v620, v607);
																					continue 'l118;
																				} else {
																					v609 = v607;
																					break 'b114;
																				}
																			} else {
																				v609 = v607;
																				break 'b114;
																			}
																		} else {
																			v609 = v607;
																			break 'b114;
																		}
																	}
																} else {
																	v609 = 0u32;
																	break 'b114;
																}
															} else {
																v609 = 0u32;
																break 'b114;
															}
														}
														(((v41.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v609);
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v584 = fla(cx.fp as u64 + 93952, 8);
												v588 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v444, 4);
												v589 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v588, v589), v441), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v593 = fla(cx.fp as u64 + 93956, 8);
												v597 = (((v41.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v597 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v545, v546) = (v428, v429);
												break 'b111;
											}
										}
										v548 = fla(cx.fp as u64 + 93952, 8);
										v549 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v491, v492, v493, v494) = (v426, v510, v545, v546);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v495 = fla(cx.fp as u64 + 95232, 8);
							v496 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v8, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v8, 8);
							v499 = any(&v433);
							if v499 {
								v628 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words2(v436); stj_u32(v433, add_r(splat(v430 as u32), v628), |j| ((0u64.wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v633 = fla(cx.fp as u64 + 91140, 8);
						v634 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v635 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v636 = v430.wrapping_add(v635);
						v637 = v424.wrapping_add(v87);
						if ((v637 < v233)) {
							(v424, v425, v426, v427, v428, v429, v430) = (v637, v441, v491, v492, v493, v494, v636);
							continue 'l39;
						} else {
							v448 = v636;
							break 'b40;
						}
					}
				} else {
					v448 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v449 = cne_r(v86, splat(0u32 as u32));
				v450 = v449;
				v451 = bic_r(v8, v450);
				v452 = any(&v451);
				if v452 {
					v642 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v643 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v644 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
					v645 = (((cx.fp as u64 + 84508).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					v646 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v647 = (((cx.fp as u64 + 84492).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v643.wrapping_add(((v645.wrapping_add(4u32.wrapping_mul(v647)) as u64))) as u64)) as *mut u32).write_unaligned(v226);
					v653 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v654 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v655 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
					v656 = (((cx.fp as u64 + 84512).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					v657 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v658 = (((cx.fp as u64 + 84492).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v654.wrapping_add(((v656.wrapping_add(4u32.wrapping_mul(v658)) as u64))) as u64)) as *mut u32).write_unaligned(v448);
					v664 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v665 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					(((v665.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v226);
					v668 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v669 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					(((v669.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v448);
					v672 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v673 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v674 = fla(cx.fp as u64 + 84528, 64);
					v675 = ld_u32(((cx.fp as u64 + 84528)) as *const u8, iota(0), 64);
					v676 = (((cx.fp as u64 + 84528).wrapping_add(first(&v451) as u64 * 64)) as *const u32).read_unaligned();
					(((v673.wrapping_add(((v676.wrapping_add(4u32.wrapping_mul(v226)) as u64))) as u64)) as *mut u32).write_unaligned(v448);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v452 {
					cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v451, 64);
					v686 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v687 = (((cx.fp as u64 + 84480).wrapping_add(first(&v451) as u64 * 64)) as *const u64).read_unaligned();
					v689 = (((v687.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v691 = bsl_r(v451, splat(if ((v689 != 0u32)) { u32::MAX } else { 0 }), v449);
					v694 = v691;
					break 'b70;
				} else {
					v694 = v449;
					break 'b70;
				}
			}
			v695 = v694;
			v696 = bic_r(v8, v695);
			v697 = any(&v696);
			if v697 {
				'b100: {
					v699 = fla(cx.fp as u64 + 46848, 104);
					v701 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v702 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v88, v701);
					cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v696, 64);
					v704 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v705 = (((cx.fp as u64 + 84480).wrapping_add(first(&v696) as u64 * 64)) as *const u64).read_unaligned();
					v707 = (((v705.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v708 = fla(cx.fp as u64 + 50176, 104);
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, splat64(v702 as u64), v160, splat(v707 as u32));
					v710 = fla(cx.fp as u64 + 110080, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 110080), &v696, 104);
					cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v696, 104);
					ibd66ca2788efe0a1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v166, v189, v699, 2u32, v113);
					v714 = v113.wrapping_add(360u64);
					v715 = (((v714 as u64)) as *const u32).read_unaligned();
					v716 = (v715 != 0u32);
					if v716 {
						v725 = splat(if v716 { u32::MAX } else { 0 });
						break 'b100;
					} else {
						v721 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v723 = bsl_r(v696, splat(if ((v721 != 0u32)) { u32::MAX } else { 0 }), splat(if v716 { u32::MAX } else { 0 }));
						v725 = v723;
						break 'b100;
					}
				}
				'b115: {
					v727 = (words2(and_r(v725, splat(1)))[first(&v696)] as i32);
					if ((!((v727 != 0)))) {
						v731 = fla(cx.fp as u64 + 53504, 472);
						i2ff0257d6ffa9a20(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
						v733 = fla(cx.fp as u64 + 121344, 472);
						cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 121344), &v696, 472);
						i215b5aee3e2a30a0(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v189, v731, v113);
						break 'b115;
					} else {
						break 'b115;
					}
				}
				'b125: {
					v738 = (((v714 as u64)) as *const u32).read_unaligned();
					v739 = (v738 != 0u32);
					if v739 {
						v747 = splat(if v739 { u32::MAX } else { 0 });
						break 'b125;
					} else {
						v743 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v745 = bsl_r(v696, splat(if ((v743 != 0u32)) { u32::MAX } else { 0 }), splat(if v739 { u32::MAX } else { 0 }));
						v747 = v745;
						break 'b125;
					}
				}
				v749 = (words2(and_r(v747, splat(1)))[first(&v696)] as i32);
				if ((!((v749 != 0)))) {
					v753 = fla(cx.fp as u64 + 68608, 472);
					i2ff0257d6ffa9a20(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, splat64(v189 as u64));
					v755 = fla(cx.fp as u64 + 121344, 472);
					cpyb((cx.fp as u64 + 68608), (cx.fp as u64 + 121344), &v696, 472);
					i2760f98daeb22064(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v696, v160, v189, v753, v113);
					return;
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `merge_encplan_items_inner`, called.
pub(super) unsafe fn ib3caf23bdd59fdba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i7393c226b68f9eae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_cost`, called.
pub(super) unsafe fn ib4327c30f88ac589(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

