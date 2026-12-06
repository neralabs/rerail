//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b82d933438246d4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v12: R<1>;
	let mut v24: u32;
	let mut v40: u64;
	let mut v50: i32;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v121: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v155: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v242: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v248: bool;
	let mut v244: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v261: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v517: bool;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v279: R<2>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: u64;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v307: R<2>;
	let mut v311: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<2>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v355: R<1>;
	let mut v356: u32;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v324: R<1>;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v361: bool;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v501: u32;
	let mut v369: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v384: R<1>;
	let mut v395: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v424: R<2>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v432: R<2>;
	let mut v434: u64;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v445: u32;
	let mut v450: R<1>;
	let mut v456: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v463: R<2>;
	let mut v498: u32;
	let mut v464: bool;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v466: R<2>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v467: R<2>;
	let mut v474: R<1>;
	let mut v478: R<1>;
	let mut v495: u32;
	v12 = k;
	v24 = 0u32;
	v40 = 0u64;
	v50 = 0i32;
	v52 = fla((cx.fp as u64).wrapping_add(512), 80);
	v53 = fla((cx.fp as u64).wrapping_add(3072), 80);
	id00b98f4fe47b0a4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
	v55 = fla((cx.fp as u64).wrapping_add(17408), 80);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
	v59 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v61 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v63 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v65 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v67 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v69 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v71 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v73 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v75 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
	sta_u32(add64(a0, splat64(308u64 as u64)), v12, a1);
	sta_u32(add64(a0, splat64(312u64 as u64)), v12, v71);
	v82 = add64(a0, splat64(324u64 as u64));
	sta_u32(v82, v12, v67);
	v84 = add64(a0, splat64(328u64 as u64));
	sta_u32(v84, v12, v69);
	v86 = add64(a0, splat64(316u64 as u64));
	sta_u32(v86, v12, splat(2u32 as u32));
	v88 = ceq_r(v69, v67);
	v89 = v88;
	v90 = bic_r(v12, v89);
	v91 = add64(a0, splat64(300u64 as u64));
	v92 = lda_u32(v91, v90);
	v95 = orr_r(v88, ceq_r(v92, splat(0u32 as u32)));
	v96 = and_r(v12, v95);
	v97 = bic_r(v12, v96);
	v98 = any(&v97);
	if v98 {
		'b7: {
			v100 = v75;
			v101 = and_r(v97, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = add64(a0, splat64(280u64 as u64));
					v106 = lda_u64(v105, v101);
					v111 = clt_r(and_r((lo::<1, 2>(shr64(v106, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
					v112 = and_r(v101, v111);
					v113 = bic_r(v101, v111);
					v114 = any(&v112);
					if v114 {
						v121 = lda_u64(v105, v112);
						v129 = lda_u64_o(add64(v59, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v121, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v112);
						v132 = v129;
						break 'b8;
					} else {
						v132 = splat64(v40 as u64);
						break 'b8;
					}
				}
				v133 = bsl_w(v113, splat64(0u64 as u64), v132);
				v135 = eq64(v133, splat64(0u64 as u64));
				v136 = and_r(v101, v135);
				v137 = orr_r(v96, v136);
				v138 = bic_r(v101, v137);
				v139 = any(&v138);
				if v139 {
					v142 = lda_u32_o(add64(v59, splat64(632u64 as u64)), v138);
					sta_u32(v86, v138, splat(3u32 as u32));
					v144 = add64(a0, splat64(344u64 as u64));
					v146 = v133;
					sta_u64(v144, v138, mul64(shr64(add64(add64(v146, mul64(splat64(4u64 as u64), add64(cat_w(v142, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
					v155 = i4ca21cf28f1b8d7f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v138, a0, 0u32);
					v168 = lda_u32_o(add64(v59, add64(v133, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v155, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v142)), R([vdupq_n_u32(0); 1])))), v138);
					sta_u32(v82, v138, v168);
					sta_u32(v84, v138, splat(0u32 as u32));
					v171 = orr_r(v137, v138);
					v117 = v171;
					break 'b7;
				} else {
					v117 = v137;
					break 'b7;
				}
			} else {
				v117 = v96;
				break 'b7;
			}
		}
		v118 = bic_r(v97, v117);
		v119 = any(&v118);
		if v119 {
			'b15: {
				v174 = i2901b2d228ef84da(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v118, a0, a1);
				v176 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
				v177 = and_r(v118, v176);
				v178 = any(&v177);
				if v178 {
					v181 = lda_u32(v82, v177);
					sta_u32(v84, v177, v181);
					v183 = orr_r(v117, v177);
					v186 = v183;
					break 'b15;
				} else {
					v186 = v117;
					break 'b15;
				}
			}
			v187 = bic_r(v118, v186);
			v188 = any(&v187);
			if v188 {
				(v192, v193, v194) = (v187, splat(0u32 as u32), splat(v24 as u32));
				'l18: loop {
					'b23: {
						v195 = any(&v192);
						if v195 {
							'b24: {
								v197 = lda_u32(v91, v192);
								v198 = clt_r(v193, v197);
								v200 = and_r(v198, clt_r(v193, v73));
								v201 = v200;
								v202 = and_r(v192, v201);
								v203 = any(&v202);
								if v203 {
									v208 = lda_u8(add64(v61, cat_w(v193, R([vdupq_n_u32(0); 1]))), v202);
									v209 = v208;
									v211 = lda_u64(add64(a0, splat64(280u64 as u64)), v202);
									v217 = bsl_r(v202, and_r((lo::<1, 2>(shrv64(v211, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v193), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v194);
									v219 = bsl_r(v202, ceq_r(v209, v217), v200);
									(v222, v223) = (v219, v217);
									break 'b24;
								} else {
									(v222, v223) = (v200, v194);
									break 'b24;
								}
							}
							v224 = v222;
							v225 = and_r(v192, v224);
							v226 = any(&v225);
							if v226 {
								v229 = bsl_r(v225, add_r(v193, splat(1u32 as u32)), v193);
								v230 = bic_r(v225, v186);
								(v192, v193, v194) = (v230, v229, v223);
								continue 'l18;
							} else {
								(v233, v234, v235, v236, v237, v238, v239, v240, v241) = (v187, 0u32, splat(v24 as u32), v186, splat(v24 as u32), splat(v24 as u32), splat(v50 as u32), splat(v24 as u32), splat(v24 as u32));
								break 'b23;
							}
						} else {
							(v233, v234, v235, v236, v237, v238, v239, v240, v241) = (v187, 0u32, splat(v24 as u32), v186, splat(v24 as u32), splat(v24 as u32), splat(v50 as u32), splat(v24 as u32), splat(v24 as u32));
							break 'b23;
						}
					}
					'l23: loop {
						'b31: {
							v242 = any(&v233);
							if v242 {
								'b32: {
									v248 = (v234 < 2u32);
									if v248 {
										v251 = lda_u32(v91, v233);
										v253 = bsl_r(v233, clt_r(v193, v251), splat(if v248 { u32::MAX } else { 0 }));
										v256 = v253;
										break 'b32;
									} else {
										v256 = splat(if v248 { u32::MAX } else { 0 });
										break 'b32;
									}
								}
								v257 = v256;
								v258 = and_r(v233, v257);
								v259 = any(&v258);
								if v259 {
									'b42: {
										v261 = (v234 == 1u32);
										if v261 {
											v264 = lda_u32(v91, v258);
											v266 = bsl_r(v258, ceq_r(v264, splat(1u32 as u32)), splat(if v261 { u32::MAX } else { 0 }));
											v269 = v266;
											break 'b42;
										} else {
											v269 = splat(if v261 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									'b52: {
										v271 = and_r(v269, ne64(v63, splat64(0u64 as u64)));
										v274 = and_r(v271, cne_r(v65, splat(2u32 as u32)));
										v275 = and_r(v258, v274);
										v276 = any(&v275);
										if v276 {
											v279 = lda_u64(add64(a0, splat64(280u64 as u64)), v275);
											v283 = bsl_r(v275, and_r((lo::<1, 2>(shr64(v279, (0u64 as u32) % 64))), splat(15u32 as u32)), v235);
											v284 = i568421e80d430aa1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v275, v63, v283);
											v286 = ne64(v284, splat64(0u64 as u64));
											v287 = and_r(v275, v286);
											v288 = any(&v287);
											if v288 {
												'b57: {
													v296 = fla((cx.fp as u64).wrapping_add(6400), 8);
													v297 = i4ca21cf28f1b8d7f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v287, a0, 0u32);
													v298 = fla((cx.fp as u64).wrapping_add(6656), 8);
													v299 = (l64(v284)[first(&v287) & 7] as u64);
													v301 = eq64(v284, splat64(v299 as u64));
													v302 = bic_r(v287, v301);
													v303 = any(&v302);
													if v303 {
														iac60743969b0c4b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v287, v284, v297);
														v307 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v287, 8);
														break 'b57;
													} else {
														if44173746d9f1bb1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v287, v299, v297);
														v311 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v287, 8);
														break 'b57;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v287, 8);
												sta_u32(v86, v287, splat(5u32 as u32));
												v316 = add64(a0, splat64(336u64 as u64));
												v318 = add64(v284, splat64(136u64 as u64));
												v320 = sub64(v318, v63);
												sta_u32(v316, v287, (lo::<1, 2>(({ let w0 = l64(v320); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
												v324 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
												sta_u32(v82, v287, v324);
												v326 = fla((cx.fp as u64).wrapping_add(6404), 8);
												v327 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
												sta_u32(v84, v287, v327);
												v329 = orr_r(v236, v287);
												(v291, v292) = (v329, v283);
												break 'b52;
											} else {
												(v291, v292) = (v236, v283);
												break 'b52;
											}
										} else {
											(v291, v292) = (v236, v235);
											break 'b52;
										}
									}
									'b59: {
										v293 = bic_r(v258, v291);
										v294 = any(&v293);
										if v294 {
											v331 = fla((cx.fp as u64).wrapping_add(8704), 80);
											cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v293, 80);
											v333 = fla((cx.fp as u64).wrapping_add(8768), 80);
											v334 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v335 = v334;
											v336 = and_r(v293, v335);
											v337 = bic_r(v293, v335);
											v338 = bsl_r(v336, splat(0u32 as u32), v237);
											v339 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
											v341 = lda_u32(add64(v339, splat64(36u64 as u64)), v337);
											v342 = bsl_r(v337, v341, v338);
											v343 = bsl_r(v293, v342, v238);
											(v355, v356, v357, v358, v359, v360) = (v293, 0u32, v239, v240, v241, v291);
											'l58: loop {
												v361 = any(&v355);
												if v361 {
													v364 = clt_r(splat(v356 as u32), v343);
													v365 = and_r(v355, v364);
													v366 = any(&v365);
													if v366 {
														'b68: {
															v369 = i835e3ff116965c60(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v365, v52, v356);
															v371 = lda_u32(add64(v369, splat64(0u64 as u64)), v365);
															v373 = lda_u32(add64(v369, splat64(4u64 as u64)), v365);
															v374 = (v234 == 0u32);
															if v374 {
																v377 = ceq_r(v373, splat(2u32 as u32));
																v378 = v377;
																v379 = and_r(v365, v378);
																v380 = lda_u32(v91, v379);
																v384 = bsl_r(v365, and_r(and_r(v377, cge_r(v371, v380)), splat(1)), v357);
																v395 = v384;
																break 'b68;
															} else {
																v386 = ceq_r(v373, splat(0u32 as u32));
																v387 = v386;
																v388 = and_r(v365, v387);
																v389 = lda_u32(v91, v388);
																v393 = bsl_r(v365, and_r(and_r(v386, ceq_r(v371, v389)), splat(1)), v357);
																v395 = v393;
																break 'b68;
															}
														}
														v396 = cne_r(v395, R([vdupq_n_u32(0); 1]));
														(v398, v399, v400, v401, v402) = (v365, 0u32, v396, v358, v359);
														'l69: loop {
															'b74: {
																v403 = any(&v398);
																if v403 {
																	v416 = lda_u32(v91, v398);
																	v419 = and_r(clt_r(splat(v399 as u32), v416), v400);
																	v420 = and_r(v398, v419);
																	v421 = any(&v420);
																	if v421 {
																		v424 = add64(v369, splat64(8u64 as u64));
																		v428 = lda_u16(add64(v424, splat64(((2u32.wrapping_mul(v399) as u64)) as u64)), v420);
																		v430 = bsl_r(v420, v428, v401);
																		v432 = lda_u64(add64(a0, splat64(280u64 as u64)), v420);
																		v434 = (4u32.wrapping_mul(v399) as u64);
																		v438 = bsl_r(v420, and_r((lo::<1, 2>(shr64(v432, (v434 as u32) % 64))), splat(15u32 as u32)), v402);
																		v440 = bsl_r(v420, ceq_r(v430, v438), v400);
																		v441 = bic_r(v420, v360);
																		v442 = any(&v441);
																		if v442 {
																			v445 = v399.wrapping_add(1u32);
																			(v398, v399, v400, v401, v402) = (v441, v445, v440, v430, v438);
																			continue 'l69;
																		} else {
																			(v405, v406, v407) = (v440, v430, v438);
																			break 'b74;
																		}
																	} else {
																		(v405, v406, v407) = (v400, v401, v402);
																		break 'b74;
																	}
																} else {
																	(v405, v406, v407) = (v400, v401, v402);
																	break 'b74;
																}
															}
															'b81: {
																v408 = bic_r(v365, v360);
																v410 = ceq_r(v405, R([vdupq_n_u32(0); 1]));
																v411 = and_r(v408, v410);
																v412 = bic_r(v408, v411);
																v413 = bic_r(v412, v360);
																v414 = any(&v413);
																if v414 {
																	if v374 {
																		sta_u32(v86, v413, splat(4u32 as u32));
																		icffb0182b35f3931(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v413, a0, v369);
																		v456 = orr_r(v360, v413);
																		v450 = v456;
																		break 'b81;
																	} else {
																		if v414 {
																			(v461, v462, v463) = (v413, 0u32, splat64(2611923443488327891u64 as u64));
																			'l86: loop {
																				'b91: {
																					v464 = any(&v461);
																					if v464 {
																						v480 = lda_u32(v91, v461);
																						v482 = clt_r(splat(v462 as u32), v480);
																						v483 = and_r(v461, v482);
																						v484 = any(&v483);
																						if v484 {
																							v487 = i4ca21cf28f1b8d7f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v483, a0, v462);
																							v489 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v483, v59, 0u32, v463, v487);
																							v490 = bsl_w(v483, v489, v463);
																							v491 = bic_r(v483, v360);
																							v492 = any(&v491);
																							if v492 {
																								v495 = v462.wrapping_add(1u32);
																								(v461, v462, v463) = (v491, v495, v490);
																								continue 'l86;
																							} else {
																								v466 = v490;
																								break 'b91;
																							}
																						} else {
																							v466 = v463;
																							break 'b91;
																						}
																					} else {
																						v466 = v463;
																						break 'b91;
																					}
																				}
																				v467 = ic3227ad5a2d501a7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v413, v59, 0u32, v356, v466);
																				sta_u32(v86, v413, splat(1u32 as u32));
																				sta_u32(add64(a0, splat64(320u64 as u64)), v413, splat(v356 as u32));
																				sta_u32(v82, v413, (lo::<1, 2>(shr64(v467, (32u64 as u32) % 64))));
																				v474 = lda_u32(v82, v413);
																				sta_u32(v84, v413, add_r(v474, (lo::<1, 2>(v467))));
																				v478 = orr_r(v360, v413);
																				v450 = v478;
																				break 'b81;
																			}
																		} else {
																			v450 = v360;
																			break 'b81;
																		}
																	}
																} else {
																	v450 = v360;
																	break 'b81;
																}
															}
															v451 = bic_r(v365, v450);
															v452 = any(&v451);
															if v452 {
																v498 = v356.wrapping_add(1u32);
																(v355, v356, v357, v358, v359, v360) = (v451, v498, v395, v406, v407, v450);
																continue 'l58;
															} else {
																(v346, v347, v348, v349, v350, v351) = (v450, v342, v343, v395, v406, v407);
																break 'b59;
															}
														}
													} else {
														(v346, v347, v348, v349, v350, v351) = (v360, v342, v343, v357, v358, v359);
														break 'b59;
													}
												} else {
													(v346, v347, v348, v349, v350, v351) = (v360, v342, v343, v357, v358, v359);
													break 'b59;
												}
											}
										} else {
											(v346, v347, v348, v349, v350, v351) = (v291, v237, v238, v239, v240, v241);
											break 'b59;
										}
									}
									v352 = bic_r(v258, v346);
									v353 = any(&v352);
									if v353 {
										v501 = v234.wrapping_add(1u32);
										(v233, v234, v235, v236, v237, v238, v239, v240, v241) = (v352, v501, v292, v346, v347, v348, v349, v350, v351);
										continue 'l23;
									} else {
										v244 = v346;
										break 'b31;
									}
								} else {
									v244 = v236;
									break 'b31;
								}
							} else {
								v244 = v236;
								break 'b31;
							}
						}
						v245 = bic_r(v187, v244);
						v246 = any(&v245);
						if v246 {
							v505 = ceq_r(v193, splat(0u32 as u32));
							v506 = and_r(v245, v505);
							v507 = orr_r(v244, v506);
							v508 = bic_r(v245, v507);
							v509 = any(&v508);
							if v509 {
								(v514, v515, v516) = (v508, v67, v69);
								'l41: loop {
									'b49: {
										v517 = any(&v514);
										if v517 {
											v525 = clt_r(v515, v516);
											v526 = and_r(v514, v525);
											v527 = any(&v526);
											if v527 {
												v531 = R(core::array::from_fn(|r| vshlq_u32(add_r(v515, v516).0[r], vdupq_n_s32(-1))));
												v532 = ib850081aacd819dc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v526, a0, v52, v531, v193);
												v534 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v532.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v535 = and_r(v526, v534);
												v536 = bic_r(v526, v534);
												v538 = bsl_r(v535, add_r(v531, splat(1u32 as u32)), v515);
												v539 = bsl_r(v536, v531, v516);
												v540 = bic_r(v526, v507);
												(v514, v515, v516) = (v540, v538, v539);
												continue 'l41;
											} else {
												break 'b49;
											}
										} else {
											break 'b49;
										}
									}
									sta_u32(v86, v508, splat(0u32 as u32));
									sta_u32(add64(a0, splat64(332u64 as u64)), v508, v193);
									sta_u32(v82, v508, v515);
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

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b91373c10531201(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i5a9f8b0602ad00a1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ieb96187148694f99(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i95ed6c19e1e33802(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b96755b8c49d663(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c2202b9ca709f50(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: u32;
	let mut v118: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = (cx.fp as u64).wrapping_add(19968);
				v101 = (cx.fp as u64).wrapping_add(26624);
				ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v97, v48, v62, v65, true);
				v103 = (cx.fp as u64).wrapping_add(57856);
				core::ptr::copy((v103 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				core::ptr::copy((v101 as u64) as *const u8, (v100 as u64) as *mut u8, 208);
				v107 = (((v101.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v108 = (cx.fp as u64).wrapping_add(33280);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v97, v48, v110);
				v112 = (cx.fp as u64).wrapping_add(35328);
				i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v97, v111, v107);
				v114 = (cx.fp as u64).wrapping_add(41472);
				core::ptr::copy((v114 as u64) as *const u8, (v112 as u64) as *mut u8, 64);
				core::ptr::copy((v112 as u64) as *const u8, (v108 as u64) as *mut u8, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v97, v48, v117);
				i4deb81fe56e93162(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v97, v100, v108, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `one_chunk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c72cdd3d56186bc(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `probe_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ca21cf28f1b8d7f(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v12 = add64(a0, splat64(176u64 as u64));
		v13 = lda_u64(v12, v2);
		v15 = eq64(v13, splat64(0u64 as u64));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v15);
		if ((a1 == 0u32)) {
			v21 = lda_u64(add64(a0, splat64(264u64 as u64)), v16);
			v26 = v21;
			break 'b3;
		} else {
			v24 = lda_u64(add64(a0, splat64(272u64 as u64)), v16);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v27 = any(&v17);
		if v27 {
			v29 = lda_u64(v12, v17);
			v31 = lda_u32(add64(a0, splat64(296u64 as u64)), v17);
			v33 = lda_u64(add64(a0, splat64(288u64 as u64)), v17);
			v35 = (4u32.wrapping_mul(a1) as u64);
			v39 = i027a12e4883fa0a5(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v17, v29, v31, and_r((lo::<1, 2>(shr64(v33, (v35 as u32) % 64))), splat(15u32 as u32)));
			v40 = bsl_w(v17, v39, v26);
			v43 = v40;
			break 'b6;
		} else {
			v43 = v26;
			break 'b6;
		}
	}
	return v43;
}

/// `merge_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cc7cb21d1ba5c2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v179: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: R<1>;
	let mut v239: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = (cx.fp as u64).wrapping_add(19968);
					v106 = (cx.fp as u64).wrapping_add(26624);
					ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v67, v70, false);
					v108 = (cx.fp as u64).wrapping_add(116736);
					core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 208);
					core::ptr::copy((v106 as u64) as *const u8, (v105 as u64) as *mut u8, 208);
					v112 = (((v106.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v113 = (cx.fp as u64).wrapping_add(33280);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v115);
					v117 = (cx.fp as u64).wrapping_add(35328);
					i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v116, v112);
					v119 = (cx.fp as u64).wrapping_add(100352);
					core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					core::ptr::copy((v117 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
					v123 = (((v117.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v125 = (((v117.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v126);
					v128 = (cx.fp as u64).wrapping_add(37632);
					v130 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v130);
					v132 = (cx.fp as u64).wrapping_add(97280);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (cx.fp as u64).wrapping_add(40960);
					i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v131, v105, v136);
					v139 = (cx.fp as u64).wrapping_add(122880);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v143 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v145 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v147 = (((v123.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v149 = clt_r(v93, splat(v147 as u32));
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						ib24aa764cc458658(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v150, v105, v113, v128, v127, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v158 = (((v132 as u64)) as *const u64).read_unaligned();
					v160 = (((v158.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v162 = clt_r(v93, splat(v160 as u32));
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v167 = (((v132 as u64)) as *const u64).read_unaligned();
						v168 = (cx.fp as u64).wrapping_add(97304);
						v169 = (((v168 as u64)) as *const u32).read_unaligned();
						v170 = (cx.fp as u64).wrapping_add(97324);
						v171 = (((v170 as u64)) as *const u32).read_unaligned();
						v172 = fla((cx.fp as u64).wrapping_add(99840), 16);
						stj_u64(v163, splat64(v167 as u64), |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v169 as u32), |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v171 as u32), |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v179 = fla((cx.fp as u64).wrapping_add(44288), 16);
						cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v163, 16);
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v182 = (((v132 as u64)) as *const u64).read_unaligned();
						v184 = (((v182.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v185 = ib73ff0ee1ed86c81(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v163, v179, splat(v184 as u32), v93);
						v187 = add_r(splat(v125 as u32), mul_r(splat(4u32 as u32), v185));
						stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v187, 1, v163, v93);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = (cx.fp as u64).wrapping_add(44800);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v105);
				v195 = (cx.fp as u64).wrapping_add(112640);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 216);
				v197 = (((v193 as u64)) as *const u32).read_unaligned();
				v198 = (cx.fp as u64).wrapping_add(51712);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v105);
				core::ptr::copy((v195 as u64) as *const u8, (v198 as u64) as *mut u8, 216);
				v202 = (((v198.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = v197.wrapping_add(v202);
				core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
				v205 = (((v132 as u64)) as *const u64).read_unaligned();
				v207 = (((v205.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v210 = clt_r(v93, splat(v203.wrapping_mul(v207) as u32));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = (cx.fp as u64).wrapping_add(67584);
					ibc66fd9890672a98(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105, v127);
					v216 = (cx.fp as u64).wrapping_add(134144);
					core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 472);
					v218 = (cx.fp as u64).wrapping_add(58624);
					i088781d79775d1f5(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v128, v214, v127);
					v220 = (cx.fp as u64).wrapping_add(124928);
					core::ptr::copy((v220 as u64) as *const u8, (v218 as u64) as *mut u8, 280);
					v222 = (cx.fp as u64).wrapping_add(82688);
					ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105);
					core::ptr::copy((v195 as u64) as *const u8, (v222 as u64) as *mut u8, 216);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = (cx.fp as u64).wrapping_add(89600);
					ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105);
					core::ptr::copy((v195 as u64) as *const u8, (v226 as u64) as *mut u8, 216);
					v230 = (((v226.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v231 = v225.wrapping_add(v230);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v233 = (((v132 as u64)) as *const u64).read_unaligned();
					v235 = (((v233.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v237 = i670a5217d5d0da7d(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v218, v231.wrapping_mul(v235), v93);
					v239 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v237));
					stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v239, 1, v211, v93);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `docs_of_docs_of_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cf84802da8cd0e5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cfd1648d8ea6373(cx: Cx) {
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
	iccc878181c995f95(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d1757f9f75d4a87(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: u64;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: u32;
	let mut v179: u32;
	let mut v183: R<1>;
	v10 = k;
	v40 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v10, v103);
			v105 = bic_r(v10, v104);
			v106 = any(&v105);
			if v106 {
				'b13: {
					v108 = fla((cx.fp as u64).wrapping_add(26624), 4);
					stj_u32(v105, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(j as u64 * 4)) as *mut u8);
					v110 = fla((cx.fp as u64).wrapping_add(19968), 200);
					v111 = fla((cx.fp as u64).wrapping_add(26368), 4);
					v112 = i1aa8308b9a73d59f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v105, v56, v70, v73, v96, v110, v111);
					v113 = fla((cx.fp as u64).wrapping_add(27136), 136);
					zrob((cx.fp as u64).wrapping_add(27136), &v105, 136);
					zro(at((cx.fp as u64).wrapping_add(27136), iota(0), 136), &v105, 32);
					stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27136)).wrapping_add(j as u64 * 136)) as *mut u8);
					v117 = fla((cx.fp as u64).wrapping_add(27168), 136);
					zro(at((cx.fp as u64).wrapping_add(27168), iota(0), 136), &v105, 32);
					stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27168)).wrapping_add(j as u64 * 136)) as *mut u8);
					v120 = fla((cx.fp as u64).wrapping_add(27200), 136);
					zro(at((cx.fp as u64).wrapping_add(27200), iota(0), 136), &v105, 64);
					stj_u64(v105, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(27200)).wrapping_add(j as u64 * 136)) as *mut u8);
					v123 = fla((cx.fp as u64).wrapping_add(27264), 136);
					stj_u8(v105, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(27264)).wrapping_add(j as u64 * 136)) as *mut u8);
					v125 = fla((cx.fp as u64).wrapping_add(27268), 136);
					stj_u32(v105, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(27268)).wrapping_add(j as u64 * 136)) as *mut u8);
					v127 = i7f0271b902c2bf85(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v105, v110, v113, v112, v108);
					v129 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v105, v56, v129);
					v131 = (cx.fp as u64).wrapping_add(33792);
					core::ptr::copy((v56 as u64) as *const u8, (v131 as u64) as *mut u8, 176);
					v133 = (((v73 as u64)) as *const u64).read_unaligned();
					v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v105, v131, ((v133 as u32)));
					v137 = (((v70.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v105, v56, v137);
					v140 = (((v135.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v141 = (v140 as u32);
					if v106 {
						(v144, v145) = (splat(v40 as u32), 0u32);
						'l12: loop {
							v149 = bsl_r(v105, splat(400u32.wrapping_add(4u32.wrapping_mul(v141.wrapping_add(1u32))) as u32), v144);
							v153 = add_r(v149, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(v145 as u32))));
							v155 = add64(splat64(v130 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
							v157 = ((v145 as u64)).wrapping_mul(4u64);
							v159 = ld_u32(((cx.fp as u64).wrapping_add(27136).wrapping_add((v157 as u64))) as *const u8, iota(0), 136);
							{ let i = words1(v153); stj_u32(v105, v159, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v106 {
								v169 = v145.wrapping_add(1u32);
								if v106 {
									if ((v169 < 8u32)) {
										(v144, v145) = (v149, v169);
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
				v163 = cne_r(v127, splat(4294967295u32 as u32));
				v164 = and_r(v105, v163);
				v165 = any(&v164);
				if v165 {
					v179 = 400u32.wrapping_add(4u32.wrapping_mul(v141.wrapping_add(1u32)));
					v183 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v183, 1, v164, splat(4294967295u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d6dc346d721c7c3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v179: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: R<1>;
	let mut v239: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = (cx.fp as u64).wrapping_add(19968);
					v106 = (cx.fp as u64).wrapping_add(26624);
					ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v67, v70, true);
					v108 = (cx.fp as u64).wrapping_add(116736);
					core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 208);
					core::ptr::copy((v106 as u64) as *const u8, (v105 as u64) as *mut u8, 208);
					v112 = (((v106.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v113 = (cx.fp as u64).wrapping_add(33280);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v115);
					v117 = (cx.fp as u64).wrapping_add(35328);
					i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v116, v112);
					v119 = (cx.fp as u64).wrapping_add(100352);
					core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					core::ptr::copy((v117 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
					v123 = (((v117.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v125 = (((v117.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v126);
					v128 = (cx.fp as u64).wrapping_add(37632);
					v130 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v130);
					v132 = (cx.fp as u64).wrapping_add(97280);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (cx.fp as u64).wrapping_add(40960);
					i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v131, v105, v136);
					v139 = (cx.fp as u64).wrapping_add(122880);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v143 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v145 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v147 = (((v123.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v149 = clt_r(v93, splat(v147 as u32));
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						ib24aa764cc458658(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v150, v105, v113, v128, v127, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v158 = (((v132 as u64)) as *const u64).read_unaligned();
					v160 = (((v158.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v162 = clt_r(v93, splat(v160 as u32));
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v167 = (((v132 as u64)) as *const u64).read_unaligned();
						v168 = (cx.fp as u64).wrapping_add(97304);
						v169 = (((v168 as u64)) as *const u32).read_unaligned();
						v170 = (cx.fp as u64).wrapping_add(97324);
						v171 = (((v170 as u64)) as *const u32).read_unaligned();
						v172 = fla((cx.fp as u64).wrapping_add(99840), 16);
						stj_u64(v163, splat64(v167 as u64), |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v169 as u32), |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v171 as u32), |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v179 = fla((cx.fp as u64).wrapping_add(44288), 16);
						cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v163, 16);
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v182 = (((v132 as u64)) as *const u64).read_unaligned();
						v184 = (((v182.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v185 = ib73ff0ee1ed86c81(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v163, v179, splat(v184 as u32), v93);
						v187 = add_r(splat(v125 as u32), mul_r(splat(4u32 as u32), v185));
						stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v187, 1, v163, v93);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = (cx.fp as u64).wrapping_add(44800);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v105);
				v195 = (cx.fp as u64).wrapping_add(112640);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 216);
				v197 = (((v193 as u64)) as *const u32).read_unaligned();
				v198 = (cx.fp as u64).wrapping_add(51712);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v105);
				core::ptr::copy((v195 as u64) as *const u8, (v198 as u64) as *mut u8, 216);
				v202 = (((v198.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = v197.wrapping_add(v202);
				core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
				v205 = (((v132 as u64)) as *const u64).read_unaligned();
				v207 = (((v205.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v210 = clt_r(v93, splat(v203.wrapping_mul(v207) as u32));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = (cx.fp as u64).wrapping_add(67584);
					ibc66fd9890672a98(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105, v127);
					v216 = (cx.fp as u64).wrapping_add(134144);
					core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 472);
					v218 = (cx.fp as u64).wrapping_add(58624);
					i088781d79775d1f5(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v128, v214, v127);
					v220 = (cx.fp as u64).wrapping_add(124928);
					core::ptr::copy((v220 as u64) as *const u8, (v218 as u64) as *mut u8, 280);
					v222 = (cx.fp as u64).wrapping_add(82688);
					ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105);
					core::ptr::copy((v195 as u64) as *const u8, (v222 as u64) as *mut u8, 216);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = (cx.fp as u64).wrapping_add(89600);
					ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105);
					core::ptr::copy((v195 as u64) as *const u8, (v226 as u64) as *mut u8, 216);
					v230 = (((v226.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v231 = v225.wrapping_add(v230);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v233 = (((v132 as u64)) as *const u64).read_unaligned();
					v235 = (((v233.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v237 = i670a5217d5d0da7d(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v218, v231.wrapping_mul(v235), v93);
					v239 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v237));
					stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v239, 1, v211, v93);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d81e59d69a1dbb6(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dcd6453195bd6a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v4: i64;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v4 = 0i64;
		v8 = i6a5d6432cc829fe9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		v9 = lda_u32(a1, v0);
		v11 = ceq_r(v9, splat(0u32 as u32));
		v12 = and_r(v0, v11);
		v13 = bic_r(v0, v11);
		v14 = any(&v12);
		if v14 {
			v16 = add64(a1, splat64(8u64 as u64));
			v17 = lda_u32(v16, v12);
			v18 = lda_u32(v16, v12);
			v20 = if992b2aab70972f4(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, a0, a1, a2, cge_r(v18, splat(3u32 as u32)));
			v21 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, v17, v8, v20);
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat64(v4 as u64);
			break 'b3;
		}
	}
	return bsl_w(v13, v8, v24);
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dd5597d1d682428(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i3ea87b0a2b2868be(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = i24fc01f033f5071c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `phase_segments`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4deb81fe56e93162(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v76: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v135: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v131: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0u32)) {
			v31 = v20;
			break 'b3;
		} else {
			v31 = v18;
			break 'b3;
		}
	}
	'b6: {
		v32 = cgt_r(a2, splat(0u32 as u32));
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v39 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32))));
			v42 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v34, v39), 1);
			v44 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), a2));
			v47 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v34, v44), 1);
			v48 = i5206d8688d0ff26e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v42, v47);
			v50 = bsl_r(v34, ceq_r(v48, splat((0i64 as i32) as u32)), v32);
			v53 = v50;
			break 'b6;
		} else {
			v53 = v32;
			break 'b6;
		}
	}
	'b9: {
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v59 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
			stg_u32_o((0u64.wrapping_add((v16 as u64))) as *mut u8, v59, 1, v55, splat((0i64 as i32) as u32));
			v65 = v55;
			break 'b9;
		} else {
			v65 = v7;
			break 'b9;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v74 = any(&v71);
				if v74 {
					'b20: {
						v84 = clt_r(v72, splat(v24 as u32));
						v85 = v84;
						v86 = and_r(v71, v85);
						v87 = any(&v86);
						if v87 {
							'b23: {
								v90 = ceq_r(v72, a2);
								v91 = v90;
								v92 = bic_r(v86, v91);
								v93 = any(&v92);
								if v93 {
									v102 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v72));
									v105 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v92, v102), 1);
									v107 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), a2));
									v110 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v92, v107), 1);
									v111 = i8dd02661645942da(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v92, splat64(a0 as u64), v105, v110);
									v113 = bsl_r(v92, ceq_r(v111, splat((0i64 as i32) as u32)), v90);
									v116 = v113;
									break 'b23;
								} else {
									v116 = v90;
									break 'b23;
								}
							}
							v117 = bsl_r(v86, v116, v84);
							v96 = v117;
							break 'b20;
						} else {
							v96 = v84;
							break 'b20;
						}
					}
					v97 = v96;
					v98 = and_r(v71, v97);
					v99 = any(&v98);
					if v99 {
						v120 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v72));
						v123 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v98, v120), 1);
						v124 = i6f5e61b8e06ad8ae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v98, splat64(a0 as u64), v123);
						v126 = bsl_r(v98, add_r(v73, v124), v73);
						v127 = bic_r(v98, v65);
						v128 = any(&v127);
						if v128 {
							v131 = add_r(v72, splat(1u32 as u32));
							(v71, v72, v73) = (v127, v131, v126);
							continue 'l12;
						} else {
							v76 = v126;
							break 'b17;
						}
					} else {
						v76 = v73;
						break 'b17;
					}
				} else {
					v76 = v73;
					break 'b17;
				}
			}
			'b26: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					{ let a = [(v16.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b26;
				} else {
					break 'b26;
				}
			}
			v139 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
			v141 = add64(splat64(v16 as u64), cat_w(v139, R([vdupq_n_u32(0); 1])));
			v142 = v77;
			v143 = bic_r(v66, v142);
			v144 = v78;
			v145 = bic_r(v143, v144);
			stg_u32_o((0u64.wrapping_add((v16 as u64))) as *mut u8, v139, 1, v66, bsl_r(v143, bsl_r(v145, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4def9f17d03940bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14080);
		ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		v20 = (((v14.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(20736);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(22784);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28416);
		i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = 2u32.wrapping_mul(v45).wrapping_mul(v47);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4df67d9782eba324(cx: Cx) {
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
	i39323797b65af23f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e11b528e272a16f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v58: R<2>;
	'b3: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v34 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v38 = lo::<1, 2>(shr64(mul64(v29, cat_w(v34, R([vdupq_n_u32(0); 1]))), (35u64 as u32) % 64));
			v43 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v47 = shl64(cat_w(add_r(v43, mul_r(v38, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v52 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v56 = orr_r(v47, cat_w(sub_r(a3, mul_r(v38, v52)), R([vdupq_n_u32(0); 1])));
			v60 = v56;
			break 'b3;
		} else {
			v58 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e18f80c5224ddf3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = if4cd7c8d32ed34cc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = if4cd7c8d32ed34cc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e24472ae0abb437(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = lda_u64(a0, v1);
	stj_u64(v1, v8, |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(32u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = i19a43567dcfb3341(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i5d3f85b7a7fc4588(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `state_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e41cc31a10b1708(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v7 = ceq_r(a1, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(5888), 80);
			i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v8, a0, a1);
			v13 = fla((cx.fp as u64).wrapping_add(17920), 80);
			cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v8, 80);
			v16 = ld_u32(((cx.fp as u64).wrapping_add(5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v17 = bsl_r(v8, v16, splat(0u32 as u32));
			v20 = v17;
			break 'b3;
		} else {
			v20 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `semi_change_semi`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e6e9c105e4fe723(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i8f9574ad2689188e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `desc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4edf1ae570cb9123(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `named_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6336c08cd74d42(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: u32;
	v0 = k;
	v15 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v23 = (cx.fp as u64).wrapping_add(7424);
	core::ptr::write_bytes((v23 as u64) as *mut u8, 0, 12);
	(((v23 as u64)) as *mut u32).write_unaligned(v15);
	v26 = (cx.fp as u64).wrapping_add(7428);
	(((v26 as u64)) as *mut u32).write_unaligned(v17);
	v28 = (cx.fp as u64).wrapping_add(7432);
	(((v28 as u64)) as *mut u32).write_unaligned(v19);
	(v31, v32) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v33 = any(&v0);
			if v33 {
				v35 = 0u32;
				'l4: loop {
					v36 = fla((cx.fp as u64).wrapping_add(8448), 32);
					v38 = ((v35 as u64)).wrapping_mul(8u64);
					v39 = add64(v36, splat64(v38 as u64));
					v40 = (v20 as u32);
					v44 = (((v23.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v45 = v44.wrapping_add(v35);
					v46 = i0bbec1e119e6e28b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v40, a2);
					v47 = fla((cx.fp as u64).wrapping_add(17152), 80);
					i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v46);
					v49 = fla((cx.fp as u64).wrapping_add(29184), 80);
					cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
					v51 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v47, a2, splat(v45 as u32));
					stj_u64(v0, v51, |j| (((cx.fp as u64).wrapping_add(8448).wrapping_add((v38 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
					if v33 {
						v64 = v35.wrapping_add(1u32);
						if v33 {
							if ((v64 < 4u32)) {
								v35 = v64;
								continue 'l4;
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
			} else {
				break 'b5;
			}
		}
		'b12: {
			v54 = (v22 as u32);
			v55 = fla((cx.fp as u64).wrapping_add(8448), 32);
			v56 = fla((cx.fp as u64).wrapping_add(9472), 12);
			v57 = id72b83820b686495(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, splat(v54 as u32), v55, v56);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v74 = bsl_r(v59, orr_r(v32, splat(1u32.wrapping_shl(v31 as u32) as u32)), v32);
				v77 = add64(a3, splat64((((v31 as u64)).wrapping_mul(4u64)) as u64));
				v78 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 12);
				sta_u32(v77, v59, v78);
				v82 = v74;
				break 'b12;
			} else {
				v82 = v32;
				break 'b12;
			}
		}
		if v33 {
			v84 = v31.wrapping_add(1u32);
			if v33 {
				if ((v84 < 3u32)) {
					(v31, v32) = (v84, v82);
					continue 'l1;
				} else {
					return v82;
				}
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

