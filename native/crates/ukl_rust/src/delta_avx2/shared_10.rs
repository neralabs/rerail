//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `pl_fold`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f8834a6818cb9b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v119: R<2>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v266: bool;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v173: R<2>;
	let mut v281: u32;
	let mut v282: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v189: bool;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v295: u32;
	let mut v298: R<1>;
	let mut v302: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v191: R<1>;
	let mut v261: u32;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v324: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v327: R<2>;
	let mut v550: u64;
	let mut v328: R<2>;
	let mut v551: u64;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v325: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v346: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v226: u32;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v351: bool;
	let mut v410: R<1>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<2>;
	let mut v436: R<1>;
	let mut v437: u32;
	let mut v438: R<2>;
	let mut v439: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v353: R<1>;
	let mut v440: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v462: R<1>;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v385: R<1>;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v528: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: u32;
	let mut v539: R<2>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v397: R<1>;
	let mut v545: R<1>;
	v10 = k;
	v46 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v48 = add_r(splat(336u32 as u32), mul_r(splat(4480u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ldg_u32_o(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		v92 = fla((fp as u64).wrapping_add(9472), 64);
		v93 = (fp as u64).wrapping_add(9472);
		v94 = (fp as u64).wrapping_add(28672);
		i052c5674c8e7d870(cx, fp.wrapping_add(17920), v89, a0, a1, a2, a3, a4, v55, v93.wrapping_sub(v94));
		v98 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v99 = add_r(v48, splat(424u32 as u32));
		v100 = add_r(v99, splat(0u32 as u32));
		v103 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v100), 1);
		v105 = ne64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
		v106 = add_r(v99, splat(4u32 as u32));
		v109 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v106), 1);
		v110 = add_r(v55, splat(48u32 as u32));
		(v113, v114, v115, v116) = (v89, 0u32, splat64(0u64 as u64), v110);
		'l3: loop {
			'b8: {
				v117 = any(&v113);
				if v117 {
					v121 = clt_r(splat(v114 as u32), v75);
					v122 = (v114 < 64u32);
					v124 = and_r(v121, splat(if v122 { u32::MAX } else { 0 }));
					v125 = and_r(v113, v124);
					v126 = any(&v125);
					if v126 {
						'b12: {
							if v122 {
								v131 = 4u32.wrapping_mul(v114);
								v132 = add_r(v99, splat(v131 as u32));
								v135 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v125, v132), 1);
								v136 = cat_w(v135, R([vdupq_n_u32(0); 1]));
								v139 = v136;
								break 'b12;
							} else {
								v139 = splat64(0u64 as u64);
								break 'b12;
							}
						}
						'b21: {
							v140 = add_r(v48, splat(680u32 as u32));
							v141 = 4u32.wrapping_mul(v114);
							v142 = add_r(v140, splat(v141 as u32));
							v145 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v125, v142), 1);
							v146 = cat_w(v145, R([vdupq_n_u32(0); 1]));
							v148 = lt64(splat64(0u64 as u64), v139);
							v149 = and_r(v125, v148);
							v150 = any(&v149);
							if v150 {
								v153 = add64(v115, add64(v139, v146));
								v155 = lt64(v153, v115);
								v156 = bic_r(v149, v155);
								v158 = bsl_w(v149, bsl_w(v156, v153, splat64(18446744073709551615u64 as u64)), v115);
								v159 = add_r(v116, splat(16u32 as u32));
								v162 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v149, v159), 1);
								v164 = sx64(v162);
								v165 = add_r(v116, splat(20u32 as u32));
								v168 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v149, v165), 1);
								v170 = sx64(v168);
								(v186, v187, v188) = (v149, 0u32, splat(4294967295u32 as u32));
								'l20: loop {
									'b33: {
										v189 = any(&v186);
										if v189 {
											v198 = clt_r(splat(v187 as u32), v98);
											v201 = and_r(v198, ceq_r(v188, splat(4294967295u32 as u32)));
											v202 = and_r(v186, v201);
											v203 = any(&v202);
											if v203 {
												'b43: {
													v206 = i0f16be80a719991b(cx, fp.wrapping_add(17920), v202, splat64(a0 as u64), v92, splat(v187 as u32));
													v207 = id773ebb9e690cae7(cx, fp.wrapping_add(25600), v202, a0, v46, v206, 2u32);
													v208 = eq64(v207, v164);
													v209 = v208;
													v210 = and_r(v202, v209);
													v211 = any(&v210);
													if v211 {
														v214 = id773ebb9e690cae7(cx, fp.wrapping_add(25600), v210, a0, v46, v206, 3u32);
														v216 = bsl_r(v210, eq64(v214, v170), v208);
														v219 = v216;
														break 'b43;
													} else {
														v219 = v208;
														break 'b43;
													}
												}
												v220 = v219;
												v221 = and_r(v202, v220);
												v222 = bsl_r(v221, splat(v187 as u32), v188);
												v223 = bic_r(v202, v88);
												v224 = any(&v223);
												if v224 {
													v226 = v187.wrapping_add(1u32);
													(v186, v187, v188) = (v223, v226, v222);
													continue 'l20;
												} else {
													v191 = v222;
													break 'b33;
												}
											} else {
												v191 = v188;
												break 'b33;
											}
										} else {
											v191 = v188;
											break 'b33;
										}
									}
									v192 = bic_r(v149, v88);
									v194 = cne_r(v191, splat(4294967295u32 as u32));
									v195 = and_r(v192, v194);
									v196 = any(&v195);
									if v196 {
										'b51: {
											v229 = add_r(v48, splat(936u32 as u32));
											v231 = add_r(v229, mul_r(splat(8u32 as u32), v191));
											v233 = add64(splat64(a3 as u64), cat_w(v231, R([vdupq_n_u32(0); 1])));
											v234 = v114.wrapping_add(1u32);
											if ((v234 < 64u32)) {
												v238 = 4u32.wrapping_mul(v234);
												v239 = add_r(v99, splat(v238 as u32));
												v242 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v195, v239), 1);
												v243 = cat_w(v242, R([vdupq_n_u32(0); 1]));
												v246 = v243;
												break 'b51;
											} else {
												v246 = splat64(0u64 as u64);
												break 'b51;
											}
										}
										v247 = ic41a12a74b98ba04(cx, fp.wrapping_add(17920), v195, v246, 65536u64);
										{ let i = words1(v231); stj_u64(v195, ({ let w0 = l64(v247); let w1 = l64(v139); let mut _o = [0u64; 8]; let mut _m = bits(&v195); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v250 = add_r(v48, splat(1448u32 as u32));
										v252 = add_r(v250, mul_r(splat(4u32 as u32), v191));
										v254 = add64(splat64(a3 as u64), cat_w(v252, R([vdupq_n_u32(0); 1])));
										v255 = add_r(v116, splat(28u32 as u32));
										v258 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v195, v255), 1);
										{ let i = words1(v252); stj_u32(v195, v258, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v173 = v158;
										break 'b21;
									} else {
										v173 = v158;
										break 'b21;
									}
								}
							} else {
								v173 = v115;
								break 'b21;
							}
						}
						v174 = add_r(v116, splat(8u32 as u32));
						v177 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v125, v174), 1);
						v182 = bsl_r(v125, add_r(v116, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v177)))), v116);
						v183 = bic_r(v125, v88);
						v184 = any(&v183);
						if v184 {
							v261 = v114.wrapping_add(1u32);
							(v113, v114, v115, v116) = (v183, v261, v173, v182);
							continue 'l3;
						} else {
							v119 = v173;
							break 'b8;
						}
					} else {
						v119 = v115;
						break 'b8;
					}
				} else {
					v119 = v115;
					break 'b8;
				}
			}
			(v264, v265) = (v89, 0u32);
			'l11: loop {
				'b19: {
					v266 = any(&v264);
					if v266 {
						v273 = clt_r(splat(v265 as u32), add_r(v75, splat(1u32 as u32)));
						v276 = and_r(v273, splat(if ((v265 < 64u32)) { u32::MAX } else { 0 }));
						v277 = and_r(v264, v276);
						v278 = any(&v277);
						if v278 {
							v281 = 4u32.wrapping_mul(v265);
							v282 = add_r(v99, splat(v281 as u32));
							{ let i = words1(v282); stj_u32(v277, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v287 = add_r(add_r(v48, splat(680u32 as u32)), splat(v281 as u32));
							{ let i = words1(v287); stj_u32(v277, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v291 = bic_r(v277, v88);
							v292 = any(&v291);
							if v292 {
								v295 = v265.wrapping_add(1u32);
								(v264, v265) = (v291, v295);
								continue 'l11;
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
				'b30: {
					v268 = v105;
					v269 = and_r(v89, v268);
					v270 = any(&v269);
					if v270 {
						v298 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v298, 1, v269, v109);
						v302 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v302, 1, v269, v119);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b42: {
					v308 = add_r(v48, splat(16u32 as u32));
					v311 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v308), 1);
					v313 = ceq_r(v311, splat(0u32 as u32));
					v314 = and_r(v89, v313);
					v315 = bic_r(v89, v313);
					v316 = any(&v314);
					if v316 {
						'b46: {
							v319 = cne_r(v63, splat(4294967295u32 as u32));
							v320 = and_r(v314, v319);
							v321 = any(&v320);
							if v321 {
								v327 = fla((fp as u64).wrapping_add(15360), 4);
								v550 = (fp as u64).wrapping_add(15360);
								v328 = fla((fp as u64).wrapping_add(15616), 4);
								v551 = (fp as u64).wrapping_add(15616);
								v329 = i5e2c9ff0a65eb04e(cx, fp.wrapping_add(17920), v320, splat64(a0 as u64), v92, v63, v550, v551);
								v330 = cne_r(v329, splat(4294967295u32 as u32));
								v331 = v330;
								v332 = and_r(v320, v331);
								v333 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v335 = and_r(v330, cne_r(v333, splat(4294967295u32 as u32)));
								v336 = v335;
								v337 = and_r(v320, v336);
								v338 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v339 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v342 = bsl_r(v320, and_r(v335, cne_r(v338, v339)), splat(if false { u32::MAX } else { 0 }));
								v345 = v342;
								break 'b46;
							} else {
								v345 = splat(if false { u32::MAX } else { 0 });
								break 'b46;
							}
						}
						v346 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v314, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						(v349, v350) = (v314, v345);
						'l52: loop {
							'b63: {
								v351 = any(&v349);
								if v351 {
									v359 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v360 = clt_r(v359, v98);
									v363 = and_r(v360, ceq_r(v350, R([vdupq_n_u32(0); 1])));
									v364 = and_r(v349, v363);
									v365 = any(&v364);
									if v365 {
										'b71: {
											v368 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v369 = cne_r(v368, v63);
											v370 = v369;
											v371 = and_r(v364, v370);
											v372 = any(&v371);
											if v372 {
												v375 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v376 = ibd42cc8bc9026950(cx, fp.wrapping_add(17920), v371, splat64(a0 as u64), v92, v375);
												v377 = bsl_r(v371, v376, v369);
												v380 = v377;
												break 'b71;
											} else {
												v380 = v369;
												break 'b71;
											}
										}
										'b83: {
											v381 = v380;
											v382 = and_r(v364, v381);
											v383 = any(&v382);
											if v383 {
												v385 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v386 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v382) as u64 * 4)) as *const u32).read_unaligned();
												v387 = idd4260b4df02e2b7(cx, fp.wrapping_add(17920), v382, splat64(a0 as u64), v92, v386);
												v389 = bsl_r(v382, lt64(splat64(0u64 as u64), v387), v380);
												v392 = v389;
												break 'b83;
											} else {
												v392 = v380;
												break 'b83;
											}
										}
										v393 = bsl_r(v364, v392, v350);
										v394 = bic_r(v364, v88);
										v395 = any(&v394);
										if v395 {
											v397 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											{ let v = add_r(v397, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v394, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											(v349, v350) = (v394, v393);
											continue 'l52;
										} else {
											v353 = v393;
											break 'b63;
										}
									} else {
										v353 = v350;
										break 'b63;
									}
								} else {
									v353 = v350;
									break 'b63;
								}
							}
							v354 = bic_r(v314, v88);
							v355 = v353;
							v356 = and_r(v354, v355);
							v357 = bsl_r(v356, splat(1u32 as u32), splat(0u32 as u32));
							v324 = v357;
							break 'b42;
						}
					} else {
						v324 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b55: {
					v325 = any(&v315);
					if v325 {
						v403 = cne_r(v311, splat(4u32 as u32));
						v404 = and_r(v315, v403);
						v405 = any(&v404);
						if v405 {
							v410 = add_r(v48, splat(408u32 as u32));
							v413 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v404, v410), 1);
							v414 = add_r(v48, splat(0u32 as u32));
							v417 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v404, v414), 1);
							v418 = v417;
							v419 = add_r(v48, splat(420u32 as u32));
							v422 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v404, v419), 1);
							v423 = cat_w(v422, R([vdupq_n_u32(0); 1]));
							v424 = v418;
							v426 = lt64(splat64(1u64 as u64), v423);
							v427 = bic_r(v404, v426);
							v429 = ia85e6cf51a4b2785(cx, fp.wrapping_add(17920), v404, v424, bsl_w(v427, splat64(1u64 as u64), v423));
							v431 = lt64(splat64(1u64 as u64), v413);
							v432 = bic_r(v404, v431);
							v433 = bsl_w(v432, splat64(1u64 as u64), v413);
							(v436, v437, v438, v439) = (v404, 0u32, v433, splat(if false { u32::MAX } else { 0 }));
							'l58: loop {
								'b70: {
									v440 = any(&v436);
									if v440 {
										v448 = clt_r(splat(v437 as u32), v98);
										v449 = and_r(v436, v448);
										v450 = any(&v449);
										if v450 {
											'b80: {
												v453 = ibd42cc8bc9026950(cx, fp.wrapping_add(17920), v449, splat64(a0 as u64), v92, splat(v437 as u32));
												v455 = ceq_r(v453, R([vdupq_n_u32(0); 1]));
												v456 = and_r(v449, v455);
												v457 = bic_r(v449, v456);
												v458 = bic_r(v457, v88);
												v459 = any(&v458);
												if v459 {
													'b84: {
														v462 = add_r(v48, splat(152u32 as u32));
														v463 = 4u32.wrapping_mul(v437);
														v464 = add_r(v462, splat(v463 as u32));
														v467 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v458, v464), 1);
														v468 = cat_w(v467, R([vdupq_n_u32(0); 1]));
														v469 = idd4260b4df02e2b7(cx, fp.wrapping_add(17920), v458, splat64(a0 as u64), v92, v437);
														v470 = lt64(splat64(0u64 as u64), v468);
														v473 = and_r(v470, lt64(v468, v469));
														v474 = and_r(v458, v473);
														v475 = any(&v474);
														if v475 {
															v483 = ia85e6cf51a4b2785(cx, fp.wrapping_add(17920), v474, v438, v469);
															v485 = bsl_w(v474, ({ let w0 = l64(v483); let w1 = l64(v468); let mut _o = [0u64; 8]; let mut _m = bits(&v474); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), v438);
															v488 = v485;
															break 'b84;
														} else {
															v488 = v438;
															break 'b84;
														}
													}
													v489 = eq64(v413, splat64(0u64 as u64));
													v490 = v489;
													v491 = and_r(v458, v490);
													v493 = add_r(add_r(v48, splat(88u32 as u32)), splat(v437 as u32));
													v496 = ld_u8(base_on(&v491, 0u64.wrapping_add((a3 as u64))), ix_on(v491, v493), 1);
													v499 = and_r(v489, cne_r(v496, splat(0u32 as u32)));
													v500 = v499;
													v501 = and_r(v458, v500);
													v503 = lt64(splat64(1u64 as u64), v468);
													v504 = bic_r(v501, v503);
													v509 = and_r(v499, ge64(v469, mul64(splat64(2u64 as u64), bsl_w(v504, splat64(1u64 as u64), v468))));
													v510 = and_r(v458, v509);
													v511 = bsl_r(v510, splat(if true { u32::MAX } else { 0 }), v439);
													(v478, v479) = (v488, v511);
													break 'b80;
												} else {
													(v478, v479) = (v438, v439);
													break 'b80;
												}
											}
											v480 = bic_r(v449, v88);
											v481 = any(&v480);
											if v481 {
												v513 = v437.wrapping_add(1u32);
												(v436, v437, v438, v439) = (v480, v513, v478, v479);
												continue 'l58;
											} else {
												(v442, v443) = (v478, v479);
												break 'b70;
											}
										} else {
											(v442, v443) = (v438, v439);
											break 'b70;
										}
									} else {
										(v442, v443) = (v438, v439);
										break 'b70;
									}
								}
								v444 = bic_r(v404, v88);
								v445 = any(&v444);
								if v445 {
									'b89: {
										v516 = and_r(v444, v268);
										v517 = any(&v516);
										if v517 {
											'b92: {
												v520 = lt64(v429, splat64(250u64 as u64));
												v522 = and_r(v520, ge64(v413, splat64(250u64 as u64)));
												v523 = v522;
												v524 = bic_r(v516, v523);
												v525 = any(&v524);
												if v525 {
													v539 = i98ea38baec1384b9(cx, fp.wrapping_add(17920), v524, 8u64, v429);
													v541 = bsl_r(v524, lt64(v539, v413), v522);
													v544 = v541;
													break 'b92;
												} else {
													v544 = v522;
													break 'b92;
												}
											}
											v545 = bsl_r(v516, v544, v105);
											v528 = v545;
											break 'b89;
										} else {
											v528 = v105;
											break 'b89;
										}
									}
									v529 = v528;
									v530 = and_r(v444, v529);
									v531 = bic_r(v444, v529);
									v532 = bsl_r(v530, splat(2u32 as u32), v324);
									v535 = orr_r(ge64(v442, splat64(250u64 as u64)), v443);
									v536 = and_r(v531, v535);
									v537 = bsl_r(v536, splat(1u32 as u32), v532);
									v408 = v537;
									break 'b55;
								} else {
									v408 = v324;
									break 'b55;
								}
							}
						} else {
							v408 = v324;
							break 'b55;
						}
					} else {
						v408 = v324;
						break 'b55;
					}
				}
				if v90 {
					{ let i = words1(v56); stj_u32(v89, v408, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `intern_made_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fa54f0b0c2f7a03(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i2a9a8b2607c71d00(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fba7519e54b3963(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i1fbf4fccf61dfe87(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i2f3630d53a8a1a8e(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = iadec31975c40f270(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						stj_u64(v31, v44, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 32);
			v55 = fla((fp as u64).wrapping_add(8192), 12);
			v56 = i7be1ab5c21f5c9a2(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = i6c2029adf23c09f0(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fbf4fccf61dfe87(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
		v19 = cne_r(v17, splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		if ((a2 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v27 = 1u32;
				break 'b3;
			} else {
				v27 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return bsl_r(v21, splat(v27 as u32), splat(a2 as u32));
}

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ffbc3594c24d2b6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i888b3ca38a48d580(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fffe0bc9778da50(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ie01560937d9080f8(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2032b3530aa5753e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: i32;
	let mut v31: R<1>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<1>;
	let mut v41: R<1>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = if6753f5de551142e(cx, fp.wrapping_add(4608), v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4608), v1, a0, v17);
					if ((v27 != v28)) {
						'b10: {
							if ((v27 < v28)) {
								v48 = (-1i64 as i32);
								break 'b10;
							} else {
								v48 = (1i64 as i32);
								break 'b10;
							}
						}
						v49 = orr_r(v18, v1);
						(v41, v42) = (v49, v48);
						break 'b9;
					} else {
						(v41, v42) = (v18, v19);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = any(&v43);
				if v44 {
					v51 = v17.wrapping_add(1u32);
					if v44 {
						if ((v51 < a3)) {
							(v17, v18, v19) = (v51, v41, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v41, v42);
							break 'b4;
						}
					} else {
						(v31, v32) = (v41, v42);
						break 'b4;
					}
				} else {
					(v31, v32) = (v41, v42);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v7, v14);
			break 'b4;
		}
	}
	v33 = bic_r(v1, v31);
	return (if any(&v33) { (0i64 as i32) } else { v32 });
}

/// `sk_end_few`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20c814a21d1e3bb1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<1>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<1>;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v214: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v215: u64;
	let mut v167: u32;
	let mut v224: u32;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u64;
	let mut v238: i64;
	let mut v240: i64;
	let mut v258: u32;
	let mut v250: u32;
	let mut v259: u64;
	let mut v261: u64;
	let mut v262: u8;
	let mut v271: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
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
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<1, 2>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words1(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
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
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i4b0077854d52da7c(cx, fp.wrapping_add(2560), v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i04c34db089ef8fd6(cx, fp.wrapping_add(2560), v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i40a2cc387650efb4(cx, fp.wrapping_add(2560), v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = ib4989d12c4473453(cx, fp.wrapping_add(2560), v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				if v184 {
					v214 = 0u32;
					'l56: loop {
						v215 = a0.wrapping_add(51536u64);
						(((v215.wrapping_add((((v214 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v224 = v214.wrapping_add(1u32);
							if v184 {
								if ((v224 < 8192u32)) {
									v214 = v224;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v232 = 0u32;
						'l79: loop {
							v233 = a0.wrapping_add(1360u64);
							v236 = v233.wrapping_add((((v232 as u64)).wrapping_mul(16u64)));
							v238 = (((v236.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v240 = (((v236.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							ic90b0f01c0ce8480(cx, fp.wrapping_add(2560), v177, a0, v238, ((v240 as u64)));
							if v184 {
								v250 = v232.wrapping_add(1u32);
								if v184 {
									if ((v250 < v32)) {
										v232 = v250;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				if0e305a69b85395c(cx, fp.wrapping_add(2560), v177, a0, a1, a2);
				if v184 {
					v258 = 0u32;
					'l84: loop {
						v259 = a0.wrapping_add(80u64);
						v261 = v259.wrapping_add(((v258 as u64)));
						v262 = id477045bfe6b41d1(cx, fp.wrapping_add(3584), v177, a0, v258);
						(((v261 as u64)) as *mut u8).write_unaligned(v262);
						if v184 {
							v271 = v258.wrapping_add(1u32);
							if v184 {
								if ((v271 < 256u32)) {
									v258 = v271;
									continue 'l84;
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
				} else {
					break 'b85;
				}
			}
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `po_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20f0427d937ec76d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: i64;
	let mut v19: i64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v19 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v21 = clt_r(a2, splat(64u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			v26 = v15.wrapping_add(1704u32);
			v28 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), a2));
			v31 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v22, v28), 1);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v35 = any(&v23);
		if v35 {
			v37 = i2da687e7f89583ec(cx, fp.wrapping_add(9728), v23, a0, v17, v19, a2);
			v38 = bsl_r(v23, v37, v34);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v34;
			break 'b6;
		}
	}
	return v41;
}

