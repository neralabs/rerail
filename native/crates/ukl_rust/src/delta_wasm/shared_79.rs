//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `probe_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifdc856a08ea5b85a(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v12: R<2>;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v86: u64;
	let mut v94: R<4>;
	let mut v97: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: bool;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: i64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v139: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v141: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v142: R<2>;
	let mut v218: u32;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v223: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v175: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v230: bool;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v258: u64;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v232: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v274: R<2>;
	let mut v289: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v339: R<4>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<4>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v291: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v354: bool;
	let mut v314: bool;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v356: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v366: u32;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v383: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v392: u32;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v385: R<2>;
	let mut v457: R<4>;
	let mut v459: u64;
	let mut v463: R<4>;
	let mut v465: R<4>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v400: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: u64;
	let mut v414: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v482: R<4>;
	let mut v483: i64;
	let mut v484: R<4>;
	let mut v485: u64;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v418: R<2>;
	let mut v422: u32;
	let mut v423: u32;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v493: R<4>;
	let mut v497: R<4>;
	let mut v510: bool;
	let mut v501: R<4>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v512: R<2>;
	let mut v431: R<2>;
	let mut v528: u32;
	let mut v529: R<4>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: u32;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v545: bool;
	let mut v554: u32;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v547: R<2>;
	let mut v562: R<4>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v569: u64;
	let mut v576: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v580: R<2>;
	let mut v585: R<2>;
	let mut v601: u32;
	let mut v594: R<4>;
	let mut v587: R<4>;
	let mut v588: u32;
	let mut v595: R<4>;
	let mut v596: u32;
	let mut v597: R<4>;
	let mut v599: R<2>;
	let mut v617: R<2>;
	let mut v589: R<4>;
	let mut v590: i64;
	let mut v592: R<4>;
	let mut v607: u32;
	let mut v610: u32;
	v12 = k;
	v31 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (v12, splat(v31 as u32), splat(0u32 as u32));
	'l1: loop {
		v36 = any(&v33);
		if v36 {
			v39 = cne_r(v34, splat(4294967295u32 as u32));
			v40 = and_r(v33, v39);
			v41 = any(&v40);
			if v41 {
				v44 = fla((cx.fp as u64).wrapping_add(768), 80);
				v45 = fla((cx.fp as u64).wrapping_add(3328), 80);
				i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, v34);
				v47 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v40, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v40, 80);
				v50 = fla((cx.fp as u64).wrapping_add(816), 80);
				v51 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
				v52 = fla((cx.fp as u64).wrapping_add(812), 80);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
				v54 = sub_r(v51, v53);
				v55 = fla((cx.fp as u64).wrapping_add(820), 80);
				v56 = ld_u32(((cx.fp as u64).wrapping_add(820)) as *const u8, iota(0), 80);
				v57 = bsl_r(v40, v56, v34);
				v58 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v40) & 7] as *const u8, (v58 as u64) as *mut u8, 80); }
				v61 = ceq_r(v54, splat(0u32 as u32));
				v62 = and_r(v40, v61);
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v67 = fla((cx.fp as u64).wrapping_add(832), 80);
						v68 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v69 = v68;
						v70 = and_r(v63, v69);
						v71 = any(&v70);
						if v71 {
							'b13: {
								v74 = a0.wrapping_add(304u64);
								v75 = (((v74 as u64)) as *const u32).read_unaligned();
								if ((v75 != 0u32)) {
									v84 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
									v86 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v94 = lda_u64(add64(v84, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v86.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v70);
									v97 = v94;
									break 'b13;
								} else {
									v97 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v99 = eq64(v97, splat64(0u64 as u64));
							v100 = and_r(v70, v99);
							v102 = bsl_r(v100, add_r(v35, v54), v35);
							v103 = orr_r(v62, v100);
							v104 = bic_r(v70, v103);
							v105 = any(&v104);
							if v105 {
								v107 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v109 = lda_u32(add64(v107, splat64(632u64 as u64)), v104);
								v111 = v97;
								v118 = mul64(shr64(add64(add64(v111, mul64(splat64(4u64 as u64), add64(cat_w(v109, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v119 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v120 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v104, a0, 0u32);
								v133 = lda_u32(add64(v119, add64(v97, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v120 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v109)), R([vdupq_n_u32(0); 2])))), v104);
								(v136, v137, v138) = (v104, v133, v102);
								'l20: loop {
									'b28: {
										v139 = any(&v136);
										if v139 {
											v145 = cne_r(v137, splat(0u32 as u32));
											v146 = and_r(v136, v145);
											v147 = any(&v146);
											if v147 {
												'b35: {
													v150 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v152 = sub_r(add_r(v150, v137), splat(1u32 as u32));
													v153 = (((v74 as u64)) as *const u32).read_unaligned();
													v154 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v146, splat64(a0 as u64), v44, v152, splat(v153 as u32));
													v155 = ceq_r(v154, splat((0i64 as i32) as u32));
													v156 = v155;
													v157 = and_r(v146, v156);
													v158 = any(&v157);
													if v158 {
														v161 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
														v164 = id07d7bfcd787ad74(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v157, splat64(a0 as u64), v44, sub_r(add_r(v161, v137), splat(1u32 as u32)));
														v166 = bsl_r(v157, ceq_r(v164, R([vdupq_n_u32(0); 2])), v155);
														v169 = v166;
														break 'b35;
													} else {
														v169 = v155;
														break 'b35;
													}
												}
												v170 = v169;
												v171 = and_r(v146, v170);
												v173 = bsl_r(v171, add_r(v138, splat(1u32 as u32)), v138);
												if v147 {
													v175 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
													v182 = lda_u32(add64(v175, add64(v118, cat_w(mul_r(splat(4u32 as u32), sub_r(v137, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v146);
													v183 = bsl_r(v146, v182, v137);
													(v136, v137, v138) = (v146, v183, v173);
													continue 'l20;
												} else {
													v141 = v173;
													break 'b28;
												}
											} else {
												v141 = v138;
												break 'b28;
											}
										} else {
											v141 = v138;
											break 'b28;
										}
									}
									v142 = orr_r(v103, v104);
									(v79, v80) = (v142, v141);
									break 'b12;
								}
							} else {
								(v79, v80) = (v103, v102);
								break 'b12;
							}
						} else {
							(v79, v80) = (v62, v35);
							break 'b12;
						}
					}
					v81 = bic_r(v63, v79);
					v82 = any(&v81);
					if v82 {
						'b21: {
							v186 = a0.wrapping_add(304u64);
							v187 = (((v186 as u64)) as *const u32).read_unaligned();
							v188 = (v187 != 0u32);
							if v188 {
								v191 = i3a230c8023ae381f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v81, a0, v34);
								v193 = bsl_r(v81, ceq_r(v191, R([vdupq_n_u32(0); 2])), splat(if v188 { u32::MAX } else { 0 }));
								v196 = v193;
								break 'b21;
							} else {
								v196 = splat(if v188 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v197 = v196;
						v198 = and_r(v81, v197);
						v199 = orr_r(v79, v198);
						v200 = bic_r(v81, v199);
						v201 = any(&v200);
						if v201 {
							v203 = i771b6599ea410188(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v200, splat64(a0 as u64), v44);
							v204 = v203;
							v205 = and_r(v200, v204);
							v206 = a0.wrapping_add(332u64);
							v207 = (((base_on(&v205, (v206 as u64)) as u64)) as *const u32).read_unaligned();
							v208 = a0.wrapping_add(328u64);
							v209 = (((base_on(&v205, (v208 as u64)) as u64)) as *const u32).read_unaligned();
							v212 = bsl_r(v205, add_r(v80, splat(v207.wrapping_sub(v209) as u32)), v80);
							v213 = orr_r(v199, v205);
							v214 = bic_r(v200, v213);
							v215 = any(&v214);
							if v215 {
								v218 = (((v186 as u64)) as *const u32).read_unaligned();
								if ((v218 == 0u32)) {
									v223 = bsl_r(v214, add_r(v212, v54), v212);
									(v33, v34, v35) = (v40, v57, v223);
									continue 'l1;
								} else {
									if v215 {
										(v228, v229) = (v214, splat(0u32 as u32));
										'l40: loop {
											'b45: {
												v230 = any(&v228);
												if v230 {
													'b46: {
														v238 = (((v186 as u64)) as *const u32).read_unaligned();
														v239 = clt_r(v229, splat(v238 as u32));
														v240 = v239;
														v241 = and_r(v228, v240);
														v242 = fla((cx.fp as u64).wrapping_add(824), 80);
														v243 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 80);
														v245 = and_r(v239, clt_r(v229, v243));
														v246 = v245;
														v247 = and_r(v228, v246);
														v248 = any(&v247);
														if v248 {
															v251 = fla((cx.fp as u64).wrapping_add(792), 80);
															v252 = ld_u64(((cx.fp as u64).wrapping_add(792)) as *const u8, iota(0), 80);
															v255 = lda_u8(add64(v252, cat_w(v229, R([vdupq_n_u32(0); 2]))), v247);
															v256 = v255;
															v258 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v265 = bsl_r(v247, ceq_r(v256, and_r((lo::<2, 4>(shrv64(splat64(v258 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v229), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v245);
															v268 = v265;
															break 'b46;
														} else {
															v268 = v245;
															break 'b46;
														}
													}
													v269 = v268;
													v270 = and_r(v228, v269);
													v271 = any(&v270);
													if v271 {
														v274 = bsl_r(v270, add_r(v229, splat(1u32 as u32)), v229);
														(v228, v229) = (v270, v274);
														continue 'l40;
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											'b52: {
												v232 = (((v186 as u64)) as *const u32).read_unaligned();
												v234 = ceq_r(v229, splat(v232 as u32));
												v235 = and_r(v214, v234);
												v236 = any(&v235);
												if v236 {
													v277 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v278 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
													(v286, v287, v288) = (v235, v277, v278);
													'l51: loop {
														'b59: {
															v289 = any(&v286);
															if v289 {
																v294 = clt_r(v287, v288);
																v295 = and_r(v286, v294);
																v296 = any(&v295);
																if v296 {
																	v300 = R(core::array::from_fn(|r| vshlq_u32(add_r(v287, v288).0[r], vdupq_n_s32(-1))));
																	v301 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v295, splat64(a0 as u64), v44, v300, v229);
																	v303 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v304 = and_r(v295, v303);
																	v305 = bic_r(v295, v303);
																	v307 = bsl_r(v304, add_r(v300, splat(1u32 as u32)), v287);
																	v308 = bsl_r(v305, v300, v288);
																	(v286, v287, v288) = (v295, v307, v308);
																	continue 'l51;
																} else {
																	break 'b59;
																}
															} else {
																break 'b59;
															}
														}
														v291 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
														(v311, v312, v313) = (v235, v287, v291);
														'l61: loop {
															'b71: {
																v314 = any(&v311);
																if v314 {
																	v322 = clt_r(v312, v313);
																	v323 = and_r(v311, v322);
																	v324 = any(&v323);
																	if v324 {
																		v328 = R(core::array::from_fn(|r| vshlq_u32(add_r(v312, v313).0[r], vdupq_n_s32(-1))));
																		v329 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v323, splat64(a0 as u64), v44, v328, v229);
																		v331 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v329.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v332 = and_r(v323, v331);
																		v333 = bic_r(v323, v331);
																		v335 = bsl_r(v332, add_r(v328, splat(1u32 as u32)), v312);
																		v336 = bsl_r(v333, v328, v313);
																		(v311, v312, v313) = (v323, v335, v336);
																		continue 'l61;
																	} else {
																		break 'b71;
																	}
																} else {
																	break 'b71;
																}
															}
															v318 = bsl_r(v235, add_r(v212, sub_r(v312, v287)), v212);
															v319 = orr_r(v213, v235);
															(v281, v282) = (v319, v318);
															break 'b52;
														}
													}
												} else {
													(v281, v282) = (v213, v212);
													break 'b52;
												}
											}
											v283 = bic_r(v214, v281);
											v284 = any(&v283);
											if v284 {
												v339 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
												v341 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v342 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
												v343 = v342;
												v344 = bic_r(v283, v343);
												v345 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v347 = lda_u32(add64(v345, splat64(36u64 as u64)), v344);
												v348 = bsl_r(v344, v347, splat(0u32 as u32));
												(v351, v352, v353) = (v283, splat(0u32 as u32), splat(4294967295u32 as u32));
												'l60: loop {
													'b68: {
														v354 = any(&v351);
														if v354 {
															v358 = clt_r(v352, v348);
															v361 = and_r(v358, ceq_r(v353, splat(4294967295u32 as u32)));
															v362 = and_r(v351, v361);
															v363 = any(&v362);
															if v363 {
																v366 = (words2(v352)[first(&v362) & 7] as u32);
																v367 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v362, v44, v366);
																v369 = lda_u32(add64(v367, splat64(4u64 as u64)), v362);
																v370 = ceq_r(v369, splat(2u32 as u32));
																v371 = v370;
																v372 = and_r(v362, v371);
																v374 = lda_u32(add64(v367, splat64(0u64 as u64)), v372);
																v375 = (((base_on(&v372, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																v377 = and_r(v370, cge_r(v374, splat(v375 as u32)));
																(v380, v381, v382) = (v362, splat(0u32 as u32), v377);
																'l72: loop {
																	'b81: {
																		v383 = any(&v380);
																		if v383 {
																			v392 = (((v186 as u64)) as *const u32).read_unaligned();
																			v395 = and_r(clt_r(v381, splat(v392 as u32)), v382);
																			v396 = and_r(v380, v395);
																			v397 = any(&v396);
																			if v397 {
																				v400 = add64(v367, splat64(8u64 as u64));
																				v404 = lda_u16(add64(v400, cat_w(mul_r(splat(2u32 as u32), v381), R([vdupq_n_u32(0); 2]))), v396);
																				v405 = v404;
																				v407 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v414 = bsl_r(v396, ceq_r(v405, and_r((lo::<2, 4>(shrv64(splat64(v407 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v381), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v382);
																				if v397 {
																					v418 = bsl_r(v396, add_r(v381, splat(1u32 as u32)), v381);
																					(v380, v381, v382) = (v396, v418, v414);
																					continue 'l72;
																				} else {
																					v385 = v414;
																					break 'b81;
																				}
																			} else {
																				v385 = v382;
																				break 'b81;
																			}
																		} else {
																			v385 = v382;
																			break 'b81;
																		}
																	}
																	'b92: {
																		v387 = ceq_r(v385, R([vdupq_n_u32(0); 2]));
																		v388 = and_r(v362, v387);
																		v389 = bic_r(v362, v388);
																		v390 = any(&v389);
																		if v390 {
																			idc4f5c10970755b4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v389, splat64(a0 as u64), v367);
																			v422 = (((v206 as u64)) as *const u32).read_unaligned();
																			v423 = (((v208 as u64)) as *const u32).read_unaligned();
																			v425 = bsl_r(v389, splat(v422.wrapping_sub(v423) as u32), v353);
																			v428 = v425;
																			break 'b92;
																		} else {
																			v428 = v353;
																			break 'b92;
																		}
																	}
																	if v363 {
																		v431 = bsl_r(v362, add_r(v352, splat(1u32 as u32)), v352);
																		(v351, v352, v353) = (v362, v431, v428);
																		continue 'l60;
																	} else {
																		v356 = v428;
																		break 'b68;
																	}
																}
															} else {
																v356 = v353;
																break 'b68;
															}
														} else {
															v356 = v353;
															break 'b68;
														}
													}
													if v284 {
														'b84: {
															v434 = ceq_r(v356, splat(4294967295u32 as u32));
															v435 = v434;
															v436 = and_r(v283, v435);
															v437 = (((base_on(&v436, (v186 as u64)) as u64)) as *const u32).read_unaligned();
															v439 = and_r(v434, splat(if ((v437 == 1u32)) { u32::MAX } else { 0 }));
															v440 = v439;
															v441 = and_r(v283, v440);
															v442 = fla((cx.fp as u64).wrapping_add(800), 80);
															v443 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
															v445 = and_r(v439, ne64(v443, splat64(0u64 as u64)));
															v446 = v445;
															v447 = and_r(v283, v446);
															v448 = fla((cx.fp as u64).wrapping_add(808), 80);
															v449 = ld_u32(((cx.fp as u64).wrapping_add(808)) as *const u8, iota(0), 80);
															v452 = and_r(v445, cne_r(v449, splat(2u32 as u32)));
															v453 = and_r(v283, v452);
															v454 = any(&v453);
															if v454 {
																v457 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																v459 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v463 = icc7541328887f151(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v453, v457, splat(((((v459.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v465 = v463;
																v467 = ne64(v465, splat64(0u64 as u64));
																v468 = and_r(v453, v467);
																v469 = any(&v468);
																if v469 {
																	'b93: {
																		v482 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v483 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, a0, 0u32);
																		v484 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v485 = (l64(v465)[first(&v468) & 7] as u64);
																		v487 = eq64(v465, splat64(v485 as u64));
																		v488 = bic_r(v468, v487);
																		v489 = any(&v488);
																		if v489 {
																			i398580042e012710(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v465, splat64(v483 as u64));
																			v493 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		} else {
																			ie55896b3758c9146(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v485, splat64(v483 as u64));
																			v497 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v468, 8);
																	v501 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v502 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v503 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v505 = bsl_r(v468, sub_r(v502, v503), v356);
																	v472 = v505;
																	break 'b84;
																} else {
																	v472 = v356;
																	break 'b84;
																}
															} else {
																v472 = v356;
																break 'b84;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
														v474 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v475 = v474;
														v476 = bic_r(v283, v475);
														v477 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v479 = lda_u32(add64(v477, splat64(36u64 as u64)), v476);
														v480 = bsl_r(v476, v479, splat(0u32 as u32));
														(v507, v508, v509) = (v283, splat(0u32 as u32), v472);
														'l91: loop {
															'b100: {
																v510 = any(&v507);
																if v510 {
																	v520 = clt_r(v508, v480);
																	v523 = and_r(v520, ceq_r(v509, splat(4294967295u32 as u32)));
																	v524 = and_r(v507, v523);
																	v525 = any(&v524);
																	if v525 {
																		v528 = (words2(v508)[first(&v524) & 7] as u32);
																		v529 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v524, v44, v528);
																		v531 = lda_u32(add64(v529, splat64(4u64 as u64)), v524);
																		v532 = ceq_r(v531, splat(0u32 as u32));
																		v533 = v532;
																		v534 = and_r(v524, v533);
																		v536 = lda_u32(add64(v529, splat64(0u64 as u64)), v534);
																		v537 = (((base_on(&v534, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																		v539 = and_r(v532, ceq_r(v536, splat(v537 as u32)));
																		(v542, v543, v544) = (v524, splat(0u32 as u32), v539);
																		'l101: loop {
																			'b106: {
																				v545 = any(&v542);
																				if v545 {
																					v554 = (((v186 as u64)) as *const u32).read_unaligned();
																					v557 = and_r(clt_r(v543, splat(v554 as u32)), v544);
																					v558 = and_r(v542, v557);
																					v559 = any(&v558);
																					if v559 {
																						v562 = add64(v529, splat64(8u64 as u64));
																						v566 = lda_u16(add64(v562, cat_w(mul_r(splat(2u32 as u32), v543), R([vdupq_n_u32(0); 2]))), v558);
																						v567 = v566;
																						v569 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v576 = bsl_r(v558, ceq_r(v567, and_r((lo::<2, 4>(shrv64(splat64(v569 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v543), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v544);
																						if v559 {
																							v580 = bsl_r(v558, add_r(v543, splat(1u32 as u32)), v543);
																							(v542, v543, v544) = (v558, v580, v576);
																							continue 'l101;
																						} else {
																							v547 = v576;
																							break 'b106;
																						}
																					} else {
																						v547 = v544;
																						break 'b106;
																					}
																				} else {
																					v547 = v544;
																					break 'b106;
																				}
																			}
																			'b113: {
																				v549 = ceq_r(v547, R([vdupq_n_u32(0); 2]));
																				v550 = and_r(v524, v549);
																				v551 = bic_r(v524, v550);
																				v552 = any(&v551);
																				if v552 {
																					'b116: {
																						if v552 {
																							v601 = (((v186 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v601)) {
																								(v587, v588) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l119: loop {
																									v589 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																									v590 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, a0, v588);
																									v592 = i5a7d6956e4d7ee6c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v589, 0u32, v587, splat64(((v590 as u64)) as u64));
																									if v552 {
																										v607 = v588.wrapping_add(1u32);
																										if v552 {
																											v610 = (((v186 as u64)) as *const u32).read_unaligned();
																											if ((v607 < v610)) {
																												(v587, v588) = (v592, v607);
																												continue 'l119;
																											} else {
																												v594 = v592;
																												break 'b116;
																											}
																										} else {
																											v594 = v592;
																											break 'b116;
																										}
																									} else {
																										v594 = v592;
																										break 'b116;
																									}
																								}
																							} else {
																								v594 = splat64(2611923443488327891u64 as u64);
																								break 'b116;
																							}
																						} else {
																							v594 = splat64(2611923443488327891u64 as u64);
																							break 'b116;
																						}
																					}
																					v595 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																					v596 = (words2(v508)[first(&v551) & 7] as u32);
																					v597 = id76d4e68c49b1dbd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v595, 0u32, v596, v594);
																					v599 = bsl_r(v551, (lo::<2, 4>(v597)), v509);
																					v585 = v599;
																					break 'b113;
																				} else {
																					v585 = v509;
																					break 'b113;
																				}
																			}
																			if v525 {
																				v617 = bsl_r(v524, add_r(v508, splat(1u32 as u32)), v508);
																				(v507, v508, v509) = (v524, v617, v585);
																				continue 'l91;
																			} else {
																				v512 = v585;
																				break 'b100;
																			}
																		}
																	} else {
																		v512 = v509;
																		break 'b100;
																	}
																} else {
																	v512 = v509;
																	break 'b100;
																}
															}
															v514 = ceq_r(v512, splat(4294967295u32 as u32));
															v515 = bic_r(v283, v514);
															v518 = bsl_r(v283, add_r(v282, bsl_r(v515, v512, v54)), v282);
															(v33, v34, v35) = (v40, v57, v518);
															continue 'l1;
														}
													} else {
														(v33, v34, v35) = (v40, v57, v282);
														continue 'l1;
													}
												}
											} else {
												(v33, v34, v35) = (v40, v57, v282);
												continue 'l1;
											}
										}
									} else {
										(v33, v34, v35) = (v40, v57, v212);
										continue 'l1;
									}
								}
							} else {
								(v33, v34, v35) = (v40, v57, v212);
								continue 'l1;
							}
						} else {
							(v33, v34, v35) = (v40, v57, v80);
							continue 'l1;
						}
					} else {
						(v33, v34, v35) = (v40, v57, v80);
						continue 'l1;
					}
				} else {
					(v33, v34, v35) = (v40, v57, v35);
					continue 'l1;
				}
			} else {
				return v35;
			}
		} else {
			return v35;
		}
	}
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife0a62c1d4be3cfc(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v14: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, a1, splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					v23 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v24 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v19, a0, v9);
					v26 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v19, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v19, 80);
					v29 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v30 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v32 = cge_r(a2, v30);
					v33 = and_r(v19, v32);
					v34 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v35 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v37 = clt_r(a2, v35);
					v38 = bic_r(v33, v37);
					v40 = bsl_r(v33, bsl_r(v38, splat(4294967295u32 as u32), v9), v10);
					v41 = orr_r(v11, v33);
					v42 = bic_r(v19, v41);
					v43 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v44 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
					v45 = bsl_r(v42, v44, v9);
					(v8, v9, v10, v11) = (v42, v45, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife290dc6785afce4(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife4a9879236443b4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v63: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v128: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	'b5: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = fla((cx.fp as u64).wrapping_add(13824), 56);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 8], &v3, 56);
		v30 = fla((cx.fp as u64).wrapping_add(13876), 56);
		v31 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v32 = ceq_r(v31, splat(2u32 as u32));
		v33 = v32;
		v34 = and_r(v3, v33);
		v35 = fla((cx.fp as u64).wrapping_add(13868), 56);
		v36 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v38 = and_r(v32, ceq_r(v36, splat(1u32 as u32)));
		v39 = v38;
		v40 = and_r(v3, v39);
		v41 = fla((cx.fp as u64).wrapping_add(13864), 56);
		v42 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v45 = and_r(v38, cne_r(v42, splat(0u32 as u32)));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words2(iota(0)); stj_u32(v47, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v52 = idcb7b7a949ac45ef(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v47, splat64(a0 as u64), a1, a2, v50);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v47, v54);
			v56 = orr_r(v46, v55);
			v57 = bic_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v63 = (cx.fp as u64).wrapping_add(19456);
				core::ptr::copy((v27 as u64) as *const u8, (v63 as u64) as *mut u8, 56);
				v65 = (((v63 as u64)) as *const u64).read_unaligned();
				v66 = (cx.fp as u64).wrapping_add(19488);
				v67 = (((v66 as u64)) as *const u32).read_unaligned();
				v68 = add_r(splat(v67 as u32), a2);
				v72 = ld_u32((0u64.wrapping_add((v65 as u64))) as *const u8, ix_on(v57, v68), 4);
				v73 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v57, a0, v72);
				v75 = lda_u32(add64(v73, splat64(344u64 as u64)), v57);
				v76 = sub_r(v75, splat(1u32 as u32));
				v77 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v57, a0);
				v80 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v57, v52), 1);
				(v83, v84, v85, v86, v87) = (v57, v80, v56, a6, a6);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v97 = cne_r(v84, splat(0u32 as u32));
							v98 = and_r(v83, v97);
							v99 = any(&v98);
							if v99 {
								'b16: {
									v102 = sub_r(v84, splat(1u32 as u32));
									v103 = i3f0a9efced03688c(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v98, splat64(a0 as u64), a1, v73, v102);
									v104 = v103;
									v105 = and_r(v98, v104);
									v106 = any(&v105);
									if v106 {
										if ((v77 != 0u64)) {
											{ let b = bits(&v105); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v77.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v113 = lda_u64(add64(v73, splat64(600u64 as u64)), v98);
									v114 = mul_r(splat(4u32 as u32), v102);
									v119 = lda_u32(add64(v73, add64(v113, cat_w(v114, R([vdupq_n_u32(0); 2])))), v98);
									v121 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v119.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v122 = and_r(v98, v121);
									v123 = bic_r(v98, v122);
									v124 = bic_r(v123, v85);
									v125 = any(&v124);
									if v125 {
										'b22: {
											cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 8], &v124, 56);
											v132 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v133 = ceq_r(v132, splat(4u32 as u32));
											v134 = v133;
											v135 = and_r(v124, v134);
											v136 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v138 = and_r(v133, ceq_r(v136, splat(1u32 as u32)));
											v139 = v138;
											v140 = and_r(v124, v139);
											v141 = any(&v140);
											if v141 {
												v150 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v140, v73, v102, v76);
												v153 = bsl_r(v140, lt64s(splat64(((v26 as i64)) as u64), v150), v138);
												v156 = v153;
												break 'b22;
											} else {
												v156 = v138;
												break 'b22;
											}
										}
										v157 = v156;
										v158 = and_r(v124, v157);
										v159 = orr_r(v122, v158);
										v160 = bic_r(v124, v159);
										v161 = bic_r(v160, v85);
										v162 = any(&v161);
										if v162 {
											v164 = ic0f6efdf052cd0f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v161, splat64(a0 as u64), a1, v73, v102);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 2]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v85);
											v171 = any(&v170);
											if v171 {
												v175 = i6b89dbf41f673738(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v170, a0, a1, orr_r(v102, splat(2147483648u32 as u32)), (1i64 as i32), a4, a5, v86);
												v176 = bsl_r(v170, v175, v86);
												if a3 {
													v179 = bsl_r(v170, v175, v87);
													v180 = orr_r(v85, v170);
													(v144, v145, v146) = (v180, v176, v179);
													break 'b21;
												} else {
													(v144, v145, v146) = (v85, v176, v87);
													break 'b21;
												}
											} else {
												(v144, v145, v146) = (v85, v86, v87);
												break 'b21;
											}
										} else {
											(v144, v145, v146) = (v85, v86, v87);
											break 'b21;
										}
									} else {
										(v144, v145, v146) = (v85, v86, v87);
										break 'b21;
									}
								}
								v147 = bic_r(v98, v144);
								v148 = any(&v147);
								if v148 {
									v183 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
									v184 = add_r(v183, v114);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v147, v184), 1);
									v188 = bsl_r(v147, v187, v84);
									(v83, v84, v85, v86, v87) = (v147, v188, v144, v145, v146);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v144, v145, v146);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v85, v86, v87);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v85, v86, v87);
							break 'b11;
						}
					}
					v93 = bic_r(v57, v90);
					v94 = bsl_r(v93, v91, v92);
					v61 = v94;
					break 'b5;
				}
			} else {
				v61 = a6;
				break 'b5;
			}
		} else {
			v61 = a6;
			break 'b5;
		}
	}
	return v61;
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife9a85e69706cb97(cx: Cx) {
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
	i51abc81a4fb36812(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifed2892642d3fb22(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v127 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v128 = fla((cx.fp as u64).wrapping_add(33808), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
			v130 = fla((cx.fp as u64).wrapping_add(33812), 64);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(33812)) as *const u8, iota(0), 64);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v133 = (((cx.fp as u64).wrapping_add(33808).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			i0e01d7dcbe1ae4dd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v126, 12u32, v127, v133, v131, v132, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `state_layers`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifeefb2d7a83eb95e(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v57: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a2)[first(&v1) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28) = (v1, splat(a1 as u32), splat(0u32 as u32));
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v31, clt_r(v28, splat(65u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v40 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							v43 = add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
							v44 = fla((cx.fp as u64).wrapping_add(6656), 80);
							v45 = (l64(a0)[first(&v35) & 7] as u64);
							v47 = eq64(a0, splat64(v45 as u64));
							v48 = bic_r(v35, v47);
							v49 = any(&v48);
							if v49 {
								idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, a0, v27);
								v53 = fla((cx.fp as u64).wrapping_add(18432), 80);
								cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v35, 80);
								break 'b11;
							} else {
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, v45, v27);
								v57 = fla((cx.fp as u64).wrapping_add(18432), 80);
								cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v35, 80);
								break 'b11;
							}
						}
						cpy(l64(v43), at((cx.fp as u64).wrapping_add(6656), iota(0), 80), &v35, 80);
						if v36 {
							v67 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v40, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), splat64(52u64 as u64)), v35);
							v68 = bsl_r(v35, v67, v27);
							(v26, v27, v28) = (v35, v68, v40);
							continue 'l3;
						} else {
							v24 = v40;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = ic0aefde46a61d16f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, v14);
			v24 = splat(v22 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `cache_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff17553a6dcc2a7f(cx: Cx, k: R<2>, a0: R<2>, a1: u32, a2: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<2, 4>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff2ee90a34233b21(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v161: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v202: u32;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: R<2>;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v343: u64;
	let mut v344: R<4>;
	let mut v345: u64;
	let mut v300: u32;
	let mut v304: R<2>;
	let mut v306: R<4>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v315: bool;
	let mut v332: R<2>;
	let mut v317: u32;
	let mut v321: R<2>;
	let mut v323: R<4>;
	let mut v328: R<2>;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147) = (v125, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v148 = any(&v143);
						if v148 {
							v155 = clt_r(v144, splat(v136 as u32));
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b23: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v165 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v161 as u32), v144), splat(3u32 as u32))));
									v168 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v156, v165), 1);
									v171 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v168.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
									v172 = and_r(v156, v171);
									v173 = bic_r(v156, v172);
									v174 = bic_r(v173, v124);
									v175 = any(&v174);
									if v175 {
										v178 = i4372547738138374(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v131, v134, v144, v140);
										v179 = v178;
										v180 = and_r(v174, v179);
										v181 = bic_r(v174, v179);
										v182 = and_r(v168, splat(268435455u32 as u32));
										v184 = bsl_r(v180, add_r(v145, v182), v145);
										v186 = bsl_r(v181, add_r(v146, v182), v146);
										v188 = bsl_r(v181, add_r(v147, splat(1u32 as u32)), v147);
										(v191, v192, v193) = (v184, v186, v188);
										break 'b23;
									} else {
										(v191, v192, v193) = (v145, v146, v147);
										break 'b23;
									}
								}
								v194 = bic_r(v156, v124);
								v195 = any(&v194);
								if v195 {
									v198 = bsl_r(v194, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147) = (v194, v198, v191, v192, v193);
									continue 'l13;
								} else {
									(v150, v151, v152) = (v192, v191, v193);
									break 'b18;
								}
							} else {
								(v150, v151, v152) = (v146, v145, v147);
								break 'b18;
							}
						} else {
							(v150, v151, v152) = (v146, v145, v147);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v202 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b28;
							} else {
								v208 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b28;
							}
						}
						v214 = v76.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v139);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v150))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v225 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v126 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v151))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v235 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v126 {
										v242 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v242);
										i910e77ebffe1692a(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v243, v136, v140, 1u32);
										v246 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v248);
										v251 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v251);
										(v255, v256, v257, v258) = (v125, splat(0u32 as u32), splat(v218 as u32), splat(v213 as u32));
										'l37: loop {
											'b42: {
												v259 = any(&v255);
												if v259 {
													v265 = clt_r(v256, splat(v136 as u32));
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b49: {
															v270 = v134.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v275 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v271 as u32), v256), splat(3u32 as u32))));
															v278 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v266, v275), 1);
															v281 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v278.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v124);
															v285 = any(&v284);
															if v285 {
																'b50: {
																	v288 = i4372547738138374(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v131, v134, v256, v140);
																	v289 = v288;
																	v290 = and_r(v284, v289);
																	v291 = bic_r(v284, v289);
																	v292 = any(&v290);
																	if v292 {
																		v300 = (((v270 as u64)) as *const u32).read_unaligned();
																		v304 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v300 as u32), v256), splat(3u32 as u32))));
																		v306 = add64(splat64(v134 as u64), cat_w(v304, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v304); stj_u32(v290, orr_r(splat(268435456u32 as u32), v257), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v311 = bsl_r(v290, add_r(v257, and_r(v278, splat(268435455u32 as u32))), v257);
																		v314 = v311;
																		break 'b50;
																	} else {
																		v314 = v257;
																		break 'b50;
																	}
																}
																v315 = any(&v291);
																if v315 {
																	v317 = (((v270 as u64)) as *const u32).read_unaligned();
																	v321 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v317 as u32), v256), splat(3u32 as u32))));
																	v323 = add64(splat64(v134 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
																	{ let i = words2(v321); stj_u32(v291, orr_r(splat(268435456u32 as u32), v258), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v328 = bsl_r(v291, add_r(v258, and_r(v278, splat(268435455u32 as u32))), v258);
																	(v295, v296) = (v314, v328);
																	break 'b49;
																} else {
																	(v295, v296) = (v314, v258);
																	break 'b49;
																}
															} else {
																(v295, v296) = (v257, v258);
																break 'b49;
															}
														}
														v297 = bic_r(v266, v124);
														v298 = any(&v297);
														if v298 {
															v332 = bsl_r(v297, add_r(v256, splat(1u32 as u32)), v256);
															(v255, v256, v257, v258) = (v297, v332, v295, v296);
															continue 'l37;
														} else {
															(v261, v262) = (v296, v295);
															break 'b42;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b42;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b42;
												}
											}
											if v126 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v125)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v262)[last(&v125)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v343 = v252.wrapping_add(336u64);
												v344 = cat_w(v152, R([vdupq_n_u32(0); 2]));
												v345 = (((v343 as u64)) as *const u64).read_unaligned();
												(((v343 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v345 as u64), v344))[last(&v125)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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
	}
}

/// `wave_retract_write`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff375c4ab42d9af9(cx: Cx) {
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
	id448f52b3bf7c99a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iffd29a8454895828(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

