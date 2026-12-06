//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if71ab203a1ada35d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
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
	v52 = fla((fp as u64).wrapping_add(512), 80);
	v53 = fla((fp as u64).wrapping_add(3072), 80);
	i7de1537e5475e705(cx, fp.wrapping_add(8704), v12, a0, a1);
	v55 = fla((fp as u64).wrapping_add(17408), 80);
	cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(17408), &v12, 80);
	cpyb((fp as u64).wrapping_add(512), (fp as u64).wrapping_add(3072), &v12, 80);
	v59 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v61 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v63 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v65 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v67 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v69 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v71 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v73 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v75 = cne_r(ld_u8(((fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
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
					v155 = ib98903492fc83276(cx, fp.wrapping_add(8704), v138, a0, 0u32);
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
				v174 = ie9d9a5bb4be14125(cx, fp.wrapping_add(8704), v118, a0, a1);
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
											v284 = id6620f35d37d4d66(cx, fp.wrapping_add(8704), v275, v63, v283);
											v286 = ne64(v284, splat64(0u64 as u64));
											v287 = and_r(v275, v286);
											v288 = any(&v287);
											if v288 {
												'b57: {
													v296 = fla((fp as u64).wrapping_add(6400), 8);
													v297 = ib98903492fc83276(cx, fp.wrapping_add(8704), v287, a0, 0u32);
													v298 = fla((fp as u64).wrapping_add(6656), 8);
													v299 = (l64(v284)[first(&v287) & 7] as u64);
													v301 = eq64(v284, splat64(v299 as u64));
													v302 = bic_r(v287, v301);
													v303 = any(&v302);
													if v303 {
														id515146b9c70bd64(cx, fp.wrapping_add(8704), v287, v284, v297);
														v307 = fla((fp as u64).wrapping_add(10240), 8);
														cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(10240), &v287, 8);
														break 'b57;
													} else {
														idbd8157526175a54(cx, fp.wrapping_add(8704), v287, v299, v297);
														v311 = fla((fp as u64).wrapping_add(10240), 8);
														cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(10240), &v287, 8);
														break 'b57;
													}
												}
												cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(6656), &v287, 8);
												sta_u32(v86, v287, splat(5u32 as u32));
												v316 = add64(a0, splat64(336u64 as u64));
												v318 = add64(v284, splat64(136u64 as u64));
												v320 = sub64(v318, v63);
												sta_u32(v316, v287, (lo::<1, 2>(({ let w0 = l64(v320); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
												v324 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
												sta_u32(v82, v287, v324);
												v326 = fla((fp as u64).wrapping_add(6404), 8);
												v327 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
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
											v331 = fla((fp as u64).wrapping_add(8704), 80);
											cpyb((fp as u64).wrapping_add(8704), (fp as u64).wrapping_add(512), &v293, 80);
											v333 = fla((fp as u64).wrapping_add(8768), 80);
											v334 = cne_r(ld_u8(((fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v335 = v334;
											v336 = and_r(v293, v335);
											v337 = bic_r(v293, v335);
											v338 = bsl_r(v336, splat(0u32 as u32), v237);
											v339 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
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
															v369 = id907dbf9427ff9f1(cx, fp.wrapping_add(8704), v365, v52, v356);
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
																		i23042d0c73b3a9bd(cx, fp.wrapping_add(8704), v413, a0, v369);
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
																							v487 = ib98903492fc83276(cx, fp.wrapping_add(8704), v483, a0, v462);
																							v489 = i012a78a01bd17e2d(cx, fp.wrapping_add(8704), v483, v59, 0u32, v463, v487);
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
																				v467 = i213ab523144c5cb2(cx, fp.wrapping_add(8704), v413, v59, 0u32, v356, v466);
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
												v532 = icd2ce3705385e6c0(cx, fp.wrapping_add(8704), v526, a0, v52, v531, v193);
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

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if77eaf9abc5f7b18(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v58: u32;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v94: R<1>;
	let mut v98: R<1>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = idf37df7d85134a29(cx, fp.wrapping_add(3072), v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words1(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v30, splat(a4 as u32));
				v49 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v30, splat(4294967295u32 as u32));
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v77 as u16)) as u32));
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 1])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v80, 1, v30, splat(v86 as u32));
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i117433da57ee1409(cx, fp.wrapping_add(3072), v30, a6);
			i59c653ec275f8b8a(cx, fp.wrapping_add(3072), v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i59c653ec275f8b8a(cx, fp.wrapping_add(3072), v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `text_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if836143abf3ccdd9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v74: bool;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v109: u32;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v178: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v155: bool;
	let mut v159: bool;
	let mut v167: bool;
	let mut v163: bool;
	let mut v171: bool;
	let mut v176: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	'b5: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = lda_u32(a1, v5);
		v24 = add64(a0, splat64(12u64 as u64));
		v25 = lda_u32(v24, v5);
		v27 = cge_r(v23, v25);
		v28 = and_r(v5, v27);
		v29 = bic_r(v5, v28);
		v30 = any(&v29);
		if v30 {
			'b7: {
				v32 = lda_u64(a0, v29);
				v33 = lda_u32(a1, v29);
				sta_u32(a1, v29, add_r(v33, splat(1u32 as u32)));
				v38 = lda_u8_o(add64(v32, cat_w(v33, R([vdupq_n_u32(0); 1]))), v29);
				v39 = v38;
				v41 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v29), R([vdupq_n_u32(0); 1]));
				v42 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
				v45 = orr_r(v42, cne_r(v39, splat(92u32 as u32)));
				v46 = and_r(v29, v45);
				v47 = any(&v46);
				if v47 {
					v53 = clt_r(v39, splat(128u32 as u32));
					v54 = bic_r(v46, v53);
					v56 = clt_r(v39, splat(224u32 as u32));
					v57 = bic_r(v54, v56);
					v59 = clt_r(v39, splat(240u32 as u32));
					v60 = bic_r(v57, v59);
					v63 = bsl_r(v54, bsl_r(v57, bsl_r(v60, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
					sta_u32(a2, v46, v39);
					(v72, v73) = (v46, 1u32);
					'l6: loop {
						'b14: {
							v74 = any(&v72);
							if v74 {
								v80 = clt_r(splat(v73 as u32), v63);
								v81 = v80;
								v82 = and_r(v72, v81);
								v83 = lda_u32(a1, v82);
								v84 = lda_u32(v24, v82);
								v87 = and_r(v80, clt_r(v83, v84));
								v88 = and_r(v72, v87);
								v89 = any(&v88);
								if v89 {
									v92 = lda_u64(a0, v88);
									v93 = lda_u32(a1, v88);
									sta_u32(a1, v88, add_r(v93, splat(1u32 as u32)));
									v98 = lda_u8(add64(v92, cat_w(v93, R([vdupq_n_u32(0); 1]))), v88);
									v99 = v98;
									v100 = 8u32.wrapping_mul(v73);
									v101 = R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32((((v100 as u32) % 32) as i32)))));
									v102 = lda_u32(a2, v88);
									sta_u32(a2, v88, orr_r(v102, v101));
									v105 = bic_r(v88, v28);
									v106 = any(&v105);
									if v106 {
										v109 = v73.wrapping_add(1u32);
										(v72, v73) = (v105, v109);
										continue 'l6;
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
						v76 = bic_r(v46, v28);
						v77 = bsl_r(v76, v63, splat(0u32 as u32));
						v78 = orr_r(v28, v76);
						(v67, v68) = (v78, v77);
						break 'b7;
					}
				} else {
					(v67, v68) = (v28, splat(0u32 as u32));
					break 'b7;
				}
			}
			v69 = bic_r(v29, v67);
			v70 = any(&v69);
			if v70 {
				'b19: {
					v112 = lda_u32(a1, v69);
					v113 = lda_u32(v24, v69);
					v115 = cge_r(v112, v113);
					v116 = and_r(v69, v115);
					v117 = any(&v116);
					if v117 {
						v120 = ia111bcb25823e3c2(cx, fp.wrapping_add(2560), v116, splat(92u32 as u32), a2);
						v121 = bsl_r(v116, v120, v68);
						v122 = orr_r(v67, v116);
						(v125, v126) = (v122, v121);
						break 'b19;
					} else {
						(v125, v126) = (v67, v68);
						break 'b19;
					}
				}
				v127 = bic_r(v69, v125);
				v128 = any(&v127);
				if v128 {
					v130 = lda_u64(a0, v127);
					v131 = lda_u32(a1, v127);
					sta_u32(a1, v127, add_r(v131, splat(1u32 as u32)));
					v136 = lda_u8_o(add64(v130, cat_w(v131, R([vdupq_n_u32(0); 1]))), v127);
					v137 = v136;
					(v140, v141, v142, v143) = (v127, v127, v126, splat(v12 as u32));
					'l22: loop {
						v144 = any(&v140);
						if v144 {
							'b39: {
								'b38: {
									'b36: {
										'b37: {
											'b35: {
												'b34: {
													v146 = (words1(v137)[first(&v140) & 7] as u32);
													v148 = ceq_r(v137, splat(v146 as u32));
													v149 = and_r(v140, v148);
													v150 = bic_r(v140, v149);
													match v146 {
														34u32 => {
															v178 = any(&v149);
															if v178 {
																v186 = ia111bcb25823e3c2(cx, fp.wrapping_add(2560), v149, splat(34u32 as u32), a2);
																v187 = bsl_r(v149, v186, v142);
																(v153, v154) = (v10, v187);
																break 'b34;
															} else {
																(v140, v141, v142, v143) = (v150, v149, v142, v143);
																continue 'l22;
															}
														}
														92u32 => {
															(v153, v154) = (v149, v142);
															break 'b34;
														}
														110u32 => {
															(v157, v158) = (v149, v142);
															break 'b35;
														}
														114u32 => {
															(v165, v166) = (v149, v142);
															break 'b36;
														}
														116u32 => {
															(v161, v162) = (v149, v142);
															break 'b37;
														}
														117u32 => {
															(v169, v170) = (v149, v142);
															break 'b38;
														}
														_ => {
															(v173, v174, v175) = (v149, v142, v143);
															break 'b39;
														}
													}
												}
												v155 = any(&v153);
												if v155 {
													v190 = ia111bcb25823e3c2(cx, fp.wrapping_add(2560), v153, splat(92u32 as u32), a2);
													v191 = bsl_r(v153, v190, v154);
													(v157, v158) = (v10, v191);
													break 'b35;
												} else {
													(v140, v141, v142, v143) = (v150, v153, v154, v143);
													continue 'l22;
												}
											}
											v159 = any(&v157);
											if v159 {
												v194 = ia111bcb25823e3c2(cx, fp.wrapping_add(2560), v157, splat(10u32 as u32), a2);
												v195 = bsl_r(v157, v194, v158);
												(v161, v162) = (v10, v195);
												break 'b37;
											} else {
												(v140, v141, v142, v143) = (v150, v157, v158, v143);
												continue 'l22;
											}
										}
										v163 = any(&v161);
										if v163 {
											v198 = ia111bcb25823e3c2(cx, fp.wrapping_add(2560), v161, splat(9u32 as u32), a2);
											v199 = bsl_r(v161, v198, v162);
											(v165, v166) = (v10, v199);
											break 'b36;
										} else {
											(v140, v141, v142, v143) = (v150, v161, v162, v143);
											continue 'l22;
										}
									}
									v167 = any(&v165);
									if v167 {
										v202 = ia111bcb25823e3c2(cx, fp.wrapping_add(2560), v165, splat(13u32 as u32), a2);
										v203 = bsl_r(v165, v202, v166);
										(v169, v170) = (v10, v203);
										break 'b38;
									} else {
										(v140, v141, v142, v143) = (v150, v165, v166, v143);
										continue 'l22;
									}
								}
								v171 = any(&v169);
								if v171 {
									'b54: {
										v206 = i29dc93efb5b60de4(cx, fp.wrapping_add(2560), v169, a0, a1);
										v208 = ceq_r(v206, splat(4294967295u32 as u32));
										v209 = and_r(v169, v208);
										v210 = bic_r(v169, v208);
										v211 = bsl_r(v209, splat(4294967295u32 as u32), v143);
										v212 = any(&v210);
										if v212 {
											v215 = ia111bcb25823e3c2(cx, fp.wrapping_add(2560), v210, v206, a2);
											v216 = bsl_r(v210, v215, v211);
											v219 = v216;
											break 'b54;
										} else {
											v219 = v211;
											break 'b54;
										}
									}
									v220 = bsl_r(v169, v219, v170);
									(v173, v174, v175) = (v10, v220, v219);
									break 'b39;
								} else {
									(v140, v141, v142, v143) = (v150, v169, v170, v143);
									continue 'l22;
								}
							}
							v176 = any(&v173);
							if v176 {
								v222 = lda_u32(a1, v173);
								sta_u32(a1, v173, sub_r(v222, splat(1u32 as u32)));
								v225 = ia111bcb25823e3c2(cx, fp.wrapping_add(2560), v173, splat(92u32 as u32), a2);
								v226 = bsl_r(v173, v225, v174);
								(v140, v141, v142, v143) = (v150, v10, v226, v175);
								continue 'l22;
							} else {
								(v140, v141, v142, v143) = (v150, v173, v174, v175);
								continue 'l22;
							}
						} else {
							v50 = v142;
							break 'b5;
						}
					}
				} else {
					v50 = v126;
					break 'b5;
				}
			} else {
				v50 = v68;
				break 'b5;
			}
		} else {
			v50 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v50;
}

/// `rel_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8623cc204460d79(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if862cd7716eef46f(cx: Cx) {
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
	i6ff7f9b12910ffa6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8b3e8c18ebdcca6(cx: &Cx, fp: *mut u8, k: R<1>) {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8df47f4a7f0ad3c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<2> {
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
					v99 = i1b64880e16c5d9ba(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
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
			v32 = i1b64880e16c5d9ba(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8f9b17efa3d335f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `state_has`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if983328319aee3eb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<1>;
	v0 = k;
	v6 = fla((fp as u64).wrapping_add(13568), 352);
	v7 = fla((fp as u64).wrapping_add(24832), 352);
	idb560672a1c04c5b(cx, fp.wrapping_add(36864), v0, a0, a1, a2, a3);
	v9 = fla((fp as u64).wrapping_add(66048), 352);
	cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(66048), &v0, 352);
	cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(24832), &v0, 352);
	v12 = i2a584ef6f9b2fc77(cx, fp.wrapping_add(36864), v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9aaa95a7e0d2ffb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = iea754ffa438d9f03(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
	v23 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9b19b1b3af90219(cx: Cx) {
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
	i4872b41d18ab1ad5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9e48d189e19fa0e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa1a9fdcb49f90ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ib7eb63c4db31c67a(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = i35c345ee8039ea96(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i62dbcac17f5dec4e(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa6896e71a6410a5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (fp as u64).wrapping_add(1536);
		v17 = i281af2e3ad7a369c(cx, fp.wrapping_add(3072), v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = ib9bb908e5670916f(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = i281af2e3ad7a369c(cx, fp.wrapping_add(3072), v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = ib9bb908e5670916f(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = ib9bb908e5670916f(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa74773d34be8fd5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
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
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v9 = 0u32;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v33 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v34 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(2048), v1, a0, v33, a3, 1u32);
			v35 = lo::<1, 2>(v34);
			v40 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = clt_r(v35, v40);
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v35, v40);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v44);
				v58 = add_r(v40, mul_r(v51, v56));
				(v61, v62, v63) = (v44, v44, splat(v9 as u32));
				'l6: loop {
					v64 = any(&v61);
					if v64 {
						v66 = iota(cx.lid0 % 32);
						v67 = (words1(v66)[first(&v61) & 7] as u32);
						v69 = ceq_r(v66, splat(v67 as u32));
						v70 = and_r(v61, v69);
						v71 = (l64(a0)[first(&v70) & 7] as u64);
						v72 = (l64(a1)[first(&v70) & 7] as u64);
						v73 = (l64(a2)[first(&v70) & 7] as u64);
						v74 = (words1(a3)[first(&v70) & 7] as u32);
						v75 = i75292d8800a24250(cx, fp.wrapping_add(2048), v70, v71, v72, v73, 0u32, v74);
						v76 = bsl_r(v70, splat(v75 as u32), v63);
						v77 = bic_r(v61, v70);
						(v61, v62, v63) = (v77, v70, v76);
						continue 'l6;
					} else {
						v80 = bsl_r(v44, add_r(v58, v63), v35);
						v49 = v80;
						break 'b5;
					}
				}
			} else {
				v49 = v35;
				break 'b5;
			}
		} else {
			v47 = i7ee1557f55dff40e(cx, fp.wrapping_add(0), v1, v13, v17, v22, a3);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `refs_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa7aacea4c93cefc(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v5, v54);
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
				v101 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v102 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v97, v48, v101);
				i83043dc7b5b1af72(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(0u64), 30u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_group_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifabae252479de5a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<1>, a7: u32, a8: u64) {
	let mut v8: R<1>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v30: i64;
	let mut v31: i32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v139: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v171: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: u64;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v206: R<1>;
	let mut v211: R<1>;
	v8 = k;
	v19 = 0u32;
	v21 = 0u64;
	v30 = 0i64;
	v31 = 0i32;
	v34 = a4.wrapping_add(40u32);
	v38 = (((a3.wrapping_add(((v34.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v38 == 0u32)) {
		return ;
	} else {
		v43 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v43 != 3u64)) {
			'b9: {
				v47 = ceq_r(a6, splat(0u32 as u32));
				v48 = and_r(v8, v47);
				v49 = any(&v48);
				if v49 {
					i296f12be0cf8f499(cx, fp.wrapping_add(9728), v48, a0, a1, a2, a3, a4, a5, 0u32, v38);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v51 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v51 < ((v38 as u64)))) {
					v60 = (v51 as u32);
					v63 = v60;
					break 'b10;
				} else {
					v63 = v38;
					break 'b10;
				}
			}
			(v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76) = (v8, a6, splat64(v30 as u64), splat64(v30 as u64), splat64(v21 as u64), splat(v19 as u32), splat(v31 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
			'l11: loop {
				'b16: {
					v77 = any(&v65);
					if v77 {
						v86 = clt_r(v66, splat(v63 as u32));
						v87 = and_r(v65, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i4b238732b386ebee(cx, fp.wrapping_add(11264), v87, a3, splat(v34 as u32), v66, splat(1u32 as u32));
							v93 = bsl_w(v87, v91, v67);
							v94 = lo::<1, 2>(v93);
							v95 = i44a083cce78e90e0(cx, fp.wrapping_add(19456), v87, a1, a2, v94);
							v96 = fla((fp as u64).wrapping_add(16128), 80);
							i3291427a7694ae4b(cx, fp.wrapping_add(19456), v87, a1, v95);
							v98 = fla((fp as u64).wrapping_add(28160), 80);
							cpyb((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(28160), &v87, 80);
							v100 = i151aedc7069fe6e7(cx, fp.wrapping_add(19456), v87, v96, v94, splat(a5 as u32));
							v101 = bsl_w(v87, v100, v68);
							v105 = i449bce478da9d16b(cx, fp.wrapping_add(10752), v87, 0u64, 0u32, v101);
							v106 = bsl_w(v87, v105, v69);
							v107 = a0.wrapping_add(336u64);
							v109 = v106;
							v113 = bsl_r(v87, (lo::<1, 2>(and_r(shr64(v109, (8u64 as u32) % 64), splat64(255u64 as u64)))), v70);
							v116 = add64(splat64(v107 as u64), mul64(cat_w(v113, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v119 = eq64(and_r(v109, splat64(1u64 as u64)), splat64(0u64 as u64));
							v120 = and_r(v87, v119);
							v121 = bic_r(v87, v119);
							v123 = bsl_r(v121, splat((-1i64 as i32) as u32), bsl_r(v120, splat((1i64 as i32) as u32), v71));
							v124 = bsl_r(v87, v123, v72);
							{ let a = at(0u64.wrapping_add((v107 as u64)), v113, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), v124)); let ys = [0; 8]; let b = bits(&v87); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v128 = a0.wrapping_add(51536u64);
							v131 = bsl_r(v87, (lo::<1, 2>(shr64(v109, (56u64 as u32) % 64))), v73);
							v133 = orr_r(shl64(v109, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v136, v137, v138) = (v87, v133, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v139 = any(&v136);
									if v139 {
										v160 = eq64(and_r(v137, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v161 = and_r(v136, v160);
										v162 = any(&v161);
										if v162 {
											v166 = bsl_w(v161, shl64(v137, (1u64 as u32) % 64), v137);
											v168 = bsl_r(v161, add_r(v138, splat(1u32 as u32)), v138);
											(v136, v137, v138) = (v161, v166, v168);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v142 = bsl_r(v87, add_r(v138, splat(1u32 as u32)), v74);
								v143 = mul_r(v131, splat(32u32 as u32));
								v145 = clt_r(v142, splat(32u32 as u32));
								v146 = and_r(v87, v145);
								v147 = bic_r(v87, v145);
								v149 = bsl_r(v147, splat(32u32 as u32), bsl_r(v146, v142, v75));
								v152 = bsl_r(v87, sub_r(add_r(v143, v149), splat(1u32 as u32)), v76);
								i5c60dbf98bb4e460(cx, fp.wrapping_add(9728), v87, add64(splat64(v128 as u64), mul64(cat_w(v152, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
								if v88 {
									v171 = add_r(v66, splat(a7 as u32));
									(v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76) = (v87, v171, v93, v101, v106, v113, v123, v124, v131, v142, v149, v152);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v81 = ceq_r(a6, splat(0u32 as u32));
					v82 = and_r(v8, v81);
					v83 = any(&v82);
					if v83 {
						(((a0 as u64)) as *mut u64).write_unaligned(v51.wrapping_sub(((v63 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v63 != 0u32)) {
						(v185, v186) = (v8, a6);
						'l30: loop {
							v187 = any(&v185);
							if v187 {
								v190 = clt_r(v186, splat(256u32 as u32));
								v191 = and_r(v185, v190);
								v192 = any(&v191);
								if v192 {
									'b38: {
										v195 = a0.wrapping_add(80u64);
										v197 = add64(splat64(v195 as u64), cat_w(v186, R([vdupq_n_u32(0); 1])));
										v198 = ld_u8((0u64.wrapping_add((v195 as u64))) as *const u8, ix_on(v191, v186), 1);
										v201 = cle_r(v198, splat(32u32 as u32));
										v202 = and_r(v191, v201);
										v203 = any(&v202);
										if v203 {
											v206 = ib25519675650ed56(cx, fp.wrapping_add(9728), v202, a0, v186);
											{ let i = words1(v186); stj_u8(v202, v206, |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v192 {
										v211 = add_r(v186, splat(a7 as u32));
										(v185, v186) = (v191, v211);
										continue 'l30;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						}
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

/// `wv_cout`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifada5409e3abdc44(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v9 = i7ec8012f38074711(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3, a4);
	v13 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v9), splat(4u32 as u32))));
	v16 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v13), 1);
	return and_r(v16, splat(7));
}

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb19a142cb4bb4d8(cx: Cx) {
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
	i55baca36b98fc069(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb234673a472ae46(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v37: bool;
	let mut v40: bool;
	let mut v19: u32;
	let mut v20: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v35: bool;
	let mut v44: bool;
	let mut v57: bool;
	let mut v55: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = ibbe2033601752974(cx, fp.wrapping_add(13312), v0, a0, v12);
		v16 = ibbe2033601752974(cx, fp.wrapping_add(13312), v0, a0, v14);
		v17 = (v14 != 4294967295u32);
		if v17 {
			v37 = (v14 != v12);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v17;
			break 'b3;
		}
	}
	'b7: {
		if v40 {
			(v19, v20) = (v14, 0u32);
			'l6: loop {
				v21 = (fp as u64).wrapping_add(7168);
				v22 = (fp as u64).wrapping_add(9728);
				i54b53900a77b4d42(cx, fp.wrapping_add(13312), v0, a0, v19);
				v24 = (fp as u64).wrapping_add(22016);
				core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
				core::ptr::copy((v22 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
				v28 = (((v22.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v29 = ib2bd8a6116df59a0(cx, fp.wrapping_add(13312), v0, v21);
				v30 = v20.wrapping_add(v29);
				v31 = any(&v0);
				if v31 {
					'b15: {
						v44 = (v28 != 4294967295u32);
						if v44 {
							v47 = (v28 != v12);
							v50 = v47;
							break 'b15;
						} else {
							v50 = v44;
							break 'b15;
						}
					}
					if v50 {
						(v19, v20) = (v28, v30);
						continue 'l6;
					} else {
						(v33, v34) = (v28, v30);
						break 'b7;
					}
				} else {
					(v33, v34) = (v28, v30);
					break 'b7;
				}
			}
		} else {
			(v33, v34) = (v14, 0u32);
			break 'b7;
		}
	}
	'b14: {
		v35 = (v12 == 4294967295u32);
		if v35 {
			v57 = v35;
			break 'b14;
		} else {
			v55 = (v33 != v12);
			v57 = v55;
			break 'b14;
		}
	}
	'b22: {
		if v57 {
			if ((v15 > v16)) {
				v64 = v15;
				break 'b22;
			} else {
				v64 = v16;
				break 'b22;
			}
		} else {
			v62 = v16.wrapping_sub(v15).wrapping_add(v34);
			v64 = v62;
			break 'b22;
		}
	}
	v65 = (fp as u64).wrapping_add(12288);
	(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v12);
	(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v14);
	(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v15);
	(((v65.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v16);
	(((v65.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v65.wrapping_add(20u64) as u64)) as *mut u8).write_unaligned((v57 as u8));
	return ;
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb2f5a69cc060592(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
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
	let mut v57: u32;
	let mut v61: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14080);
		ic274448fc5f9cce2(cx, fp.wrapping_add(32256), v3, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(51712);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		v20 = (((v14.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(20736);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(22784);
		i2aad52c6f8475174(cx, fp.wrapping_add(32256), v3, v24, v20);
		v27 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i66e97e4abdc83e73(cx, fp.wrapping_add(32256), v3, a0, v33);
		v35 = (fp as u64).wrapping_add(32256);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28416);
		i1118af07ee5db4a2(cx, fp.wrapping_add(32256), v3, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(57856);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v47 > 1u32)) {
					v61 = v47;
					break 'b6;
				} else {
					v61 = 1u32;
					break 'b6;
				}
			}
			v62 = v45.wrapping_mul(v61);
			v57 = v62;
			break 'b3;
		}
	}
	return v57;
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb4b12b7a529300f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14080);
		ic274448fc5f9cce2(cx, fp.wrapping_add(39424), v3, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(22784);
		i2aad52c6f8475174(cx, fp.wrapping_add(39424), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(42496);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v3, a0, v31);
		v33 = (fp as u64).wrapping_add(39424);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (fp as u64).wrapping_add(25088);
				i9b0baa75bd29e828(cx, fp.wrapping_add(39424), v3, v12);
				v56 = (fp as u64).wrapping_add(54784);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (fp as u64).wrapping_add(32000);
				i9b0baa75bd29e828(cx, fp.wrapping_add(39424), v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb528fc0c5abd162(cx: Cx) {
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
	i54a8b6c1d2f50109(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb6c63292c9f39a5(cx: Cx) {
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
	i57f4b03cb5287ed5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `kill_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb73aabecb666796(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = id4edd36cc458d335(cx, fp.wrapping_add(2560), v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v50 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19, v20) = (v27, v50, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf69463369444fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = if4b2039b3708dfb4(cx, fp.wrapping_add(2048), v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc0c68ca70ea6a6d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v65: R<1>;
	let mut v69: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v92: u64;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v100: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	'b3: {
		v3 = k;
		v27 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a2 as u64)) as *const u64).read_unaligned();
		v36 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = sub_r(v43, splat(1u32 as u32));
		v45 = (v27 == 4u32);
		if v45 {
			v47 = (v29 == 1u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v45;
			break 'b3;
		}
	}
	'b6: {
		if v50 {
			v52 = i227ab365732390e4(cx, fp.wrapping_add(14336), v3, a0, a1, a3, a5, a6, v44);
			v54 = ge64s(v52, splat64(((v31 as i64)) as u64));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(if v50 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b10: {
		v58 = v57;
		v59 = and_r(v3, v58);
		v60 = bic_r(v3, v59);
		v61 = any(&v60);
		if v61 {
			(v67, v68) = (v60, 0u32);
			'l9: loop {
				'b15: {
					v69 = any(&v67);
					if v69 {
						v85 = clt_r(splat(v68 as u32), v44);
						v86 = and_r(v67, v85);
						v87 = any(&v86);
						if v87 {
							v90 = fla((fp as u64).wrapping_add(8960), 128);
							v92 = ((v68 as u64)).wrapping_mul(8u64);
							v93 = add64(v90, splat64(v92 as u64));
							v94 = i8bf598240f651c2c(cx, fp.wrapping_add(14336), v86, a0, a1, a3, a5, a6, v68);
							stj_u64(v86, v94, |j| (((fp as u64).wrapping_add(8960).wrapping_add((v92 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v96 = bic_r(v86, v59);
							v97 = any(&v96);
							if v97 {
								v100 = v68.wrapping_add(1u32);
								(v67, v68) = (v96, v100);
								continue 'l9;
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					} else {
						break 'b15;
					}
				}
				v71 = fla((fp as u64).wrapping_add(8960), 128);
				v72 = ibe571382e8af2231(cx, fp.wrapping_add(14336), v60, a0, a1, a2, a4, v71, v44);
				v73 = ceq_r(v72, splat(0u32 as u32));
				v77 = orr_r(v73, cne_r(and_r(v72, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v78 = and_r(v60, v77);
				v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v80 = orr_r(v59, v78);
				v81 = bic_r(v60, v80);
				v82 = any(&v81);
				if v82 {
					'b22: {
						v104 = sub_r(and_r(v72, splat(268435455u32 as u32)), splat(1u32 as u32));
						v105 = a7;
						v106 = and_r(v81, v105);
						v107 = any(&v106);
						if v107 {
							v111 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
							v114 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v106, v111), 1);
							v116 = bsl_r(v106, cge_r(v104, v114), a7);
							v119 = v116;
							break 'b22;
						} else {
							v119 = a7;
							break 'b22;
						}
					}
					'b25: {
						v120 = v119;
						v121 = and_r(v81, v120);
						v122 = any(&v121);
						if v122 {
							v126 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
							v129 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v121, v126), 1);
							v131 = bsl_r(v121, clt_r(v104, v129), v119);
							v134 = v131;
							break 'b25;
						} else {
							v134 = v119;
							break 'b25;
						}
					}
					'b28: {
						v135 = v134;
						v136 = and_r(v81, v135);
						v137 = any(&v136);
						if v137 {
							v139 = add_r(splat(v36 as u32), a4);
							v143 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v136, v139), 4);
							v144 = i02b4556c8eeca10f(cx, fp.wrapping_add(22528), v136, a0, v143);
							v146 = lda_u64_o(add64(v144, splat64(600u64 as u64)), v136);
							v152 = lda_u32_o(add64(v144, add64(v146, cat_w(mul_r(splat(4u32 as u32), v104), R([vdupq_n_u32(0); 1])))), v136);
							v154 = bsl_r(v136, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v152.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v134);
							v157 = v154;
							break 'b28;
						} else {
							v157 = v134;
							break 'b28;
						}
					}
					v158 = bsl_r(v81, v157, v79);
					v65 = v158;
					break 'b10;
				} else {
					v65 = v79;
					break 'b10;
				}
			}
		} else {
			v65 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v65;
}