/// `px_hash_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20f2e4993f7a118f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }])));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = ic3769cb257134eb6(cx, fp.wrapping_add(2048), v24, a0, a1, splat(v18 as u32));
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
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
		return eor_r(v43, R([{ let r = 0usize; vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	}
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21317894ab16cf36(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v14: R<1>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v124: R<1>;
	let mut v121: u32;
	let mut v122: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v138: R<1>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v407: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v208: R<1>;
	let mut v419: u64;
	let mut v421: R<1>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v224: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v225: R<2>;
	let mut v227: u64;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v301: u32;
	let mut v243: u32;
	let mut v251: u32;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v253: u64;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: R<2>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v269: u32;
	let mut v277: u32;
	let mut v312: u32;
	let mut v313: u32;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v340: R<1>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v376: R<1>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v291: u32;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (fp as u64).wrapping_add(8704);
	v72 = (fp as u64).wrapping_add(44544);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27648), v14, v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(8704), 176);
	v76 = (l64(v75)[first(&v14) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = i1589d6829c219f01(cx, fp.wrapping_add(27648), v14, a29);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = i31c96e1c255d59d3(cx, fp.wrapping_add(27648), v14, v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v69) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = a29.wrapping_sub(v82);
			v100 = ceq_r(a30, splat(0u32 as u32));
			v101 = and_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v104 = a27.wrapping_add(0u64);
					v109 = (((v96.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = (v98 >= v109);
					if v110 {
						v124 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v121 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v122 = (v121 != 0u32);
							if v122 {
								v137 = splat(if v122 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v133 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v135 = bsl_r(v101, splat(if ((v133 != 0u32)) { u32::MAX } else { 0 }), splat(if v122 { u32::MAX } else { 0 }));
								v137 = v135;
								break 'b13;
							}
						}
						v138 = bsl_r(v101, v137, splat(if v110 { u32::MAX } else { 0 }));
						v124 = v138;
						break 'b8;
					}
				}
				v125 = v124;
				v126 = bic_r(v101, v125);
				v128 = (words1(bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)))[first(&v101) & 7] as u32);
				(((v104 as u64)) as *mut u32).write_unaligned(v128);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v115 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v116 = (v115 != 0u32);
		if v116 {
			return ;
		} else {
			'b16: {
				v141 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v89 as u64) as *const u8, (v141 as u64) as *mut u8, 24);
				v144 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v145 = i3da52405010071fc(cx, fp.wrapping_add(27648), v14, v71, v144);
				v147 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = i3da52405010071fc(cx, fp.wrapping_add(27648), v14, v71, v147);
				v149 = (((v141 as u64)) as *const u64).read_unaligned();
				v150 = (v149 as u32);
				v152 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v152 < v154)) {
					v159 = v152;
					break 'b16;
				} else {
					v159 = v154;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v159)) {
					(v162, v163, v164, v165) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v166 = add_r(splat(v162 as u32), a30);
							v167 = clt_r(v166, splat(v159 as u32));
							v168 = v167;
							v169 = and_r(v14, v168);
							v170 = any(&v169);
							if v170 {
								v185 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v186 = mul_r(splat(4u32 as u32), v166);
								v191 = ld_u32((0u64.wrapping_add((v185 as u64)).wrapping_add((v145 as u64))) as *const u8, ix_on(v169, v186), 1);
								v193 = bsl_r(v169, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v191.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v167);
								v196 = v193;
								break 'b25;
							} else {
								v196 = v167;
								break 'b25;
							}
						}
						'b33: {
							v197 = v196;
							v198 = and_r(v14, v197);
							v199 = any(&v198);
							if v199 {
								'b35: {
									v201 = (fp as u64).wrapping_add(21004);
									v202 = (((v201 as u64)) as *const u32).read_unaligned();
									v203 = fla((fp as u64).wrapping_add(24064), 12);
									v204 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v224 = 0u32;
										'l34: loop {
											v225 = fla((fp as u64).wrapping_add(34560), 32);
											v227 = ((v224 as u64)).wrapping_mul(8u64);
											v228 = add64(v225, splat64(v227 as u64));
											v230 = ie250cbed1a946b99(cx, fp.wrapping_add(36352), v198, v145, v166, v202.wrapping_add(v224));
											stj_u64(v198, v230, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v227 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v243 = v224.wrapping_add(1u32);
												if v199 {
													if ((v243 < 4u32)) {
														v224 = v243;
														continue 'l34;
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
									} else {
										break 'b35;
									}
								}
								'b46: {
									v233 = fla((fp as u64).wrapping_add(34560), 32);
									v234 = i7be1ab5c21f5c9a2(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v203);
									v235 = bsl_r(v198, v234, splat(if false { u32::MAX } else { 0 }));
									v236 = (fp as u64).wrapping_add(21008);
									v237 = (((v236 as u64)) as *const u32).read_unaligned();
									v238 = fla((fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v251 = 0u32;
										'l45: loop {
											v253 = ((v251 as u64)).wrapping_mul(8u64);
											v254 = add64(v233, splat64(v253 as u64));
											v256 = ie250cbed1a946b99(cx, fp.wrapping_add(36352), v198, v145, v166, v237.wrapping_add(v251));
											stj_u64(v198, v256, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v253 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v269 = v251.wrapping_add(1u32);
												if v199 {
													if ((v269 < 4u32)) {
														v251 = v269;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v259 = i7be1ab5c21f5c9a2(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v238);
									v261 = bsl_r(v198, and_r(v259, v235), splat(if false { u32::MAX } else { 0 }));
									v262 = (fp as u64).wrapping_add(21012);
									v263 = (((v262 as u64)) as *const u32).read_unaligned();
									v264 = fla((fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v277 = 0u32;
										'l58: loop {
											v279 = ((v277 as u64)).wrapping_mul(8u64);
											v280 = add64(v233, splat64(v279 as u64));
											v282 = ie250cbed1a946b99(cx, fp.wrapping_add(36352), v198, v145, v166, v263.wrapping_add(v277));
											stj_u64(v198, v282, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v279 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v291 = v277.wrapping_add(1u32);
												if v199 {
													if ((v291 < 4u32)) {
														v277 = v291;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v285 = i7be1ab5c21f5c9a2(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v264);
								v287 = bsl_r(v198, and_r(v285, v261), splat(if false { u32::MAX } else { 0 }));
								v208 = v287;
								break 'b33;
							} else {
								v208 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v209 = v208;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = (fp as u64).wrapping_add(26112);
							v213 = (fp as u64).wrapping_add(30720);
							icabe9f72f5ce9c33(cx, fp.wrapping_add(27648), v14, v211, a30, a31, a27, v212.wrapping_sub(v213));
							v218 = and_r(v196, ceq_r(v208, R([vdupq_n_u32(0); 1])));
							v219 = bic_r(v14, v218);
							v221 = i943a3875a0a760bb(cx, fp.wrapping_add(27648), v14, bsl_r(v219, splat(4294967295u32 as u32), v166), a30, a31, a27);
							if ((v221 < v163)) {
								v301 = v221;
								break 'b42;
							} else {
								v301 = v163;
								break 'b42;
							}
						}
						'b55: {
							v302 = and_r(v14, v209);
							v303 = any(&v302);
							if v303 {
								v305 = fla((fp as u64).wrapping_add(25096), 12);
								v306 = ld_u32(((fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v307 = R([{ let r = 0usize; vshlq_u32(v306.0[r], vdupq_n_s32(-3)) }]);
								v310 = v307;
								break 'b55;
							} else {
								v310 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v312 = i8e40625a592b06d0(cx, fp.wrapping_add(27648), v14, bsl_r(v210, splat(0u32 as u32), v310), a30, a31, a27);
							v313 = v164.wrapping_add(v312);
							if v303 {
								v315 = fla((fp as u64).wrapping_add(26112), 8);
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v165, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v148 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = ie250cbed1a946b99(cx, fp.wrapping_add(27648), v302, v145, v166, v325);
								{ let i = words1(v321); stj_u64(v302, v326, |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v148 as u64), cat_w(v331, R([vdupq_n_u32(0); 1])));
								v334 = fla((fp as u64).wrapping_add(24064), 12);
								v335 = ld_u32(((fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words1(v331); stj_u64(v302, cat_w(v335, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v148 as u64), cat_w(v340, R([vdupq_n_u32(0); 1])));
								v343 = fla((fp as u64).wrapping_add(24576), 12);
								v344 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words1(v340); stj_u64(v302, cat_w(v344, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v148 as u64), cat_w(v349, R([vdupq_n_u32(0); 1])));
								v352 = fla((fp as u64).wrapping_add(25088), 12);
								v353 = ld_u32(((fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words1(v349); stj_u64(v302, cat_w(v353, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v148 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
								v361 = fla((fp as u64).wrapping_add(24068), 12);
								v362 = ld_u32(((fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words1(v358); stj_u64(v302, cat_w(v362, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v148 as u64), cat_w(v367, R([vdupq_n_u32(0); 1])));
								v370 = fla((fp as u64).wrapping_add(24072), 12);
								v371 = ld_u32(((fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words1(v367); stj_u64(v302, cat_w(v371, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v148 as u64), cat_w(v376, R([vdupq_n_u32(0); 1])));
								v379 = fla((fp as u64).wrapping_add(24580), 12);
								v380 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words1(v376); stj_u64(v302, cat_w(v380, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v148 as u64), cat_w(v385, R([vdupq_n_u32(0); 1])));
								v388 = fla((fp as u64).wrapping_add(24584), 12);
								v389 = ld_u32(((fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words1(v385); stj_u64(v302, cat_w(v389, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v165, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v162.wrapping_add(a31);
							if v397 {
								if ((v399 < v159)) {
									(v162, v163, v164, v165) = (v399, v301, v313, v396);
									continue 'l19;
								} else {
									(v172, v173, v174) = (v301, v396, v313);
									break 'b20;
								}
							} else {
								(v172, v173, v174) = (v301, v396, v313);
								break 'b20;
							}
						} else {
							(v172, v173, v174) = (v301, v396, v313);
							break 'b20;
						}
					}
				} else {
					(v172, v173, v174) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v177 = cne_r(a30, splat(0u32 as u32));
			v178 = and_r(v14, v177);
			v179 = bic_r(v14, v178);
			v180 = any(&v179);
			if v180 {
				'b30: {
					v407 = v148.wrapping_add(336u64);
					if ((v172 != 4294967295u32)) {
						v411 = (fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = i5d4f6c3549a7980e(cx, fp.wrapping_add(27648), v179, v145, v172, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v148.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v173));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 1])))[last(&v179)] as u64));
				v424 = v148.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v173, R([vdupq_n_u32(0); 1])))[last(&v179)] as u64));
				v427 = v148.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v174 as u64)));
				(((v97.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i215034cb12c523b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]));
			v47 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(7680), v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21731486b9965433(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i217fcda369c8f66c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = id360ee0b8b092c13(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i55597ab92e11996d(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i1426f4aa33195dc7(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `probe_built`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22369daeffebf120(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v32: R<2>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v42: R<2>;
	let mut v58: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<1>;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v15 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = idf16a263c372c595(cx, fp.wrapping_add(12800), v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = (l64(a0)[first(&v46) & 7] as u64);
								v53 = eq64(a0, splat64(v51 as u64));
								v54 = bic_r(v46, v53);
								v55 = any(&v54);
								if v55 {
									v58 = (fp as u64).wrapping_add(7168);
									v59 = (fp as u64).wrapping_add(21504);
									i65e65f30ed254d82(cx, fp.wrapping_add(12800), v46, a0, v35, v58.wrapping_sub(v59));
									break 'b15;
								} else {
									v63 = (fp as u64).wrapping_add(7168);
									v64 = (fp as u64).wrapping_add(21504);
									i74545e635a39fc7e(cx, fp.wrapping_add(12800), v46, v51, v35, v63.wrapping_sub(v64));
									break 'b15;
								}
							}
							'b18: {
								v69 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = id45a0549dfa137e6(cx, fp.wrapping_add(12800), v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 1]));
									v87 = lda_u64(a4, v82);
									sta_u64(a4, v82, add64(v87, v86));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i224e828eff68bf28(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v16: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v188: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v218: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v260: u32;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v235: R<1>;
	let mut v237: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v250: u32;
	let mut v254: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: u32;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: u64;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v337: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v357: R<1>;
	let mut v359: u32;
	let mut v363: R<1>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (fp as u64).wrapping_add(7936);
	v70 = (fp as u64).wrapping_add(45568);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(28672), v16, v69.wrapping_sub(v70));
	v73 = fla((fp as u64).wrapping_add(7936), 176);
	v74 = (l64(v73)[first(&v16) & 7] as u64);
	core::ptr::copy((v74 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v76 = i1589d6829c219f01(cx, fp.wrapping_add(28672), v16, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = i31c96e1c255d59d3(cx, fp.wrapping_add(28672), v16, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v67) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v96 = v95.wrapping_add(360u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = (v97 != 0u32);
			if v98 {
				v105 = v98;
				break 'b5;
			} else {
				v102 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v103 = (v102 != 0u32);
				v105 = v103;
				break 'b5;
			}
		}
		if v105 {
			return ;
		} else {
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v16, v117);
			v119 = bic_r(v16, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (((v84.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v124 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v123);
				v126 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v126);
				v129 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v130 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v129);
				v132 = (((v84.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v132);
				v135 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v135);
				v138 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v139 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v138);
				v140 = v136.wrapping_add(324u64);
				v141 = (((v140 as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v141 as u32), v110), splat(3u32 as u32))));
				v148 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v119, v145), 1);
				v150 = cne_r(v148, splat(1610612737u32 as u32));
				v151 = and_r(v119, v150);
				v152 = orr_r(v118, v151);
				v153 = bic_r(v119, v152);
				v154 = any(&v153);
				if v154 {
					'b16: {
						v157 = (((v87 as u64)) as *const u32).read_unaligned();
						v159 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = (((v140 as u64)) as *const u32).read_unaligned();
						v164 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v160 as u32), v110), splat(0u32 as u32))));
						v167 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v153, v164), 1);
						v168 = iea754ffa438d9f03(cx, fp.wrapping_add(28672), v153, v124, v167, v157);
						v169 = ia9f95d7cc8b66d90(cx, fp.wrapping_add(28672), v153, splat64(v124 as u64), v133, v136, v110, v157);
						v170 = i73cef663d6045739(cx, fp.wrapping_add(28672), v153, v124, v133, v136, v110, v157, v159);
						v171 = v84.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = i3da52405010071fc(cx, fp.wrapping_add(28672), v153, v69, v172);
						v175 = (((v84.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v176 = i3da52405010071fc(cx, fp.wrapping_add(28672), v153, v69, v175);
						v178 = (((v84.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v179 = i3da52405010071fc(cx, fp.wrapping_add(28672), v153, v69, v178);
						v180 = (fp as u64).wrapping_add(22784);
						v181 = (fp as u64).wrapping_add(32256);
						i457f0031d8d30ec0(cx, fp.wrapping_add(28672), v153, v84, v173, v176, 5u32, v159, 2u32, v179, v180.wrapping_sub(v181));
						v184 = fla((fp as u64).wrapping_add(22784), 56);
						v185 = (l64(v184)[first(&v153) & 7] as u64);
						core::ptr::copy((v185 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v188 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v190 = cne_r(v169, splat(4294967295u32 as u32));
						v191 = and_r(v153, v190);
						v192 = bic_r(v153, v190);
						v193 = any(&v191);
						if v193 {
							'b17: {
								v196 = i49212a2fce131257(cx, fp.wrapping_add(28672), v191, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v170, v157, v159);
								v197 = add_r(v168, splat(8u32 as u32));
								v200 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v191, v197), 1);
								v201 = i1a2ef129acd030d1(cx, fp.wrapping_add(28672), v191, v69, v133, v139, v196, v200, v169);
								v202 = mul_r(splat(4u32 as u32), v196);
								v205 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(1u32 as u32))));
								v208 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v191, v205), 1);
								v211 = add64(v201, sx64(v208));
								v213 = lt64s(v211, splat64((0i64 as i64) as u64));
								v214 = and_r(v191, v213);
								v215 = any(&v214);
								if v215 {
									v220 = (((v171 as u64)) as *const u32).read_unaligned();
									v221 = i3da52405010071fc(cx, fp.wrapping_add(28672), v214, v69, v220);
									{ let mut b = bits(&v214); if b != 0 { let a = [(v221.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v96 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v226 = orr_r(v152, v214);
									v229 = v226;
									break 'b17;
								} else {
									v229 = v152;
									break 'b17;
								}
							}
							v230 = bic_r(v191, v229);
							v231 = any(&v230);
							if v231 {
								v235 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(2u32 as u32))));
								v237 = add64(splat64(v139 as u64), cat_w(v235, R([vdupq_n_u32(0); 1])));
								stg_u32_o((0u64.wrapping_add((v139 as u64))) as *mut u8, v235, 1, v230, (lo::<1, 2>(v201)));
								v240 = eq64(v201, splat64((0i64 as i64) as u64));
								v241 = eq64(v211, splat64((0i64 as i64) as u64));
								v242 = and_r(v240, splat(1));
								v245 = ceq_r(v242, and_r(v241, splat(1)));
								v246 = and_r(v230, v245);
								v247 = any(&v246);
								if v247 {
									v250 = (((v140 as u64)) as *const u32).read_unaligned();
									v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v250 as u32), v110), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v254, 1, v246, splat(1879048190u32 as u32));
									break 'b16;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v218 = any(&v192);
					if v218 {
						'b26: {
							v260 = (((v140 as u64)) as *const u32).read_unaligned();
							v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v260 as u32), v110), splat(2u32 as u32))));
							v267 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v192, v264), 1);
							v269 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v267.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
							v270 = v269;
							v271 = and_r(v192, v270);
							v272 = any(&v271);
							if v272 {
								v275 = i4d335cc41ee28926(cx, fp.wrapping_add(28672), v271, v124, v133, v136, v110, v157);
								v277 = bsl_r(v271, cne_r(v275, splat(4294967295u32 as u32)), v269);
								v280 = v277;
								break 'b26;
							} else {
								v280 = v269;
								break 'b26;
							}
						}
						v281 = v280;
						v282 = and_r(v192, v281);
						v283 = any(&v282);
						if v283 {
							'b33: {
								v285 = i4d335cc41ee28926(cx, fp.wrapping_add(28672), v282, v124, v133, v136, v110, v157);
								v286 = and_r(v170, splat(2147483647u32 as u32));
								v287 = i49212a2fce131257(cx, fp.wrapping_add(28672), v282, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v286, v157, v159);
								v288 = cne_r(v287, splat(4294967295u32 as u32));
								v290 = add_r(splat(v159.wrapping_mul(8u32) as u32), v286);
								v292 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v295 = add_r(add_r(splat(v292 as u32), mul_r(splat(128u32 as u32), v290)), splat(8u32 as u32));
								v298 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v282, v295), 1);
								v299 = cne_r(v298, splat(0u32 as u32));
								v302 = and_r(v299, splat(if ((v188 != 0u32)) { u32::MAX } else { 0 }));
								v303 = and_r(v282, v302);
								v304 = any(&v303);
								if v304 {
									'b34: {
										v307 = i49212a2fce131257(cx, fp.wrapping_add(28672), v303, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v170, v157, v159);
										v308 = add_r(v168, splat(8u32 as u32));
										v311 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v303, v308), 1);
										v312 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v69 as u64) as *const u8, (v312 as u64) as *mut u8, 176);
										v314 = mul_r(splat(8u32 as u32), v285);
										v317 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(2u32 as u32))));
										v319 = add64(splat64(v133 as u64), cat_w(v317, R([vdupq_n_u32(0); 1])));
										v320 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v303, v317), 1);
										v321 = i9193036a7e6ab4ff(cx, fp.wrapping_add(36352), v303, v312, v139, v307, v311, v320);
										v325 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v307), splat(2u32 as u32))));
										v328 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v303, v325), 1);
										v330 = cat_w(sub_r(splat(4294967295u32 as u32), v328), R([vdupq_n_u32(0); 1]));
										v331 = ceq_r(v321, splat(4294967295u32 as u32));
										v332 = v331;
										v333 = bic_r(v303, v332);
										v334 = any(&v333);
										if v334 {
											v343 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v317), 1);
											v346 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(1u32 as u32))));
											v349 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v346), 1);
											v351 = i4145d414ea34cd4f(cx, fp.wrapping_add(28672), v333, v69, v343, v321, sub_r(v349, splat(1u32 as u32)));
											v353 = bsl_r(v333, lt64s(v351, v330), v331);
											v356 = v353;
											break 'b34;
										} else {
											v356 = v331;
											break 'b34;
										}
									}
									v357 = bsl_r(v303, v356, splat(if false { u32::MAX } else { 0 }));
									v337 = v357;
									break 'b33;
								} else {
									v337 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v339 = orr_r(v288, v337);
							v340 = and_r(v282, v339);
							v341 = any(&v340);
							if v341 {
								v359 = (((v140 as u64)) as *const u32).read_unaligned();
								v363 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v359 as u32), v110), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v363, 1, v340, splat(1879048191u32 as u32));
								return ;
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
}

