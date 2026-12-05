//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `cache_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a9d3e5bddec47bb(cx: Cx, k: R<2>, a0: R<2>, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v39: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 2]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<2, 4>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = iff17553a6dcc2a7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b11162b33ac0135(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b814e4c86161923(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v124: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v141: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v136: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v167: bool;
	let mut v199: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<4>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v223: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v249: R<4>;
	let mut v211: R<4>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v268: R<4>;
	let mut v250: bool;
	let mut v259: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v283: R<4>;
	let mut v287: R<4>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<4>;
	let mut v331: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v343: R<4>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v366: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v382: R<4>;
	let mut v386: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v419: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v356: R<4>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v435: bool;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v445: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v455: R<2>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v481: R<4>;
	let mut v485: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v495: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<4>;
	let mut v510: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v522: R<4>;
	let mut v525: R<4>;
	let mut v530: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v545: R<4>;
	let mut v549: R<4>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v559: R<4>;
	let mut v562: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v33 = (l64(a0)[first(&v8) & 7] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v8, v35);
		v37 = any(&v36);
		if v37 {
			v39 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v42 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v8);
			v46 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
			v51 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v55 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v46, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
			v59 = cne_r(and_r(ge64(v47, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v60 = bic_r(v8, v59);
			v61 = bsl_w(v60, v55, splat64(18446744073709551615u64 as u64));
			v65 = cne_r(and_r(ceq_r(v42, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
			v66 = and_r(v8, v65);
			v67 = bic_r(v8, v65);
			v68 = bsl_w(v66, v51, splat64(0u64 as u64));
			v69 = any(&v67);
			if v69 {
				'b8: {
					v75 = add_r(a1, splat(48u32 as u32));
					v78 = lda_u32(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 2]))), v67);
					v80 = v78;
					v81 = (18446744073709551608u64 as u32);
					v82 = and_r(v75, splat(v81 as u32));
					v85 = bsl_r(v67, add_r(v82, mul_r(v80, splat(8u32 as u32))), splat(0u32 as u32));
					v89 = cne_r(and_r(ceq_r(v42, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v90 = and_r(v67, v89);
					v91 = bic_r(v67, v89);
					v92 = any(&v90);
					if v92 {
						v95 = mul64(v39, v47);
						v97 = lo::<2, 4>(shr64(v95, (6u64 as u32) % 64));
						v99 = and_r((lo::<2, 4>(v95)), splat(63u32 as u32));
						v101 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v104 = lda_u64(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v90);
						v108 = lda_u64(add64(a0, cat_w(add_r(v101, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
						v111 = shrv64(v104, and_r(lo::<2, 4>(cat_w(and_r(v99, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v112 = shl64(v108, (1u64 as u32) % 64);
						v120 = bsl_w(v90, add64(v51, and_r(orr_r(v111, shlv64(v112, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v99), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
						v123 = v120;
						break 'b8;
					} else {
						v123 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				'b13: {
					v124 = any(&v91);
					if v124 {
						'b16: {
							v129 = cne_r(and_r(ceq_r(v42, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v130 = and_r(v91, v129);
							v131 = bic_r(v91, v129);
							v132 = any(&v130);
							if v132 {
								'b17: {
									v141 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
									v145 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
									v146 = bsl_w(v130, v145, splat64(0u64 as u64));
									v149 = sar64(v141, ((16i64 as i64) as u32) % 64);
									v150 = and_r(v141, splat64(65535u64 as u64));
									v151 = mul64(v39, v149);
									v155 = bsl_w(v130, add64(v151, shr64(mul64(v39, v150), (16u64 as u32) % 64)), splat64(0u64 as u64));
									v157 = and_r(eq64(v47, splat64(0u64 as u64)), splat(1));
									v159 = bsl_w(v130, mul64(v39, v47), splat64(0u64 as u64));
									v161 = cne_r(v157, splat((0i64 as i32) as u32));
									v162 = bic_r(v130, v161);
									v163 = any(&v162);
									if v163 {
										v170 = lo::<2, 4>(shr64(v159, (6u64 as u32) % 64));
										v172 = and_r((lo::<2, 4>(v159)), splat(63u32 as u32));
										v174 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v177 = lda_u64(add64(a0, cat_w(v174, R([vdupq_n_u32(0); 2]))), v162);
										v181 = lda_u64(add64(a0, cat_w(add_r(v174, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
										v184 = shrv64(v177, and_r(lo::<2, 4>(cat_w(and_r(v172, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v185 = shl64(v181, (1u64 as u32) % 64);
										v192 = bsl_w(v162, and_r(orr_r(v184, shlv64(v185, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v172), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61), splat64(0u64 as u64));
										v195 = v192;
										break 'b17;
									} else {
										v195 = splat64(0u64 as u64);
										break 'b17;
									}
								}
								v199 = bsl_w(v130, add64(add64(add64(v51, v155), v146), v195), splat64(0u64 as u64));
								v166 = v199;
								break 'b16;
							} else {
								v166 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						'b22: {
							v167 = any(&v131);
							if v167 {
								'b25: {
									v204 = cne_r(and_r(ceq_r(v42, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
									v205 = and_r(v131, v204);
									v206 = bic_r(v131, v204);
									v207 = any(&v205);
									if v207 {
										'b27: {
											v216 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v218 = bsl_w(v205, cat_w(v216, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
											v223 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v218)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v227 = cne_r(and_r(ge64(v218, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v228 = bic_r(v205, v227);
											v230 = bsl_w(v205, bsl_w(v228, v223, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v234 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v235 = cat_w(v234, R([vdupq_n_u32(0); 2]));
											v236 = add_r(a1, splat(56u32 as u32));
											v239 = lda_u32(add64(a0, cat_w(v236, R([vdupq_n_u32(0); 2]))), v205);
											v241 = v239;
											v242 = and_r(v236, splat(v81 as u32));
											v245 = bsl_r(v205, add_r(v242, mul_r(v241, splat(8u32 as u32))), splat(0u32 as u32));
											v246 = bsl_w(v205, v235, splat64(0u64 as u64));
											if v207 {
												(v252, v253, v254, v255, v256, v257) = (v205, v246, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v12);
												'l26: loop {
													'b37: {
														v259 = bsl_w(v252, sub64(v253, v254), v255);
														v263 = cne_r(and_r(lt64(splat64(1u64 as u64), v259), splat(1)), splat((0i64 as i32) as u32));
														v264 = and_r(v252, v263);
														v265 = bic_r(v252, v263);
														v266 = any(&v264);
														if v266 {
															v273 = add64(v254, shr64(v259, (1u64 as u32) % 64));
															v274 = mul64(v273, v218);
															v276 = lo::<2, 4>(shr64(v274, (6u64 as u32) % 64));
															v278 = and_r((lo::<2, 4>(v274)), splat(63u32 as u32));
															v280 = add_r(v245, R(core::array::from_fn(|r| vshlq_u32(v276.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
															v283 = lda_u64(add64(a0, cat_w(v280, R([vdupq_n_u32(0); 2]))), v264);
															v287 = lda_u64(add64(a0, cat_w(add_r(v280, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
															v290 = shrv64(v283, and_r(lo::<2, 4>(cat_w(and_r(v278, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
															v291 = shl64(v287, (1u64 as u32) % 64);
															v301 = cne_r(and_r(ge64(v39, and_r(orr_r(v290, shlv64(v291, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v278), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v230)), splat(1)), splat((0i64 as i32) as u32));
															v302 = bic_r(v264, v301);
															v303 = bsl_w(v302, v254, v273);
															v304 = bsl_w(v302, v273, v253);
															v305 = bsl_w(v264, v303, v254);
															v306 = bsl_w(v264, v304, v253);
															(v309, v310) = (v305, v306);
															break 'b37;
														} else {
															(v309, v310) = (v254, v253);
															break 'b37;
														}
													}
													v311 = bsl_w(v265, v309, v256);
													v312 = orr_r(v257, v265);
													v313 = bic_r(v252, v312);
													v314 = any(&v313);
													if v314 {
														(v252, v253, v254, v255, v256, v257) = (v313, v310, v309, v259, v311, v312);
														continue 'l26;
													} else {
														v268 = v311;
														break 'b27;
													}
												}
											} else {
												v268 = splat64(0u64 as u64);
												break 'b27;
											}
										}
										if v207 {
											v318 = mul64(v268, v47);
											v320 = lo::<2, 4>(shr64(v318, (6u64 as u32) % 64));
											v322 = and_r((lo::<2, 4>(v318)), splat(63u32 as u32));
											v324 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v327 = lda_u64(add64(a0, cat_w(v324, R([vdupq_n_u32(0); 2]))), v205);
											v331 = lda_u64(add64(a0, cat_w(add_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v334 = shrv64(v327, and_r(lo::<2, 4>(cat_w(and_r(v322, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v335 = shl64(v331, (1u64 as u32) % 64);
											v343 = bsl_w(v205, add64(v51, and_r(orr_r(v334, shlv64(v335, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v322), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
											v249 = v343;
											break 'b25;
										} else {
											v249 = splat64(0u64 as u64);
											break 'b25;
										}
									} else {
										v249 = splat64(0u64 as u64);
										break 'b25;
									}
								}
								'b36: {
									v250 = any(&v206);
									if v250 {
										'b38: {
											v349 = cne_r(and_r(ceq_r(v42, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
											v350 = and_r(v206, v349);
											v351 = bic_r(v206, v349);
											v352 = any(&v350);
											if v352 {
												v361 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v362 = cat_w(v361, R([vdupq_n_u32(0); 2]));
												v366 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v361, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v370 = cne_r(and_r(ge64(v362, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v371 = bic_r(v350, v370);
												v372 = bsl_w(v371, v366, splat64(18446744073709551615u64 as u64));
												v373 = mul64(v39, v362);
												v375 = lo::<2, 4>(shr64(v373, (6u64 as u32) % 64));
												v377 = and_r((lo::<2, 4>(v373)), splat(63u32 as u32));
												v379 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v375.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v382 = lda_u64(add64(a0, cat_w(v379, R([vdupq_n_u32(0); 2]))), v350);
												v386 = lda_u64(add64(a0, cat_w(add_r(v379, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v389 = shrv64(v382, and_r(lo::<2, 4>(cat_w(and_r(v377, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v390 = shl64(v386, (1u64 as u32) % 64);
												v396 = and_r(orr_r(v389, shlv64(v390, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v377), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v372);
												v397 = add_r(a1, splat(56u32 as u32));
												v400 = lda_u32(add64(a0, cat_w(v397, R([vdupq_n_u32(0); 2]))), v350);
												v402 = v400;
												v403 = and_r(v397, splat(v81 as u32));
												v405 = add_r(v403, mul_r(v402, splat(8u32 as u32)));
												v406 = mul64(v396, v47);
												v408 = lo::<2, 4>(shr64(v406, (6u64 as u32) % 64));
												v410 = and_r((lo::<2, 4>(v406)), splat(63u32 as u32));
												v412 = add_r(v405, R(core::array::from_fn(|r| vshlq_u32(v408.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v415 = lda_u64(add64(a0, cat_w(v412, R([vdupq_n_u32(0); 2]))), v350);
												v419 = lda_u64(add64(a0, cat_w(add_r(v412, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v422 = shrv64(v415, and_r(lo::<2, 4>(cat_w(and_r(v410, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v423 = shl64(v419, (1u64 as u32) % 64);
												v431 = bsl_w(v350, add64(v51, and_r(orr_r(v422, shlv64(v423, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v410), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
												v434 = v431;
												break 'b38;
											} else {
												v434 = splat64(0u64 as u64);
												break 'b38;
											}
										}
										'b43: {
											v435 = any(&v351);
											if v435 {
												v440 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v441 = cat_w(v440, R([vdupq_n_u32(0); 2]));
												v445 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v440, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v449 = cne_r(and_r(ge64(v441, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v450 = bic_r(v351, v449);
												v451 = bsl_w(v450, v445, splat64(18446744073709551615u64 as u64));
												v455 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v456 = cat_w(v455, R([vdupq_n_u32(0); 2]));
												v457 = add_r(a1, splat(56u32 as u32));
												v460 = lda_u32(add64(a0, cat_w(v457, R([vdupq_n_u32(0); 2]))), v351);
												v462 = v460;
												v463 = and_r(v457, splat(v81 as u32));
												v465 = add_r(v463, mul_r(v462, splat(8u32 as u32)));
												v470 = shl64(add64(shr64(add64(mul64(v456, v47), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v471 = shr64(v39, (7u64 as u32) % 64);
												v472 = mul64(v471, v47);
												v474 = lo::<2, 4>(shr64(v472, (6u64 as u32) % 64));
												v476 = and_r((lo::<2, 4>(v472)), splat(63u32 as u32));
												v478 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v474.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v481 = lda_u64(add64(a0, cat_w(v478, R([vdupq_n_u32(0); 2]))), v351);
												v485 = lda_u64(add64(a0, cat_w(add_r(v478, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v488 = shrv64(v481, and_r(lo::<2, 4>(cat_w(and_r(v476, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v489 = shl64(v485, (1u64 as u32) % 64);
												v495 = and_r(orr_r(v488, shlv64(v489, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v476), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61);
												v497 = add64(v470, mul64(v471, v441));
												v499 = lo::<2, 4>(shr64(v497, (6u64 as u32) % 64));
												v501 = and_r((lo::<2, 4>(v497)), splat(63u32 as u32));
												v503 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v499.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v506 = lda_u64(add64(a0, cat_w(v503, R([vdupq_n_u32(0); 2]))), v351);
												v510 = lda_u64(add64(a0, cat_w(add_r(v503, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v513 = shrv64(v506, and_r(lo::<2, 4>(cat_w(and_r(v501, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v514 = shl64(v510, (1u64 as u32) % 64);
												v520 = and_r(orr_r(v513, shlv64(v514, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v501), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v451);
												v521 = and_r(v520, splat64(127u64 as u64));
												v522 = shr64(v520, (7u64 as u32) % 64);
												v525 = add64(v522, mul64(and_r(v39, splat64(127u64 as u64)), v521));
												v530 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v521)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v534 = cne_r(and_r(ge64(v521, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v535 = bic_r(v351, v534);
												v536 = bsl_w(v535, v530, splat64(18446744073709551615u64 as u64));
												v538 = lo::<2, 4>(shr64(v525, (6u64 as u32) % 64));
												v540 = and_r((lo::<2, 4>(v525)), splat(63u32 as u32));
												v542 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v538.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v545 = lda_u64(add64(a0, cat_w(v542, R([vdupq_n_u32(0); 2]))), v351);
												v549 = lda_u64(add64(a0, cat_w(add_r(v542, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v552 = shrv64(v545, and_r(lo::<2, 4>(cat_w(and_r(v540, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v553 = shl64(v549, (1u64 as u32) % 64);
												v559 = and_r(orr_r(v552, shlv64(v553, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v540), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v536);
												v562 = bsl_w(v351, add64(add64(v51, v495), v559), v434);
												v565 = v562;
												break 'b43;
											} else {
												v565 = v434;
												break 'b43;
											}
										}
										v566 = bsl_w(v206, v565, v249);
										v355 = v566;
										break 'b36;
									} else {
										v355 = v249;
										break 'b36;
									}
								}
								v356 = bsl_w(v131, v355, v166);
								v210 = v356;
								break 'b22;
							} else {
								v210 = v166;
								break 'b22;
							}
						}
						v211 = bsl_w(v91, v210, v123);
						v135 = v211;
						break 'b13;
					} else {
						v135 = v123;
						break 'b13;
					}
				}
				v136 = bsl_w(v67, v135, v68);
				v73 = v136;
				break 'b5;
			} else {
				v73 = v68;
				break 'b5;
			}
		} else {
			v71 = if899aef3f6f337a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v33, a1, a2);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b8d8203c40fde2d(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i091563bef915cc15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2bfeeab485e24674(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c1933eb29735edb(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v49: R<4>;
	let mut v56: bool;
	let mut v51: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v58: R<4>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v81: R<2>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a1)[first(&v2) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b7: {
				v26 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v30 = lda_u32(add64(a1, cat_w(add_r(v26, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v31 = add_r(v26, splat(8u32 as u32));
				v35 = lda_u8(add64(a1, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v37 = iddce9756a490d29d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v35);
				v39 = cgt_r(v30, splat(1u32 as u32));
				v40 = and_r(v2, v39);
				v41 = any(&v40);
				if v41 {
					(v53, v54, v55) = (v40, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
					'l6: loop {
						'b12: {
							v56 = any(&v53);
							if v56 {
								v64 = clt_r(v54, v30);
								v65 = and_r(v53, v64);
								v66 = any(&v65);
								if v66 {
									v72 = lda_u8(add64(a1, cat_w(add_r(v31, v54), R([vdupq_n_u32(0); 2]))), v65);
									v74 = iddce9756a490d29d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, a0, a3, v72);
									v76 = i6707d5b2d76dc0e7(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, 0u64, 0u32, v55, v74);
									v77 = bsl_w(v65, v76, v55);
									if v66 {
										v81 = bsl_r(v65, add_r(v54, splat(1u32 as u32)), v54);
										(v53, v54, v55) = (v65, v81, v77);
										continue 'l6;
									} else {
										v58 = v77;
										break 'b12;
									}
								} else {
									v58 = v55;
									break 'b12;
								}
							} else {
								v58 = v55;
								break 'b12;
							}
						}
						v59 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v40, 0u64, 0u32, v58, 24301u64);
						v61 = bsl_w(v40, v59, v37);
						v49 = v61;
						break 'b7;
					}
				} else {
					v49 = v37;
					break 'b7;
				}
			}
			v51 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v49);
			v45 = v51;
			break 'b5;
		} else {
			v43 = i9966805e3ece3213(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, v18, a2, a3);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `i128_max`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c22f8adf0b76c97(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64).wrapping_add(3328);
		if v15 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v8;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64).wrapping_add(3336);
		if v15 {
			v29 = v7;
			break 'b11;
		} else {
			v29 = v5;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(4096);
	core::ptr::copy((v16 as u64) as *const u8, (v31 as u64) as *mut u8, 16);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v31 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c2bb3d838e8379c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v6 = fla((cx.fp as u64).wrapping_add(7424), 144);
		v7 = fla((cx.fp as u64).wrapping_add(12032), 144);
		i631c46d01b5fcbed(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = fla((cx.fp as u64).wrapping_add(31744), 144);
		cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(31744), &v0, 144);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(12032), &v0, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = fla((cx.fp as u64).wrapping_add(7560), 144);
		v16 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
		v17 = v16;
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla((cx.fp as u64).wrapping_add(7552), 144);
			v22 = ld_u32(((cx.fp as u64).wrapping_add(7552)) as *const u8, iota(0), 144);
			v23 = fla((cx.fp as u64).wrapping_add(7532), 144);
			v24 = ld_u32(((cx.fp as u64).wrapping_add(7532)) as *const u8, iota(0), 144);
			v27 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v18, v22), 1);
			v29 = clt_r(v27, v24);
			v30 = bic_r(v18, v29);
			v32 = bsl_r(v18, bsl_r(v30, splat(0u32 as u32), v24), splat(0u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `po_waits_on`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c4b516d480b8731(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: bool, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v26: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v132: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<2>;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	(v18, v19, v20, v21) = (v4, splat(0u32 as u32), v13, splat(if v16 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = lda_u32(add64(a1, splat64(52u64 as u64)), v18);
				v32 = clt_r(v19, v30);
				v33 = and_r(v18, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = ceq_r(v19, a2);
						v38 = v37;
						v39 = bic_r(v33, v38);
						if a4 {
							v46 = bsl_r(v39, eq64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v19, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v49 = v46;
							break 'b9;
						} else {
							v49 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v50 = orr_r(v37, v49);
						v51 = v50;
						v52 = bic_r(v33, v51);
						v53 = any(&v52);
						if v53 {
							v55 = ib6ef4b873c1521b7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v52, a0, a1, v19);
							v57 = bsl_r(v52, ceq_r(v55, R([vdupq_n_u32(0); 2])), v50);
							v60 = v57;
							break 'b12;
						} else {
							v60 = v50;
							break 'b12;
						}
					}
					'b17: {
						v61 = v60;
						v62 = and_r(v33, v61);
						v63 = bic_r(v33, v62);
						v64 = bic_r(v63, v20);
						v65 = any(&v64);
						if v65 {
							'b18: {
								v67 = a5;
								v68 = and_r(v64, v67);
								v69 = any(&v68);
								if v69 {
									v77 = id57848db434f4ec2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v68, a0, a1, v19);
									v79 = eq64(v77, a6);
									v80 = and_r(v68, v79);
									v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v21);
									v82 = orr_r(v20, v80);
									v83 = bic_r(v68, v62);
									v84 = bic_r(v83, v82);
									v85 = orr_r(v62, v84);
									(v88, v89, v90) = (v85, v82, v81);
									break 'b18;
								} else {
									(v88, v89, v90) = (v62, v20, v21);
									break 'b18;
								}
							}
							v91 = bic_r(v64, v88);
							v92 = bic_r(v91, v89);
							v93 = any(&v92);
							if v93 {
								v95 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, a1, v19);
								(v98, v99, v100, v101) = (v92, splat(0u32 as u32), v90, v89);
								'l23: loop {
									v102 = any(&v98);
									if v102 {
										v105 = clt_r(v99, v95);
										v106 = and_r(v98, v105);
										v107 = any(&v106);
										if v107 {
											v110 = fla((cx.fp as u64).wrapping_add(11008), 8);
											v111 = (words2(v99)[first(&v106) & 7] as u32);
											v112 = i4b0f843a8a70106b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, a0, a1, v19, v111, v110);
											v113 = ceq_r(v112, splat(1u32 as u32));
											v114 = v113;
											v115 = and_r(v106, v114);
											v116 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
											v119 = and_r(v113, eq64(v116, a6));
											v120 = and_r(v106, v119);
											v121 = bsl_r(v120, splat(if true { u32::MAX } else { 0 }), v100);
											v122 = orr_r(v101, v120);
											v123 = bic_r(v106, v122);
											v124 = any(&v123);
											if v124 {
												v128 = bsl_r(v123, add_r(v99, splat(1u32 as u32)), v99);
												(v98, v99, v100, v101) = (v123, v128, v121, v122);
												continue 'l23;
											} else {
												(v72, v73) = (v122, v121);
												break 'b17;
											}
										} else {
											(v72, v73) = (v101, v100);
											break 'b17;
										}
									} else {
										(v72, v73) = (v101, v100);
										break 'b17;
									}
								}
							} else {
								(v72, v73) = (v89, v90);
								break 'b17;
							}
						} else {
							(v72, v73) = (v20, v21);
							break 'b17;
						}
					}
					v74 = bic_r(v33, v72);
					v75 = any(&v74);
					if v75 {
						v132 = bsl_r(v74, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v74, v132, v72, v73);
						continue 'l1;
					} else {
						(v24, v25) = (v72, v73);
						break 'b6;
					}
				} else {
					(v24, v25) = (v20, v21);
					break 'b6;
				}
			} else {
				(v24, v25) = (v20, v21);
				break 'b6;
			}
		}
		v26 = bic_r(v4, v24);
		return bsl_r(v26, splat(if false { u32::MAX } else { 0 }), v25);
	}
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c6cb5593523e659(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i266eb371cb349145(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c96efa5e952fbff(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c9a5de245d87f88(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i99a4facab8697f9d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `part_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ca2e881c979f65e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	v0 = k;
	v7 = (((a0 as u64)) as *const u64).read_unaligned();
	v9 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v12 = fla((cx.fp as u64).wrapping_add(2304), 24);
	v14 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v14), 1);
	{ let i = words2(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(2308), 24);
	v22 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v25 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v22), 1);
	{ let i = words2(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(2312), 24);
	v28 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v30 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v28));
	v33 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v30), 1);
	{ let i = words2(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(2316), 24);
	v36 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v38 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v36));
	v41 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v38), 1);
	v42 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v41, v42), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2320), 24);
	v46 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v47 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v48 = sub_r(v46, v47);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(2316)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v48, v49), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(2324), 24);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64).wrapping_add(2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(3072), 24);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2304), &v0, 24);
	return ;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2cf2d031dd6f4381(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i303d55cdeaa711c5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2d19ca8d4e6761b5(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i63f6dd02db36af58(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2d8fdc5607579e6f(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i00b82a2ace179176(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ungiven_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2d9989dcf50c55ce(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v89: R<2>;
	let mut v91: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v103: R<2>;
	let mut v107: R<4>;
	let mut v108: i32;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v117: u32;
	'b5: {
		v4 = k;
		v17 = ib70d983309965724(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 2]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			(v37, v38, v39, v40) = (v21, splat(0u32 as u32), splat(0u32 as u32), v20);
			'l7: loop {
				'b12: {
					v41 = any(&v37);
					if v41 {
						v49 = clt_r(v38, splat(v35 as u32));
						v50 = and_r(v37, v49);
						v51 = any(&v50);
						if v51 {
							'b17: {
								v55 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v56 = mul_r(splat(4u32 as u32), v38);
								v61 = ld_u32((0u64.wrapping_add((v55 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v50, v56), 1);
								v62 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v61.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v63 = v62;
								v64 = and_r(v50, v63);
								v65 = any(&v64);
								if v65 {
									v68 = if5cd384d7f27b459(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v64, a0, a1, a2, a3, v38, a4);
									v69 = bsl_r(v64, v68, v62);
									v72 = v69;
									break 'b17;
								} else {
									v72 = v62;
									break 'b17;
								}
							}
							v73 = v72;
							v74 = and_r(v50, v73);
							v75 = bsl_r(v74, splat(0u32 as u32), v39);
							v76 = orr_r(v40, v74);
							v77 = bic_r(v50, v76);
							v78 = any(&v77);
							if v78 {
								v81 = bsl_r(v77, add_r(v38, splat(1u32 as u32)), v38);
								(v37, v38, v39, v40) = (v77, v81, v75, v76);
								continue 'l7;
							} else {
								(v43, v44) = (v76, v75);
								break 'b12;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b12;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b12;
					}
				}
				v45 = bic_r(v21, v43);
				v46 = any(&v45);
				if v46 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v46 {
									if ((0u32 < a4)) {
										v91 = 0u32;
										'l28: loop {
											v92 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, a0, a1, a2);
											v93 = fla((cx.fp as u64).wrapping_add(14592), 80);
											i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, a0, v92);
											v95 = fla((cx.fp as u64).wrapping_add(26624), 80);
											cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v45, 80);
											v97 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, v93, a2, splat(v91 as u32));
											id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, a5, a6, v91, v97);
											if v46 {
												v117 = v91.wrapping_add(1u32);
												if v46 {
													if ((v117 < a4)) {
														v91 = v117;
														continue 'l28;
													} else {
														break 'b27;
													}
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v100 = ((-1i64 as i32) as u32);
							v102 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v103 = mul_r(splat(4u32 as u32), a6);
							v107 = add64(splat64(a5 as u64), add64(splat64(v102 as u64), cat_w(v103, R([vdupq_n_u32(0); 2]))));
							v108 = (v100 as i32);
							{ let i = words2(v103); stj_u32(v45, splat(v108 as u32), |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							icaeb5a1bf5cb0fb6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v45, a5, a6, v108);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v89 = bsl_r(v45, splat(1u32 as u32), v44);
					v31 = v89;
					break 'b5;
				} else {
					v31 = v44;
					break 'b5;
				}
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2d9aec022aba6933(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v133: R<2>;
	let mut v129: u32;
	let mut v131: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v155: u32;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v222: R<2>;
	let mut v224: u32;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v277: R<2>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v302: bool;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v457: u32;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: u64;
	let mut v472: u32;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v346: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v315: u32;
	let mut v316: R<4>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v369: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v323: R<2>;
	let mut v326: R<4>;
	let mut v377: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v490: u32;
	let mut v491: u64;
	let mut v492: R<4>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v499: R<4>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v511: R<2>;
	let mut v517: R<2>;
	let mut v523: R<2>;
	let mut v529: R<2>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v537: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v336: R<4>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v551: R<4>;
	let mut v553: R<4>;
	let mut v555: R<4>;
	let mut v556: R<2>;
	let mut v559: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v401: u32;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v379: R<2>;
	let mut v381: u32;
	let mut v383: R<4>;
	let mut v388: R<4>;
	let mut v389: i32;
	let mut v393: R<2>;
	let mut v418: bool;
	let mut v414: R<2>;
	let mut v564: R<2>;
	let mut v566: R<4>;
	let mut v571: R<2>;
	let mut v577: R<2>;
	let mut v594: R<2>;
	let mut v598: R<2>;
	let mut v599: R<4>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v409: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v582: u32;
	let mut v583: u64;
	let mut v584: R<4>;
	let mut v586: R<2>;
	let mut v604: bool;
	let mut v438: u32;
	let mut v439: R<4>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v592: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v446: R<2>;
	let mut v615: u32;
	let mut v616: R<4>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v623: R<2>;
	let mut v629: R<2>;
	let mut v632: R<2>;
	let mut v638: R<2>;
	let mut v640: R<4>;
	let mut v645: R<4>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v652: u32;
	let mut v653: u64;
	let mut v654: R<4>;
	let mut v655: R<4>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v678: u32;
	let mut v679: u64;
	let mut v680: u32;
	let mut v681: u64;
	let mut v683: u32;
	v14 = k;
	v57 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64).wrapping_add(7936);
	v78 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v105 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(8u32) as u32), a28);
			v110 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v105, splat(v110 as u32));
			v112 = v111;
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b8: {
					v117 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v118 = (v117 != 0u32);
					if v118 {
						v133 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v129 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v131 = bsl_r(v113, splat(if ((v129 != 0u32)) { u32::MAX } else { 0 }), splat(if v118 { u32::MAX } else { 0 }));
						v133 = v131;
						break 'b8;
					}
				}
				v134 = bsl_r(v113, v133, v111);
				v121 = v134;
				break 'b7;
			} else {
				v121 = v111;
				break 'b7;
			}
		}
		v122 = v121;
		v123 = and_r(v14, v122);
		v124 = bic_r(v14, v123);
		v125 = any(&v124);
		if v125 {
			v137 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v138 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v137);
			v140 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v140);
			v143 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v143);
			v146 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v147 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v146);
			v149 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v149);
			v152 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v153 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v124, v77, v152);
			v154 = v150.wrapping_add(324u64);
			v155 = (((v154 as u64)) as *const u32).read_unaligned();
			v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v155 as u32), v105), splat(3u32 as u32))));
			v162 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v124, v159), 1);
			v165 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v166 = and_r(v124, v165);
			v167 = orr_r(v123, v166);
			v168 = bic_r(v124, v167);
			v169 = any(&v168);
			if v169 {
				v172 = (((v94 as u64)) as *const u32).read_unaligned();
				v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = i2f6fcdc92e5169e8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v138, v147, v150, v105, v172);
				v176 = ie3a9dbe136ea6195(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v138, v147, v150, v105, v172, v174);
				v177 = cne_r(v176, splat(4294967295u32 as u32));
				v179 = and_r(v177, cne_r(v176, splat(4294967294u32 as u32)));
				v181 = and_r(v179, cne_r(v176, splat(4294967293u32 as u32)));
				v185 = ceq_r(and_r(v181, cne_r(v176, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v186 = and_r(v168, v185);
				v187 = orr_r(v167, v186);
				v188 = bic_r(v168, v187);
				v189 = any(&v188);
				if v189 {
					'b19: {
						v192 = (((v154 as u64)) as *const u32).read_unaligned();
						v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v105), splat(0u32 as u32))));
						v199 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v188, v196), 1);
						v200 = i01dd816b2143d297(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v138, v199, v172);
						v201 = and_r(v162, splat(268435455u32 as u32));
						v202 = add_r(v200, splat(8u32 as u32));
						v205 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v202), 1);
						v206 = (cx.fp as u64).wrapping_add(23552);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v77, v208);
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v77, v211);
						v214 = (((v91.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v215 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v77, v214);
						v216 = (cx.fp as u64).wrapping_add(25344);
						i98d1419ae23831b8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32, v215);
						v218 = (cx.fp as u64).wrapping_add(36864);
						core::ptr::copy((v218 as u64) as *const u8, (v216 as u64) as *mut u8, 56);
						core::ptr::copy((v216 as u64) as *const u8, (v206 as u64) as *mut u8, 56);
						v222 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v224 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v227 = add_r(add_r(splat(v224 as u32), mul_r(splat(128u32 as u32), v222)), splat(8u32 as u32));
						v230 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v227), 1);
						v231 = cne_r(v230, splat(0u32 as u32));
						v232 = iae66f68cae8b6e15(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v188, v138, v147, v150, v105, v172);
						v234 = cne_r(v232, splat(4294967295u32 as u32));
						v235 = and_r(v188, v234);
						v236 = any(&v235);
						if v236 {
							v239 = ia880e2a7737c2c2c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v235, v77, v138, v141, v144, v147, v206, v150, v153, v105, v172, v174);
							v241 = ceq_r(v239, splat(4294967295u32 as u32));
							v242 = and_r(v235, v241);
							v243 = orr_r(v187, v242);
							v244 = bic_r(v235, v243);
							v245 = any(&v244);
							if v245 {
								'b25: {
									v252 = mul_r(splat(4u32 as u32), v239);
									v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(2u32 as u32))));
									v258 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v244, v255), 1);
									v259 = cat_w(v258, R([vdupq_n_u32(0); 2]));
									v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(1u32 as u32))));
									v265 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v244, v262), 1);
									v268 = add64(v259, sx64(v265));
									v269 = cne_r(v201, splat(268435455u32 as u32));
									v272 = and_r(v269, cne_r(v201, splat(268435454u32 as u32)));
									v273 = and_r(v244, v272);
									v274 = any(&v273);
									if v274 {
										v277 = add_r(splat(5u32 as u32), v176);
										v281 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v273, v277), 4);
										v282 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v273, v77, v281);
										(v300, v301) = (v273, splat(0u32 as u32));
										'l24: loop {
											'b36: {
												v302 = any(&v300);
												if v302 {
													v310 = clt_r(v301, v205);
													v311 = and_r(v300, v310);
													v312 = any(&v311);
													if v312 {
														v315 = (words2(v301)[first(&v311) & 7] as u32);
														v316 = i67459dc28d63977d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v311, v77, v138, v141, v144, v147, v206, v150, v105, v200, v315);
														i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v311, v282, v201, v301, v316);
														v318 = bic_r(v311, v243);
														v319 = any(&v318);
														if v319 {
															v323 = bsl_r(v318, add_r(v301, splat(1u32 as u32)), v301);
															(v300, v301) = (v318, v323);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v304 = bic_r(v273, v243);
												v305 = v231;
												v306 = and_r(v304, v305);
												v307 = any(&v306);
												if v307 {
													v326 = if48a9ad4ae73f6d9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v306, v77, v138, v147, v206, v150, v105);
													i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v306, v282, v201, v205, v326);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v331 = eq64(v259, splat64((0i64 as i64) as u64));
											v332 = bic_r(v304, v331);
											v334 = bsl_r(v332, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v336 = lda_u64(add64(v282, splat64(600u64 as u64)), v304);
											v341 = add64(v282, add64(v336, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 2]))));
											v342 = v334;
											sta_u32(v341, v304, v342);
											i04651f7c987c6c41(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v304, v282, v201, v342);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v287 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(3u32 as u32))));
								v290 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v244, v287), 1);
								v291 = eq64(v259, v268);
								v294 = orr_r(v291, ceq_r(v290, splat(268435455u32 as u32)));
								v295 = and_r(v244, v294);
								v296 = orr_r(v243, v295);
								v297 = bic_r(v244, v296);
								v298 = any(&v297);
								if v298 {
									'b45: {
										v346 = iae66f68cae8b6e15(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v297, v138, v147, v150, v105, v172);
										v350 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v346), splat(4u32 as u32))));
										v353 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v297, v350), 1);
										v355 = add_r(splat(5u32 as u32), and_r(v353, splat(7)));
										v359 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v297, v355), 4);
										v360 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v297, v77, v359);
										v362 = lt64s(splat64((0i64 as i64) as u64), v259);
										v363 = and_r(v297, v362);
										v364 = any(&v363);
										if v364 {
											(v375, v376) = (v363, splat(0u32 as u32));
											'l44: loop {
												'b58: {
													v377 = any(&v375);
													if v377 {
														v396 = clt_r(v376, v205);
														v397 = and_r(v375, v396);
														v398 = any(&v397);
														if v398 {
															v401 = (words2(v376)[first(&v397) & 7] as u32);
															v402 = i67459dc28d63977d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v397, v77, v138, v141, v144, v147, v206, v150, v105, v200, v401);
															i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v397, v360, v290, v376, v402);
															v404 = bic_r(v397, v296);
															v405 = any(&v404);
															if v405 {
																v409 = bsl_r(v404, add_r(v376, splat(1u32 as u32)), v376);
																(v375, v376) = (v404, v409);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v379 = bic_r(v363, v296);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v379, v360, v290, v205, v259);
												v381 = ((-1i64 as i32) as u32);
												v383 = lda_u64(add64(v360, splat64(600u64 as u64)), v379);
												v388 = add64(v360, add64(v383, cat_w(mul_r(splat(4u32 as u32), v290), R([vdupq_n_u32(0); 2]))));
												v389 = (v381 as i32);
												sta_u32(v388, v379, splat(v389 as u32));
												i04651f7c987c6c41(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v379, v360, v290, splat(v389 as u32));
												v393 = bsl_r(v379, add_r(v290, splat(1u32 as u32)), v290);
												v369 = v393;
												break 'b45;
											}
										} else {
											v369 = v290;
											break 'b45;
										}
									}
									'b60: {
										v371 = lt64s(splat64((0i64 as i64) as u64), v268);
										v372 = and_r(v297, v371);
										v373 = any(&v372);
										if v373 {
											(v416, v417) = (v372, splat(0u32 as u32));
											'l59: loop {
												'b73: {
													v418 = any(&v416);
													if v418 {
														v433 = clt_r(v417, v205);
														v434 = and_r(v416, v433);
														v435 = any(&v434);
														if v435 {
															v438 = (words2(v417)[first(&v434) & 7] as u32);
															v439 = i67459dc28d63977d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v434, v77, v138, v141, v144, v147, v206, v150, v105, v200, v438);
															i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v434, v360, v369, v417, v439);
															v441 = bic_r(v434, v296);
															v442 = any(&v441);
															if v442 {
																v446 = bsl_r(v441, add_r(v417, splat(1u32 as u32)), v417);
																(v416, v417) = (v441, v446);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v420 = bic_r(v372, v296);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v420, v360, v369, v205, v268);
												v423 = lda_u64(add64(v360, splat64(600u64 as u64)), v420);
												sta_u32(add64(v360, add64(v423, cat_w(mul_r(splat(4u32 as u32), v369), R([vdupq_n_u32(0); 2])))), v420, splat((1i64 as i32) as u32));
												i04651f7c987c6c41(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v420, v360, v369, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v414 = orr_r(v296, v297);
									v248 = v414;
									break 'b19;
								} else {
									v248 = v296;
									break 'b19;
								}
							} else {
								v248 = v243;
								break 'b19;
							}
						} else {
							v248 = v187;
							break 'b19;
						}
					}
					v249 = bic_r(v188, v248);
					v250 = any(&v249);
					if v250 {
						v450 = ceq_r(v201, splat(268435455u32 as u32));
						v451 = and_r(v249, v450);
						v452 = orr_r(v248, v451);
						v453 = bic_r(v249, v452);
						v454 = any(&v453);
						if v454 {
							'b39: {
								v457 = (((v154 as u64)) as *const u32).read_unaligned();
								v461 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v457 as u32), v105), splat(2u32 as u32))));
								v464 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v453, v461), 1);
								v466 = v464;
								v467 = i0d5912574873ef8d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v453, v138, v147, v150, v105, v172, v174);
								v468 = i1de39a716b3f5b8a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v453, v77, v138, v141, v144, v147, v206, v150, v153, v105, v200, v467, v172, v174);
								v469 = v231;
								v470 = and_r(v453, v469);
								v471 = (cx.fp as u64).wrapping_add(23592);
								v472 = (((base_on(&v470, (v471 as u64)) as u64)) as *const u32).read_unaligned();
								v474 = and_r(v231, splat(if ((v472 != 0u32)) { u32::MAX } else { 0 }));
								v475 = v474;
								v476 = and_r(v453, v475);
								v477 = any(&v476);
								if v477 {
									v480 = fla((cx.fp as u64).wrapping_add(28160), 128);
									v481 = ic483c62d8e74d699(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v476, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v150 as u64), v105, v200, v480);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v484 = v466;
								v486 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v487 = and_r(v453, v486);
								v488 = any(&v487);
								if v488 {
									'b61: {
										v490 = (((v207 as u64)) as *const u32).read_unaligned();
										v491 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v487, v77, v490);
										v492 = fla((cx.fp as u64).wrapping_add(33280), 176);
										cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v77 as u64); 8], &v487, 176);
										v494 = mul_r(splat(8u32 as u32), v175);
										v497 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(2u32 as u32))));
										v499 = add64(splat64(v147 as u64), cat_w(v497, R([vdupq_n_u32(0); 2])));
										v500 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v487, v497), 1);
										v501 = ibc5e7765412fd578(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v487, v492, splat64(v153 as u64), v468, v205, v500);
										v502 = mul_r(splat(8u32 as u32), v201);
										v505 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(0u32 as u32))));
										{ let i = words2(v505); stj_u32(v487, v175, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v511 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(1u32 as u32))));
										{ let i = words2(v511); stj_u32(v487, v501, |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v517 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(2u32 as u32))));
										{ let i = words2(v517); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v523 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(3u32 as u32))));
										{ let i = words2(v523); stj_u32(v487, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v529 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(4u32 as u32))));
										v531 = add64(splat64(v491 as u64), cat_w(v529, R([vdupq_n_u32(0); 2])));
										v532 = and_r(v487, v475);
										v533 = bic_r(v487, v475);
										v534 = any(&v532);
										if v534 {
											v541 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v532, v497), 1);
											v544 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(1u32 as u32))));
											v547 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v532, v544), 1);
											v548 = sub_r(v547, splat(1u32 as u32));
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v77 as u64); 8], &v532, 176);
											v550 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v532, v492, v541, v501);
											v551 = fla((cx.fp as u64).wrapping_add(39680), 80);
											idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v532, v492, v550);
											v553 = fla((cx.fp as u64).wrapping_add(51712), 80);
											cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v532, 80);
											v555 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v532, v551, v501, v548);
											v556 = lo::<2, 4>(v555);
											v559 = v556;
											break 'b61;
										} else {
											v559 = splat(v57 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v529); stj_u32(v487, bsl_r(v533, splat(0u32 as u32), v559), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v564 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(5u32 as u32))));
										v566 = add64(splat64(v491 as u64), cat_w(v564, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v564); stj_u32(v487, bsl_r(v533, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v571 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(6u32 as u32))));
										{ let i = words2(v571); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v577 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v502, splat(7u32 as u32))));
										{ let i = words2(v577); stj_u32(v487, splat(0u32 as u32), |j| ((0u64.wrapping_add((v491 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v534 {
											v582 = (((v210 as u64)) as *const u32).read_unaligned();
											v583 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v532, v77, v582);
											v584 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v586 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											ieb87585aec03e42e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v532, splat64(v77 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v583 as u64), v176, v584, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v586, add_r(v201, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v592 = orr_r(v452, v487);
									v537 = v592;
									break 'b55;
								} else {
									v537 = v452;
									break 'b55;
								}
							}
							v538 = bic_r(v453, v537);
							v539 = any(&v538);
							if v539 {
								v594 = add_r(splat(5u32 as u32), v176);
								v598 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v538, v594), 4);
								v599 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v538, v77, v598);
								(v602, v603) = (v538, splat(0u32 as u32));
								'l70: loop {
									'b81: {
										v604 = any(&v602);
										if v604 {
											v610 = clt_r(v603, v205);
											v611 = and_r(v602, v610);
											v612 = any(&v611);
											if v612 {
												v615 = (words2(v603)[first(&v611) & 7] as u32);
												v616 = i67459dc28d63977d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v611, v77, v138, v141, v144, v147, v206, v150, v105, v200, v615);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v611, v599, v201, v603, v616);
												v618 = bic_r(v611, v537);
												v619 = any(&v618);
												if v619 {
													v623 = bsl_r(v618, add_r(v603, splat(1u32 as u32)), v603);
													(v602, v603) = (v618, v623);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v606 = and_r(v538, v469);
										v607 = any(&v606);
										if v607 {
											v629 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v468), splat(2u32 as u32))));
											v632 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v606, v629), 1);
											i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v606, v599, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v632), R([vdupq_n_u32(0); 2])));
											break 'b86;
										} else {
											break 'b86;
										}
									}
									'b89: {
										v638 = v484;
										v640 = lda_u64(add64(v599, splat64(600u64 as u64)), v538);
										v645 = add64(v599, add64(v640, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 2]))));
										v646 = v638;
										sta_u32(v645, v538, v646);
										i04651f7c987c6c41(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v538, v599, v201, v646);
										v649 = and_r(v538, v475);
										v650 = any(&v649);
										if v650 {
											v652 = (((v210 as u64)) as *const u32).read_unaligned();
											v653 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v649, v77, v652);
											v654 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v655 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v77 as u64); 8], &v649, 176);
											v660 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v175), splat(2u32 as u32))));
											v663 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v649, v660), 1);
											v664 = ibc5e7765412fd578(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v649, v655, splat64(v153 as u64), v468, v205, v663);
											v665 = cne_r(v664, splat(4294967295u32 as u32));
											v666 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											ieb87585aec03e42e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v649, splat64(v77 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v653 as u64), v176, v654, v205, v665, orr_r(v666, add_r(v201, splat(1u32 as u32))));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									v674 = and_r(v474, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v675 = and_r(v538, v674);
									v676 = any(&v675);
									if v676 {
										v678 = (((v210 as u64)) as *const u32).read_unaligned();
										v679 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v675, v77, v678);
										v680 = (((v207 as u64)) as *const u32).read_unaligned();
										v681 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v675, v77, v680);
										v683 = (((v681.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										ie8c4f8f61d537a4b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v675, splat64(v679 as u64), splat(v683 as u32), v176, v599, v201);
										return ;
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
}

/// `po_line_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2da56ed6c83fdac1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: R<2>) {
	let mut v3: R<2>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v42: bool;
	let mut v48: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v99: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	'b3: {
		v3 = k;
		v20 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v21 = fla((cx.fp as u64).wrapping_add(8192), 64);
		{ let i = words2(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(8200), 64);
		{ let i = words2(iota(0)); stj_u64(v3, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v25 = fla((cx.fp as u64).wrapping_add(8208), 64);
		{ let i = words2(iota(0)); stj_u64(v3, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(8208)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v27 = fla((cx.fp as u64).wrapping_add(8216), 64);
		v30 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a5), 1);
		{ let i = words2(iota(0)); stj_u64(v3, sx64(v30), |j| (((cx.fp as u64).wrapping_add(8216)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v34 = fla((cx.fp as u64).wrapping_add(8224), 64);
		v35 = add_r(a5, splat(4u32 as u32));
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v35), 1);
		{ let i = words2(iota(0)); stj_u64(v3, sx64(v38), |j| (((cx.fp as u64).wrapping_add(8224)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v42 = (v20 == 4294967295u32);
		if v42 {
			v48 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v45 = ld_u64(((cx.fp as u64).wrapping_add(8216)) as *const u8, iota(0), 64);
			v46 = ld_u64(((cx.fp as u64).wrapping_add(8224)) as *const u8, iota(0), 64);
			if v42 {
				v48 = splat(4294967295u32 as u32);
				break 'b3;
			} else {
				v56 = fla((cx.fp as u64).wrapping_add(19200), 368);
				v57 = fla((cx.fp as u64).wrapping_add(30976), 368);
				i1ccd86b5f1680346(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v3, a0, v20, 0u32, v45, 1u32, v46);
				v59 = fla((cx.fp as u64).wrapping_add(74240), 368);
				cpyb((cx.fp as u64).wrapping_add(30976), (cx.fp as u64).wrapping_add(74240), &v3, 368);
				cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(30976), &v3, 368);
				v62 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v3, v56);
				v48 = v62;
				break 'b3;
			}
		}
	}
	'b8: {
		v49 = fla((cx.fp as u64).wrapping_add(8232), 64);
		v51 = ceq_r(v48, splat(4294967295u32 as u32));
		v52 = bic_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v64 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v52, a0, v20, v48);
			v65 = fla((cx.fp as u64).wrapping_add(19200), 80);
			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v52, a0, v64);
			v67 = fla((cx.fp as u64).wrapping_add(31232), 80);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v52, 80);
			v69 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v52, v65, v48, splat(2u32 as u32));
			v70 = bsl_w(v52, v69, splat64((0i64 as i64) as u64));
			v73 = v70;
			break 'b8;
		} else {
			v73 = splat64((0i64 as i64) as u64);
			break 'b8;
		}
	}
	{ let i = words2(iota(0)); stj_u64(v3, v73, |j| (((cx.fp as u64).wrapping_add(8232)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v75 = fla((cx.fp as u64).wrapping_add(8240), 64);
	v76 = add_r(a5, splat(20u32 as u32));
	v79 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v76), 1);
	v81 = ceq_r(v79, splat(2u32 as u32));
	v82 = bic_r(v3, v81);
	{ let i = words2(iota(0)); stj_u32(v3, bsl_r(v82, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v85 = fla((cx.fp as u64).wrapping_add(8248), 64);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((cx.fp as u64).wrapping_add(8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v89 = fla((cx.fp as u64).wrapping_add(8244), 64);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v91 = ld_u64(((cx.fp as u64).wrapping_add(8216)) as *const u8, iota(0), 64);
	v92 = ld_u64(((cx.fp as u64).wrapping_add(8224)) as *const u8, iota(0), 64);
	v93 = i86aee3a23422a51a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v91, v92, true, (0i64 as i64), (0i64 as i64));
	(v95, v96) = (v3, v93);
	'l9: loop {
		'b14: {
			v97 = any(&v95);
			if v97 {
				v103 = cne_r(v96, splat(4294967295u32 as u32));
				v104 = and_r(v95, v103);
				v105 = any(&v104);
				if v105 {
					v108 = ld_u32(((cx.fp as u64).wrapping_add(8244)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v104, add_r(v108, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v105 {
						v113 = ld_u64(((cx.fp as u64).wrapping_add(8216)) as *const u8, iota(0), 64);
						v114 = ld_u64(((cx.fp as u64).wrapping_add(8224)) as *const u8, iota(0), 64);
						v115 = i6617463adf54605e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v104, a0, v96);
						v116 = id3896f58612c2134(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v104, a0, v96);
						v117 = ia88856a6398085e2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v104, a0, v113, v114, false, v115, v116);
						v118 = bsl_r(v104, v117, v96);
						(v95, v96) = (v104, v118);
						continue 'l9;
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
		v99 = fla((cx.fp as u64).wrapping_add(10752), 64);
		cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(8192), &v3, 64);
		return ;
	}
}

