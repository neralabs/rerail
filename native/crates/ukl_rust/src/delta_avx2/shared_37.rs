//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6572db824dce4b95(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: u64;
	let mut v183: i64;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v283: i64;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v294: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v319: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v377: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v352: i64;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v390: i64;
	let mut v391: R<2>;
	let mut v392: i64;
	let mut v394: i64;
	let mut v395: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v433: i64;
	let mut v434: R<2>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v451: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v46 = i40dd3f4f563993ef(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
		v47 = v46;
		v48 = and_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			v51 = ib5fd94234f0a3630(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v48, a0, a1, a2, a3);
			(v54, v55) = (v48, v51);
			break 'b3;
		} else {
			(v54, v55) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v56 = bic_r(v1, v54);
		v57 = any(&v56);
		if v57 {
			'b9: {
				v59 = i08665a1ef45f22f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v56, a0, a2);
				v62 = cne_r(and_r(v59, splat(65535u32 as u32)), splat(21u32 as u32));
				v63 = and_r(v56, v62);
				v64 = any(&v63);
				if v64 {
					(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v63)] as u32));
					v70 = bsl_r(v63, splat(4u32 as u32), v55);
					v71 = orr_r(v54, v63);
					(v74, v75) = (v71, v70);
					break 'b9;
				} else {
					(v74, v75) = (v54, v55);
					break 'b9;
				}
			}
			v76 = bic_r(v56, v74);
			v77 = any(&v76);
			if v77 {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				v81 = a0.wrapping_add(32u64);
				v82 = (((v79 as u64)) as *const u64).read_unaligned();
				v83 = i9006433d3ff736fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v76, v80, v81, v82, a2);
				(v86, v87, v88, v89) = (v76, v83, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v90 = any(&v86);
						if v90 {
							v100 = cne_r(v87, splat(4294967295u32 as u32));
							v101 = and_r(v86, v100);
							v102 = any(&v101);
							if v102 {
								v105 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v101, splat64(a0 as u64), v87);
								v110 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v105, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v111 = and_r(v101, v110);
								v113 = ceq_r(v88, splat(0u32 as u32));
								v114 = bic_r(v111, v113);
								v116 = bsl_r(v111, bsl_r(v114, v89, v87), v89);
								v118 = bsl_r(v111, add_r(v88, splat(1u32 as u32)), v88);
								v119 = bic_r(v101, v74);
								v120 = any(&v119);
								if v120 {
									v123 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, splat64(a0 as u64), a2, v87);
									v124 = bsl_r(v119, v123, v87);
									(v86, v87, v88, v89) = (v119, v124, v118, v116);
									continue 'l12;
								} else {
									(v92, v93) = (v118, v116);
									break 'b17;
								}
							} else {
								(v92, v93) = (v88, v89);
								break 'b17;
							}
						} else {
							(v92, v93) = (v88, v89);
							break 'b17;
						}
					}
					'b22: {
						v95 = cne_r(v92, splat(1u32 as u32));
						v96 = and_r(v76, v95);
						v97 = any(&v96);
						if v97 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v96)] as u32));
							v128 = bsl_r(v96, splat(5u32 as u32), v75);
							v129 = orr_r(v74, v96);
							(v132, v133) = (v129, v128);
							break 'b22;
						} else {
							(v132, v133) = (v74, v75);
							break 'b22;
						}
					}
					v134 = bic_r(v76, v132);
					v135 = any(&v134);
					if v135 {
						'b27: {
							v137 = i5f04e697229a5c6d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v134, a0, v93, 29u32);
							v139 = cne_r(v137, splat(4294967295u32 as u32));
							v140 = and_r(v134, v139);
							v141 = any(&v140);
							if v141 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v93)[last(&v140)] as u32));
								v145 = bsl_r(v140, splat(6u32 as u32), v133);
								v146 = orr_r(v132, v140);
								(v149, v150) = (v146, v145);
								break 'b27;
							} else {
								(v149, v150) = (v132, v133);
								break 'b27;
							}
						}
						v151 = bic_r(v134, v149);
						v152 = any(&v151);
						if v152 {
							'b32: {
								v154 = i5f04e697229a5c6d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v151, a0, a2, 28u32);
								v156 = cne_r(v154, splat(4294967295u32 as u32));
								v157 = and_r(v151, v156);
								v158 = any(&v157);
								if v158 {
									(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v157)] as u32));
									v162 = bsl_r(v157, splat(7u32 as u32), v150);
									v163 = orr_r(v149, v157);
									(v166, v167) = (v163, v162);
									break 'b32;
								} else {
									(v166, v167) = (v149, v150);
									break 'b32;
								}
							}
							v168 = bic_r(v151, v166);
							v169 = any(&v168);
							if v169 {
								v171 = fla(cx.fp as u64 + 1792, 8);
								v172 = i41abb8709723c5a6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v168, splat64(a0 as u64), v93, v171, splat64(a3 as u64));
								v174 = cne_r(v172, splat(4294967295u32 as u32));
								v175 = and_r(v168, v174);
								v176 = bsl_r(v175, v172, v167);
								v177 = orr_r(v166, v175);
								v178 = bic_r(v168, v177);
								v179 = any(&v178);
								if v179 {
									'b39: {
										v182 = a0.wrapping_add(168u64);
										v183 = (((v182 as u64)) as *const i64).read_unaligned();
										v184 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v185 = ld64n((cx.fp as u64 + 1792) as u64);
										iedd524efba1a787d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a1, 0u32, v183, v184, v185, (0i64 as i64), (0i64 as i64), (0i64 as i64));
										v187 = i5f04e697229a5c6d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a0, v93, 30u32);
										v189 = cne_r(v187, splat(4294967295u32 as u32));
										v190 = and_r(v178, v189);
										v191 = any(&v190);
										if v191 {
											v194 = i17a75dedf92817c5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v190, splat64(a0 as u64), splat64(a1 as u64), a2, splat((-1i64 as i32) as u32), v187, splat64(a3 as u64));
											v196 = cne_r(v194, splat(4294967295u32 as u32));
											v197 = and_r(v190, v196);
											v198 = bsl_r(v197, v194, v176);
											v199 = orr_r(v177, v197);
											(v202, v203) = (v199, v198);
											break 'b39;
										} else {
											(v202, v203) = (v177, v176);
											break 'b39;
										}
									}
									v204 = bic_r(v178, v202);
									v205 = any(&v204);
									if v205 {
										v207 = i5f04e697229a5c6d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v204, a0, a2, 27u32);
										v209 = ceq_r(v207, splat(4294967295u32 as u32));
										v210 = and_r(v204, v209);
										v211 = bsl_r(v210, splat(4294967295u32 as u32), v203);
										v212 = orr_r(v202, v210);
										v213 = bic_r(v204, v212);
										v214 = any(&v213);
										if v214 {
											'b46: {
												v217 = i08665a1ef45f22f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v213, a0, v207);
												v220 = cne_r(and_r(v217, splat(65535u32 as u32)), splat(23u32 as u32));
												v221 = and_r(v213, v220);
												v222 = any(&v221);
												if v222 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v207)[last(&v221)] as u32));
													v226 = bsl_r(v221, splat(8u32 as u32), v211);
													v227 = orr_r(v212, v221);
													(v230, v231) = (v227, v226);
													break 'b46;
												} else {
													(v230, v231) = (v212, v211);
													break 'b46;
												}
											}
											v232 = bic_r(v213, v230);
											v233 = any(&v232);
											if v233 {
												v235 = (((v79 as u64)) as *const u64).read_unaligned();
												v236 = (((v79 as u64)) as *const u64).read_unaligned();
												v237 = i9006433d3ff736fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v232, v235, v81, v236, v207);
												(v240, v241, v242, v243, v244) = (v232, v237, v230, splat((0i64 as i32) as u32), v231);
												'l49: loop {
													'b54: {
														v245 = any(&v240);
														if v245 {
															v253 = cne_r(v241, splat(4294967295u32 as u32));
															v254 = and_r(v240, v253);
															v255 = any(&v254);
															if v255 {
																'b59: {
																	v258 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v254, splat64(a0 as u64), v241);
																	v260 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
																	v261 = and_r(v254, v260);
																	v262 = bic_r(v254, v261);
																	v263 = bic_r(v262, v242);
																	v264 = any(&v263);
																	if v264 {
																		'b60: {
																			v267 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v263, splat64(a0 as u64), v241);
																			v268 = and_r(v267, splat(65535u32 as u32));
																			v270 = ceq_r(v268, splat(25u32 as u32));
																			v271 = and_r(v263, v270);
																			v272 = bic_r(v263, v270);
																			v273 = any(&v271);
																			if v273 {
																				v283 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																				v284 = ieae9dbce41b1e7d3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v271, splat64(a0 as u64), splat64(a1 as u64), a2, v243, splat64(v283 as u64), v241, splat64(a3 as u64));
																				v286 = cne_r(v284, splat(4294967295u32 as u32));
																				v287 = and_r(v271, v286);
																				v288 = bsl_r(v287, v284, v244);
																				v289 = orr_r(v242, v287);
																				(v292, v293) = (v288, v289);
																				break 'b60;
																			} else {
																				(v292, v293) = (v244, v242);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v294 = any(&v272);
																			if v294 {
																				'b70: {
																					v297 = ceq_r(v268, splat(26u32 as u32));
																					v298 = and_r(v272, v297);
																					v299 = bic_r(v272, v297);
																					v300 = any(&v298);
																					if v300 {
																						'b71: {
																							v310 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v298, splat64(a0 as u64), v241, 33u32);
																							v312 = ceq_r(v310, splat(4294967295u32 as u32));
																							v313 = and_r(v298, v312);
																							v314 = any(&v313);
																							if v314 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v313)] as u32));
																								v322 = bsl_r(v313, splat(9u32 as u32), v292);
																								v323 = orr_r(v293, v313);
																								(v326, v327) = (v323, v322);
																								break 'b71;
																							} else {
																								(v326, v327) = (v293, v292);
																								break 'b71;
																							}
																						}
																						v328 = bic_r(v298, v261);
																						v329 = bic_r(v328, v326);
																						v330 = any(&v329);
																						if v330 {
																							'b83: {
																								v332 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v329, splat64(a0 as u64), v310);
																								v335 = cne_r(and_r(v332, splat(65535u32 as u32)), splat(25u32 as u32));
																								v336 = and_r(v329, v335);
																								v337 = any(&v336);
																								if v337 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v310)[last(&v336)] as u32));
																									v341 = bsl_r(v336, splat(10u32 as u32), v327);
																									v342 = orr_r(v326, v336);
																									(v345, v346) = (v342, v341);
																									break 'b83;
																								} else {
																									(v345, v346) = (v326, v327);
																									break 'b83;
																								}
																							}
																							v347 = bic_r(v329, v261);
																							v348 = bic_r(v347, v345);
																							v349 = any(&v348);
																							if v349 {
																								v352 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																								v353 = ieae9dbce41b1e7d3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v348, splat64(a0 as u64), splat64(a1 as u64), a2, v243, splat64(v352 as u64), v310, splat64(a3 as u64));
																								v355 = cne_r(v353, splat(4294967295u32 as u32));
																								v356 = and_r(v348, v355);
																								v357 = bsl_r(v356, v353, v346);
																								v358 = orr_r(v345, v356);
																								(v317, v318) = (v357, v358);
																								break 'b70;
																							} else {
																								(v317, v318) = (v346, v345);
																								break 'b70;
																							}
																						} else {
																							(v317, v318) = (v327, v326);
																							break 'b70;
																						}
																					} else {
																						(v317, v318) = (v292, v293);
																						break 'b70;
																					}
																				}
																				v319 = any(&v299);
																				if v319 {
																					'b82: {
																						v362 = ceq_r(v268, splat(27u32 as u32));
																						v363 = and_r(v299, v362);
																						v364 = bic_r(v299, v362);
																						v365 = any(&v363);
																						if v365 {
																							'b84: {
																								v368 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v363, splat64(a0 as u64), v241, 35u32);
																								v370 = ceq_r(v368, splat(4294967295u32 as u32));
																								v371 = and_r(v363, v370);
																								v372 = any(&v371);
																								if v372 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v371)] as u32));
																									v380 = bsl_r(v371, splat(11u32 as u32), v317);
																									v381 = orr_r(v318, v371);
																									(v384, v385) = (v381, v380);
																									break 'b84;
																								} else {
																									(v384, v385) = (v318, v317);
																									break 'b84;
																								}
																							}
																							v386 = bic_r(v363, v261);
																							v387 = bic_r(v386, v384);
																							v388 = any(&v387);
																							if v388 {
																								v390 = (((v182 as u64)) as *const i64).read_unaligned();
																								v391 = sx64(v243);
																								v392 = ((-1i64 as i32) as i64);
																								v394 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v395 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, splat64(a0 as u64), v368);
																								i114e214e0b160e7f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, splat64(a1 as u64), 1u32, splat64(v390 as u64), v184, v391, splat64(v392 as u64), splat64(v394 as u64), v395);
																								(v399, v400, v401, v402) = (v387, splat(0u32 as u32), v385, v384);
																								'l91: loop {
																									v403 = any(&v399);
																									if v403 {
																										v406 = clt_r(v400, splat(2u32 as u32));
																										v407 = and_r(v399, v406);
																										v408 = any(&v407);
																										if v408 {
																											'b98: {
																												v412 = ceq_r(v400, splat(0u32 as u32));
																												v413 = bic_r(v407, v412);
																												v415 = (words1(bsl_r(v413, splat(36u32 as u32), splat(34u32 as u32)))[first(&v407)] as u32);
																												v416 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v407, splat64(a0 as u64), v241, v415);
																												v418 = ceq_r(v416, splat(4294967295u32 as u32));
																												v419 = and_r(v407, v418);
																												v420 = any(&v419);
																												if v420 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v419)] as u32));
																													v424 = bsl_r(v419, splat(12u32 as u32), v401);
																													v425 = orr_r(v402, v419);
																													(v428, v429) = (v425, v424);
																													break 'b98;
																												} else {
																													(v428, v429) = (v402, v401);
																													break 'b98;
																												}
																											}
																											'b101: {
																												v430 = bic_r(v407, v428);
																												v431 = any(&v430);
																												if v431 {
																													v433 = (((v182 as u64)) as *const i64).read_unaligned();
																													v434 = cat_w(v400, R([vdupq_n_u32(0); 1]));
																													i114e214e0b160e7f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v430, splat64(a1 as u64), 2u32, splat64(v433 as u64), v184, v391, splat64(v392 as u64), v434, cat_w(v416, R([vdupq_n_u32(0); 1])));
																													v437 = i340c8abc8da89411(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v430, splat64(a0 as u64), splat64(a1 as u64), v416, splat64(a3 as u64));
																													v439 = cne_r(v437, splat(4294967295u32 as u32));
																													v440 = and_r(v430, v439);
																													v441 = bsl_r(v440, v437, v429);
																													v442 = orr_r(v428, v440);
																													(v445, v446) = (v442, v441);
																													break 'b101;
																												} else {
																													(v445, v446) = (v428, v429);
																													break 'b101;
																												}
																											}
																											v447 = bic_r(v407, v445);
																											v448 = any(&v447);
																											if v448 {
																												v451 = bsl_r(v447, add_r(v400, splat(1u32 as u32)), v400);
																												(v399, v400, v401, v402) = (v447, v451, v446, v445);
																												continue 'l91;
																											} else {
																												(v375, v376) = (v446, v445);
																												break 'b82;
																											}
																										} else {
																											(v375, v376) = (v401, v402);
																											break 'b82;
																										}
																									} else {
																										(v375, v376) = (v401, v402);
																										break 'b82;
																									}
																								}
																							} else {
																								(v375, v376) = (v385, v384);
																								break 'b82;
																							}
																						} else {
																							(v375, v376) = (v317, v318);
																							break 'b82;
																						}
																					}
																					v377 = any(&v364);
																					if v377 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v364)] as u32));
																						v455 = bsl_r(v364, splat(13u32 as u32), v375);
																						v456 = orr_r(v376, v364);
																						(v303, v304) = (v456, v455);
																						break 'b67;
																					} else {
																						(v303, v304) = (v376, v375);
																						break 'b67;
																					}
																				} else {
																					(v303, v304) = (v318, v317);
																					break 'b67;
																				}
																			} else {
																				(v303, v304) = (v293, v292);
																				break 'b67;
																			}
																		}
																		v305 = bic_r(v263, v261);
																		v306 = bic_r(v305, v303);
																		v308 = bsl_r(v306, add_r(v243, splat((1i64 as i32) as u32)), v243);
																		(v276, v277, v278) = (v303, v308, v304);
																		break 'b59;
																	} else {
																		(v276, v277, v278) = (v242, v243, v244);
																		break 'b59;
																	}
																}
																v279 = bic_r(v254, v276);
																v280 = any(&v279);
																if v280 {
																	v459 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v279, splat64(a0 as u64), v207, v241);
																	v460 = bsl_r(v279, v459, v241);
																	(v240, v241, v242, v243, v244) = (v279, v460, v276, v277, v278);
																	continue 'l49;
																} else {
																	(v247, v248) = (v276, v278);
																	break 'b54;
																}
															} else {
																(v247, v248) = (v242, v244);
																break 'b54;
															}
														} else {
															(v247, v248) = (v242, v244);
															break 'b54;
														}
													}
													v249 = bic_r(v232, v247);
													v250 = bsl_r(v249, splat(4294967295u32 as u32), v248);
													v67 = v250;
													break 'b8;
												}
											} else {
												v67 = v231;
												break 'b8;
											}
										} else {
											v67 = v211;
											break 'b8;
										}
									} else {
										v67 = v203;
										break 'b8;
									}
								} else {
									v67 = v176;
									break 'b8;
								}
							} else {
								v67 = v167;
								break 'b8;
							}
						} else {
							v67 = v150;
							break 'b8;
						}
					} else {
						v67 = v133;
						break 'b8;
					}
				}
			} else {
				v67 = v75;
				break 'b8;
			}
		} else {
			v67 = v55;
			break 'b8;
		}
	}
	return v67;
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6575b266e96be025(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b5: {
		v2 = k;
		v6 = (l64(a0)[first(&v2)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v2, v8);
		v10 = (l64(a1)[first(&v2)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i9017afc2bc26339f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a1, a2);
			v18 = lda_u64(a1, v2);
			v20 = lda_u32(add64(v18, splat64(424u64 as u64)), v2);
			v22 = ne64(v17, cat_w(v20, R([vdupq_n_u32(0); 1])));
			v23 = v22;
			v24 = and_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				v31 = lda_u64(a1, v24);
				v33 = lda_u32(add64(v31, splat64(420u64 as u64)), v24);
				v36 = bsl_r(v24, ne64(v17, cat_w(v33, R([vdupq_n_u32(0); 1]))), v22);
				v29 = v36;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = i8a0190de4c15ab42(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v6, v10, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i659dbfae35648758(cx: Cx, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66025e8fe2a8f239(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v1: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u32;
	v1 = k;
	v12 = fla(cx.fp as u64 + 12800, 24);
	v13 = fla(cx.fp as u64 + 13568, 24);
	ic98096a45308656e(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a4);
	v15 = fla(cx.fp as u64 + 19968, 24);
	cpy(at((cx.fp as u64 + 13568), iota(0), 24), at((cx.fp as u64 + 19968), iota(0), 24), &v1, 24);
	cpy(at((cx.fp as u64 + 12800), iota(0), 24), at((cx.fp as u64 + 13568), iota(0), 24), &v1, 24);
	v18 = fla(cx.fp as u64 + 14336, 48);
	zro(at((cx.fp as u64 + 14336), iota(0), 48), &v1, 48);
	v20 = ld_u32(((cx.fp as u64 + 12800)) as *const u8, iota(0), 24);
	v21 = ie3e943be904fbf9b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a0, a1, v20);
	{ let i = words1(iota(0)); stj_u64(v1, v21, |j| (((cx.fp as u64 + 14336)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 14344, 48);
	v24 = fla(cx.fp as u64 + 12804, 24);
	v25 = ld_u32(((cx.fp as u64 + 12804)) as *const u8, iota(0), 24);
	v26 = i1edfc97f64cb7746(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v25);
	v27 = ld_u32(((cx.fp as u64 + 12800)) as *const u8, iota(0), 24);
	v28 = i1edfc97f64cb7746(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v27);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v26, v28), |j| (((cx.fp as u64 + 14344)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 14352, 48);
	v33 = fla(cx.fp as u64 + 12812, 24);
	v34 = ld_u32(((cx.fp as u64 + 12812)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v34, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14352)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 14360, 48);
	v38 = fla(cx.fp as u64 + 12816, 24);
	v39 = ld_u32(((cx.fp as u64 + 12816)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v39, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14360)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v42 = fla(cx.fp as u64 + 14368, 48);
	v43 = fla(cx.fp as u64 + 12808, 24);
	v44 = ld_u32(((cx.fp as u64 + 12808)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v44, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14368)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 14376, 48);
	v48 = fla(cx.fp as u64 + 12820, 24);
	v49 = ld_u32(((cx.fp as u64 + 12820)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v49, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14376)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = 0u32;
	'l1: loop {
		v55 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v56 = (v55 as u32);
		v58 = ((v53 as u64)).wrapping_mul(8u64);
		v60 = ld_u64(((cx.fp as u64 + 14336).wrapping_add((v58 as u64))) as *const u8, iota(0), 48);
		v61 = v56.wrapping_add(40u32);
		v63 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, splat64(a3 as u64), splat(v61 as u32), a4, v53, v60);
		v64 = any(&v1);
		if v64 {
			v66 = v53.wrapping_add(1u32);
			if v64 {
				if ((v66 < 6u32)) {
					v53 = v66;
					continue 'l1;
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

/// `po_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6621d402ef99d88f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: bool;
	let mut v20: u32;
	let mut v22: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v29: i64;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v42: bool;
	let mut v36: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v88: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v46: R<1>;
	let mut v94: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v83: R<1>;
	let mut v118: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v130: bool;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v160: R<1>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v156: R<1>;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v20 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v26 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v29 = ((-1i64 as i32) as i64);
			v30 = i5dc2eebb001d90f1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, v22, v24, v29, v29);
			(v38, v39, v40, v41) = (v4, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v42 = any(&v38);
					if v42 {
						v49 = clt_r(v39, v30);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							'b18: {
								v54 = i5fe6184c645b6d14(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v50, a0, v22, v24, v29, v29, v39);
								v55 = cne_r(v54, splat(4294967295u32 as u32));
								v56 = v55;
								v57 = and_r(v50, v56);
								v58 = any(&v57);
								if v58 {
									v61 = cat_w(v54, R([vdupq_n_u32(0); 1]));
									v62 = fla(cx.fp as u64 + 10240, 8);
									v63 = i6214bde8b4f0799d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v57, splat64(a0 as u64), splat64(v22 as u64), v61, v62);
									v65 = bsl_r(v57, ceq_r(v63, splat(1u32 as u32)), v55);
									v68 = v65;
									break 'b18;
								} else {
									v68 = v55;
									break 'b18;
								}
							}
							v69 = v68;
							v70 = and_r(v50, v69);
							v71 = fla(cx.fp as u64 + 10240, 8);
							v72 = ld64n((cx.fp as u64 + 10240) as u64);
							v75 = and_r(v68, eq64(v72, a2));
							v76 = and_r(v50, v75);
							v77 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), v40);
							v78 = orr_r(v41, v76);
							v79 = bic_r(v50, v78);
							v80 = any(&v79);
							if v80 {
								v83 = bsl_r(v79, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v79, v83, v77, v78);
								continue 'l3;
							} else {
								(v44, v45) = (v78, v77);
								break 'b11;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b11;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b11;
					}
				}
				v46 = bic_r(v4, v44);
				(v33, v34, v35) = (v46, v44, v45);
				break 'b4;
			}
		} else {
			(v33, v34, v35) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v36 = any(&v33);
		if v36 {
			(v90, v91, v92, v93) = (v33, splat(0u32 as u32), v34, v35);
			'l12: loop {
				'b21: {
					v94 = any(&v90);
					if v94 {
						v102 = clt_r(v91, splat(v26 as u32));
						v103 = and_r(v90, v102);
						v104 = any(&v103);
						if v104 {
							'b27: {
								v111 = eq64(and_r(shrv64(splat64(a3 as u64), and_r(lo::<1, 2>(cat_w(v91, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v112 = and_r(v103, v111);
								v113 = bic_r(v103, v112);
								v114 = bic_r(v113, v92);
								v115 = any(&v114);
								if v115 {
									v118 = i1a44ac13c0ace3af(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v114, a0, a1, v91);
									(v126, v127, v128, v129) = (v114, splat(0u32 as u32), v93, v92);
									'l26: loop {
										v130 = any(&v126);
										if v130 {
											v133 = clt_r(v127, v118);
											v134 = and_r(v126, v133);
											v135 = any(&v134);
											if v135 {
												v138 = fla(cx.fp as u64 + 10240, 8);
												v139 = (words1(v127)[first(&v134)] as u32);
												v140 = i1d78fc713efa0a57(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v134, splat64(a0 as u64), splat64(a1 as u64), v91, v139, v138);
												v141 = ceq_r(v140, splat(1u32 as u32));
												v142 = v141;
												v143 = and_r(v134, v142);
												v144 = ld64n((cx.fp as u64 + 10240) as u64);
												v147 = and_r(v141, eq64(v144, a2));
												v148 = and_r(v134, v147);
												v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v128);
												v150 = orr_r(v129, v148);
												v151 = bic_r(v134, v150);
												v152 = any(&v151);
												if v152 {
													v156 = bsl_r(v151, add_r(v127, splat(1u32 as u32)), v127);
													(v126, v127, v128, v129) = (v151, v156, v149, v150);
													continue 'l26;
												} else {
													(v121, v122) = (v150, v149);
													break 'b27;
												}
											} else {
												(v121, v122) = (v129, v128);
												break 'b27;
											}
										} else {
											(v121, v122) = (v129, v128);
											break 'b27;
										}
									}
								} else {
									(v121, v122) = (v92, v93);
									break 'b27;
								}
							}
							v123 = bic_r(v103, v121);
							v124 = any(&v123);
							if v124 {
								v160 = bsl_r(v123, add_r(v91, splat(1u32 as u32)), v91);
								(v90, v91, v92, v93) = (v123, v160, v121, v122);
								continue 'l12;
							} else {
								(v96, v97) = (v121, v122);
								break 'b21;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b21;
						}
					} else {
						(v96, v97) = (v92, v93);
						break 'b21;
					}
				}
				v98 = bic_r(v33, v96);
				v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v97);
				v88 = v99;
				break 'b13;
			}
		} else {
			v88 = v35;
			break 'b13;
		}
	}
	return v88;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6656c920811aceb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v16: i32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v66: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v95: bool;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v97: R<1>;
	let mut v133: R<1>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v122: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35) = (v4, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v36 = any(&v33);
					if v36 {
						v52 = lda_u32(add64(a1, splat64(56u64 as u64)), v33);
						v54 = clt_r(v34, v52);
						v55 = and_r(v33, v54);
						v56 = any(&v55);
						if v56 {
							v59 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, a1, a2, v34);
							v61 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, 0u64, 0u32, v35, v59);
							v62 = bsl_w(v55, v61, v35);
							if v56 {
								v66 = bsl_r(v55, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35) = (v55, v66, v62);
								continue 'l3;
							} else {
								v38 = v62;
								break 'b9;
							}
						} else {
							v38 = v35;
							break 'b9;
						}
					} else {
						v38 = v35;
						break 'b9;
					}
				}
				v39 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v38, 24301u64);
				v40 = lda_u64(a0, v4);
				v42 = lda_u64(add64(v40, splat64(616u64 as u64)), v4);
				v44 = add64(v40, v42);
				v45 = lda_u64(a0, v4);
				v47 = lda_u32(add64(v45, splat64(632u64 as u64)), v4);
				v49 = and_r((lo::<1, 2>(v39)), v47);
				(v69, v70, v71, v72) = (v4, v49, splat(v16 as u32), v8);
				'l12: loop {
					'b16: {
						v76 = { let a = l64(add64(v44, mul64(cat_w(v70, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v69); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v78 = ceq_r(v76, splat(0u32 as u32));
						v79 = and_r(v69, v78);
						v80 = bsl_r(v79, splat((0i64 as i32) as u32), v71);
						v81 = orr_r(v72, v79);
						v82 = bic_r(v69, v81);
						v83 = any(&v82);
						if v83 {
							(v92, v93, v94) = (v82, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v95 = any(&v92);
									if v95 {
										v103 = lda_u32(add64(a1, splat64(56u64 as u64)), v92);
										v106 = and_r(clt_r(v93, v103), v94);
										v107 = and_r(v92, v106);
										v108 = any(&v107);
										if v108 {
											v111 = lda_u64(a0, v107);
											v113 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, v111, sub_r(v76, splat(1u32 as u32)), v93);
											v114 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, a1, a2, v93);
											v116 = bsl_r(v107, eq64(v113, v114), v94);
											v117 = bic_r(v107, v81);
											v118 = any(&v117);
											if v118 {
												v122 = bsl_r(v117, add_r(v93, splat(1u32 as u32)), v93);
												(v92, v93, v94) = (v117, v122, v116);
												continue 'l15;
											} else {
												v97 = v116;
												break 'b23;
											}
										} else {
											v97 = v94;
											break 'b23;
										}
									} else {
										v97 = v94;
										break 'b23;
									}
								}
								v98 = v97;
								v99 = and_r(v82, v98);
								v100 = any(&v99);
								if v100 {
									v125 = lda_u64(a0, v99);
									v126 = if5e2d9be170ab347(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v99, v125, v70);
									v127 = bsl_r(v99, v126, v80);
									v128 = orr_r(v81, v99);
									(v87, v88) = (v128, v127);
									break 'b16;
								} else {
									(v87, v88) = (v81, v80);
									break 'b16;
								}
							}
						} else {
							(v87, v88) = (v81, v80);
							break 'b16;
						}
					}
					v89 = bic_r(v69, v87);
					v90 = any(&v89);
					if v90 {
						v133 = bsl_r(v89, and_r(add_r(v70, splat(1u32 as u32)), v47), v70);
						if v90 {
							(v69, v70, v71, v72) = (v89, v133, v88, v87);
							continue 'l12;
						} else {
							v31 = v88;
							break 'b4;
						}
					} else {
						v31 = v88;
						break 'b4;
					}
				}
			}
		} else {
			v29 = iaf402dedd3ecf166(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, a2);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66604cb0bad80cfb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla(cx.fp as u64 + 4096, 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 4108, 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 4112, 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 4116, 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla(cx.fp as u64 + 4120, 32);
	v79 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66f6ba145df3a631(cx: Cx) {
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
	i08af0343b403dab0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67153ca33e6cd9ab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v194: R<2>;
	let mut v198: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v223: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v230: bool;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v273: u32;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v263: u32;
	let mut v267: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v305: u32;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v329: R<2>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v374: R<1>;
	let mut v376: u32;
	let mut v380: R<1>;
	v15 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64 + 7936);
	v68 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64 + 45056);
	{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v68 as u64) as *mut u8, 176); }
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v67 as u64) as *mut u8, 176); }
	v73 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v15, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v15, v112);
		v114 = bic_r(v15, v113);
		v115 = any(&v114);
		if v115 {
			v127 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v127);
			v130 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v130);
			v133 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v133);
			v136 = (((v81.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v136);
			v139 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v139);
			v142 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v142);
			v144 = v140.wrapping_add(324u64);
			v145 = (((v144 as u64)) as *const u32).read_unaligned();
			v149 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v145 as u32), v95), splat(3u32 as u32))));
			v152 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v114, v149), 1);
			v154 = cne_r(v152, splat(1610612737u32 as u32));
			v155 = and_r(v114, v154);
			v156 = orr_r(v113, v155);
			v157 = bic_r(v114, v156);
			v158 = any(&v157);
			if v158 {
				'b15: {
					v161 = (((v84 as u64)) as *const u32).read_unaligned();
					v163 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v164 = (((v144 as u64)) as *const u32).read_unaligned();
					v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v95), splat(0u32 as u32))));
					v171 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v157, v168), 1);
					v172 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, splat64(v128 as u64), v171, splat(v161 as u32));
					v173 = ibaf8291a6c1f4d9e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v95, v161);
					v174 = i01cf2ddc27594109(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v95, v161, v163);
					v175 = fla(cx.fp as u64 + 22784, 48);
					v176 = v81.wrapping_add(56u64);
					v177 = (((v176 as u64)) as *const u32).read_unaligned();
					v178 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, v67, v177);
					v180 = (((v81.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v181 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, v67, v180);
					v182 = fla(cx.fp as u64 + 24320, 48);
					v184 = splat(if ((v178 == v178)) { u32::MAX } else { 0 });
					v185 = bic_r(v157, v184);
					v187 = splat(if ((v181 == v181)) { u32::MAX } else { 0 });
					v188 = bic_r(v157, v187);
					v189 = orr_r(v185, v188);
					v190 = any(&v189);
					if v190 {
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, v81, splat64(v178 as u64), splat64(v181 as u64), 5u32, v163, 2u32);
						v194 = fla(cx.fp as u64 + 31232, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 31232), iota(0), 48), &v157, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, v81, v178, v181, 5u32, v163, 2u32);
						v198 = (cx.fp as u64 + 31232);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v198 as u64); 8], &v157, 48);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v157, 48);
					v203 = cne_r(v173, splat(4294967295u32 as u32));
					v204 = and_r(v157, v203);
					v205 = bic_r(v157, v203);
					v206 = any(&v204);
					if v206 {
						'b21: {
							v208 = i972732dd4d8b687d(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v204, splat64(v67 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), v175, splat64(v140 as u64), splat64(v143 as u64), v95, v172, v174, v161, v163);
							v209 = add_r(v172, splat(8u32 as u32));
							v212 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v204, v209), 1);
							v213 = ic154a3e9d5e3bb46(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v204, splat64(v67 as u64), splat64(v137 as u64), splat64(v143 as u64), v208, v212, v173);
							v214 = mul_r(splat(4u32 as u32), v208);
							v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v214, splat(1u32 as u32))));
							v220 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v204, v217), 1);
							v223 = add64(v213, sx64(v220));
							v225 = lt64s(v223, splat64((0i64 as i64) as u64));
							v226 = and_r(v204, v225);
							v227 = any(&v226);
							if v227 {
								v232 = (((v176 as u64)) as *const u32).read_unaligned();
								v233 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v226, v67, v232);
								{ let a = [(v233.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v226); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v236 = v92.wrapping_add(360u64);
								(((v236 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v239 = orr_r(v156, v226);
								v242 = v239;
								break 'b21;
							} else {
								v242 = v156;
								break 'b21;
							}
						}
						v243 = bic_r(v204, v242);
						v244 = any(&v243);
						if v244 {
							v248 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v214, splat(2u32 as u32))));
							v250 = add64(splat64(v143 as u64), cat_w(v248, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v248); stj_u32(v243, (lo::<1, 2>(v213)), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v253 = eq64(v213, splat64((0i64 as i64) as u64));
							v254 = eq64(v223, splat64((0i64 as i64) as u64));
							v255 = and_r(v253, splat(1));
							v258 = ceq_r(v255, and_r(v254, splat(1)));
							v259 = and_r(v243, v258);
							v260 = any(&v259);
							if v260 {
								v263 = (((v144 as u64)) as *const u32).read_unaligned();
								v267 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v263 as u32), v95), splat(3u32 as u32))));
								{ let i = words1(v267); stj_u32(v259, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v140 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b20;
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v230 = any(&v205);
				if v230 {
					'b30: {
						v273 = (((v144 as u64)) as *const u32).read_unaligned();
						v277 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v273 as u32), v95), splat(2u32 as u32))));
						v280 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v205, v277), 1);
						v282 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v280.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v283 = v282;
						v284 = and_r(v205, v283);
						v285 = any(&v284);
						if v285 {
							v288 = i564a118471375f25(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v284, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v95, v161);
							v290 = bsl_r(v284, cne_r(v288, splat(4294967295u32 as u32)), v282);
							v293 = v290;
							break 'b30;
						} else {
							v293 = v282;
							break 'b30;
						}
					}
					v294 = v293;
					v295 = and_r(v205, v294);
					v296 = any(&v295);
					if v296 {
						'b37: {
							v298 = i564a118471375f25(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v295, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v95, v161);
							v299 = and_r(v174, splat(2147483647u32 as u32));
							v300 = i972732dd4d8b687d(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v295, splat64(v67 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), v175, splat64(v140 as u64), splat64(v143 as u64), v95, v172, v299, v161, v163);
							v301 = cne_r(v300, splat(4294967295u32 as u32));
							v303 = add_r(splat(v163.wrapping_mul(8u32) as u32), v299);
							v305 = (((v137.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v308 = add_r(add_r(splat(v305 as u32), mul_r(splat(128u32 as u32), v303)), splat(8u32 as u32));
							v311 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v295, v308), 1);
							v312 = cne_r(v311, splat(0u32 as u32));
							v313 = v312;
							v314 = and_r(v295, v313);
							v315 = fla(cx.fp as u64 + 22816, 48);
							v316 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
							v319 = and_r(v312, cne_r(v316, splat(0u32 as u32)));
							v320 = and_r(v295, v319);
							v321 = any(&v320);
							if v321 {
								'b38: {
									v324 = i972732dd4d8b687d(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v320, splat64(v67 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), v175, splat64(v140 as u64), splat64(v143 as u64), v95, v172, v174, v161, v163);
									v325 = add_r(v172, splat(8u32 as u32));
									v328 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v320, v325), 1);
									v329 = fla(cx.fp as u64 + 28160, 176);
									cpy(at((cx.fp as u64 + 28160), iota(0), 176), [(v67 as u64); 8], &v320, 176);
									v331 = mul_r(splat(8u32 as u32), v298);
									v334 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v331, splat(2u32 as u32))));
									v336 = add64(splat64(v137 as u64), cat_w(v334, R([vdupq_n_u32(0); 1])));
									v337 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v320, v334), 1);
									v338 = i208777c4101dedc7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v320, v329, splat64(v143 as u64), v324, v328, v337);
									v342 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v324), splat(2u32 as u32))));
									v345 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v320, v342), 1);
									v347 = cat_w(sub_r(splat(4294967295u32 as u32), v345), R([vdupq_n_u32(0); 1]));
									v348 = ceq_r(v338, splat(4294967295u32 as u32));
									v349 = v348;
									v350 = bic_r(v320, v349);
									v351 = any(&v350);
									if v351 {
										v360 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v350, v334), 1);
										v363 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v331, splat(1u32 as u32))));
										v366 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v350, v363), 1);
										v368 = iab75c14131cc0640(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v350, v67, v360, v338, sub_r(v366, splat(1u32 as u32)));
										v370 = bsl_r(v350, lt64s(v368, v347), v348);
										v373 = v370;
										break 'b38;
									} else {
										v373 = v348;
										break 'b38;
									}
								}
								v374 = bsl_r(v320, v373, splat(if false { u32::MAX } else { 0 }));
								v354 = v374;
								break 'b37;
							} else {
								v354 = splat(if false { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v356 = orr_r(v301, v354);
						v357 = and_r(v295, v356);
						v358 = any(&v357);
						if v358 {
							v376 = (((v144 as u64)) as *const u32).read_unaligned();
							v380 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v376 as u32), v95), splat(3u32 as u32))));
							{ let i = words1(v380); stj_u32(v357, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v140 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `merge_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i676542a9e5ce3a52(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v263: R<2>;
	let mut v264: u64;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v278: R<2>;
	let mut v282: R<2>;
	let mut v275: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: R<2>;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v320: R<2>;
	let mut v321: u64;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: R<2>;
	let mut v335: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 144896);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 216);
				v112 = fla(cx.fp as u64 + 26880, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 147968, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 147968), iota(0), 216), &v99, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v99, 216);
				v117 = fla(cx.fp as u64 + 33792, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20180, 216);
				v122 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v123 = fla(cx.fp as u64 + 35840, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 131072, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 131072, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38144, 104);
				v143 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 128000, 64);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 41472, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 154112, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 154112, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v171 = fla(cx.fp as u64 + 38168, 104);
				v172 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v173 = fla(cx.fp as u64 + 38172, 104);
				v174 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v176 = lda_u32(add64(v170, splat64(36u64 as u64)), v99);
				v178 = cne_r(v176, splat(0u32 as u32));
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, v172, v174);
				v181 = fla(cx.fp as u64 + 20152, 216);
				v182 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
				v183 = ia6639d595628d838(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v182);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v185 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v187 = lda_u32(add64(v185, splat64(4u64 as u64)), v99);
				v190 = clt_r(v80, mul_r(v183, v187));
				v191 = and_r(v99, v190);
				v192 = any(&v191);
				if v192 {
					'b22: {
						v194 = fla(cx.fp as u64 + 45056, 480);
						v195 = (l64(v111)[first(&v191)] as u64);
						v197 = eq64(v111, splat64(v195 as u64));
						v198 = bic_r(v191, v197);
						v200 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v201 = bic_r(v191, v200);
						v202 = orr_r(v198, v201);
						v203 = any(&v202);
						if v203 {
							ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v111, splat64(v140 as u64));
							v216 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v191, 480);
							break 'b22;
						} else {
							ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v195, v140);
							v220 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v191, 480);
							break 'b22;
						}
					}
					i351b9bfe48293279(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v111, splat64(v140 as u64), v194, v80);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v207 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v209 = lda_u32(add64(v207, splat64(0u64 as u64)), v99);
				v211 = clt_r(v80, v209);
				v212 = and_r(v99, v211);
				v213 = any(&v212);
				if v213 {
					ib668906df8d1f269(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v212, v111, v117, splat64(v140 as u64), v80);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v228 = fla(cx.fp as u64 + 60416, 216);
				v229 = any(&v157);
				if v229 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v232 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b28;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v236 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b28;
				}
			}
			'b31: {
				v239 = ld_u32(((cx.fp as u64 + 60416)) as *const u8, iota(0), 216);
				v240 = fla(cx.fp as u64 + 67328, 216);
				if v229 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v243 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b31;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v247 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b31;
				}
			}
			'b36: {
				v251 = ld_u32(((cx.fp as u64 + 67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v252 = add_r(v239, v251);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v254 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v256 = lda_u32(add64(v254, splat64(4u64 as u64)), v99);
				v259 = clt_r(v80, mul_r(v252, v256));
				v260 = and_r(v99, v259);
				v261 = any(&v260);
				if v261 {
					'b37: {
						v263 = fla(cx.fp as u64 + 74240, 480);
						v264 = (l64(v111)[first(&v260)] as u64);
						v266 = eq64(v111, splat64(v264 as u64));
						v267 = bic_r(v260, v266);
						v269 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v270 = bic_r(v260, v269);
						v271 = orr_r(v267, v270);
						v272 = any(&v271);
						if v272 {
							ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, v111, splat64(v140 as u64));
							v278 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v260, 480);
							break 'b37;
						} else {
							ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, v264, v140);
							v282 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v260, 480);
							break 'b37;
						}
					}
					ic4981470be49680c(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, splat64(v140 as u64), v141, v263, v180, v80);
					break 'b36;
				} else {
					break 'b36;
				}
			}
			'b40: {
				v275 = fla(cx.fp as u64 + 89600, 216);
				if v229 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v288 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b40;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v292 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b40;
				}
			}
			'b43: {
				v295 = ld_u32(((cx.fp as u64 + 89600)) as *const u8, iota(0), 216);
				v296 = fla(cx.fp as u64 + 96512, 480);
				v298 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v299 = bic_r(v99, v298);
				v300 = orr_r(v157, v299);
				v301 = any(&v300);
				if v301 {
					ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111, splat64(v140 as u64));
					v304 = fla(cx.fp as u64 + 165376, 480);
					cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v99, 480);
					break 'b43;
				} else {
					ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154, v140);
					v308 = fla(cx.fp as u64 + 165376, 480);
					cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v99, 480);
					break 'b43;
				}
			}
			v312 = ld_u32(((cx.fp as u64 + 96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v316 = clt_r(v80, mul_r(v295, add_r(v312, splat(1u32 as u32))));
			v317 = and_r(v99, v316);
			v318 = any(&v317);
			if v318 {
				'b48: {
					v320 = fla(cx.fp as u64 + 111872, 480);
					v321 = (l64(v111)[first(&v317)] as u64);
					v323 = eq64(v111, splat64(v321 as u64));
					v324 = bic_r(v317, v323);
					v325 = bic_r(v317, v298);
					v326 = orr_r(v324, v325);
					v327 = any(&v326);
					if v327 {
						ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, v111, splat64(v140 as u64));
						v331 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v317, 480);
						break 'b48;
					} else {
						ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, v321, v140);
						v335 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v317, 480);
						break 'b48;
					}
				}
				ide91fa6a091299ed(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, splat64(v140 as u64), v141, v320, v180, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `semi_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67ab9a4bde5139f5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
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
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a1)[first(&v2)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v2)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = ic284bb4d573c635b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
			v28 = v27;
			v29 = and_r(v2, v28);
			v30 = bic_r(v2, v29);
			v31 = any(&v30);
			if v31 {
				v37 = ic284bb4d573c635b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, a2, false, a3, a4);
				v38 = v37;
				v39 = bic_r(v30, v38);
				v41 = bsl_r(v30, bsl_r(v39, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
				v35 = v41;
				break 'b5;
			} else {
				v35 = splat((1i64 as i32) as u32);
				break 'b5;
			}
		} else {
			v33 = i6c15ca34261ef5a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, v15, a2, a3, v20);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `po_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67c9eea966aa4722(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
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
	let mut v27: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v0)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i2075be578262df09(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a1, a2);
			sta_u32(a4, v0, splat(1u32 as u32));
			(v34, v35, v36) = (v0, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, v27);
					v42 = and_r(v39, clt_r(v35, splat(16u32 as u32)));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						'b13: {
							v47 = fla(cx.fp as u64 + 10496, 8);
							v48 = (words1(v35)[first(&v43)] as u32);
							v49 = i1d78fc713efa0a57(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v43, a0, a1, a2, v48, v47);
							v50 = ceq_r(v49, splat(4u32 as u32));
							v53 = orr_r(v50, ceq_r(v49, splat(5u32 as u32)));
							v54 = and_r(v43, v53);
							v55 = bic_r(v43, v53);
							v56 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v35.0[r], vdupq_n_u32(31))))));
							v58 = bsl_r(v54, orr_r(v36, v56), v36);
							v59 = any(&v55);
							if v59 {
								'b14: {
									v62 = ceq_r(v49, splat(1u32 as u32));
									v63 = v62;
									v64 = and_r(v55, v63);
									v65 = any(&v64);
									if v65 {
										v70 = ld64n((cx.fp as u64 + 10496) as u64);
										v71 = i4f4adf8a3dc864a3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v70, a3);
										v72 = bsl_r(v64, v71, v62);
										v75 = v72;
										break 'b14;
									} else {
										v75 = v62;
										break 'b14;
									}
								}
								v76 = v75;
								v77 = and_r(v55, v76);
								v78 = bic_r(v55, v76);
								v80 = bsl_r(v77, orr_r(v58, v56), v58);
								v81 = any(&v78);
								if v81 {
									v83 = and_r(v78, v63);
									v84 = any(&v83);
									if v84 {
										sta_u32(a4, v83, splat(0u32 as u32));
										v68 = v80;
										break 'b13;
									} else {
										v68 = v80;
										break 'b13;
									}
								} else {
									v68 = v80;
									break 'b13;
								}
							} else {
								v68 = v58;
								break 'b13;
							}
						}
						if v44 {
							v91 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v91, v68);
							continue 'l3;
						} else {
							v32 = v68;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i21a1ead6027a9a8c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, a3, v20);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67d22996f972bcfb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v78: R<1>;
	'b5: {
		v7 = k;
		v11 = 0u32;
		v15 = (l64(a0)[first(&v7)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v7, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u32(add64(a0, splat64(12u64 as u64)), v7);
				v24 = lda_u32(add64(a0, splat64(16u64 as u64)), v7);
				v26 = cge_r(a1, v24);
				v27 = and_r(v7, v26);
				v28 = bic_r(v7, v26);
				v29 = any(&v27);
				if v29 {
					v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v27);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat(v11 as u32);
					break 'b6;
				}
			}
			v40 = any(&v28);
			if v40 {
				v42 = ia6690c83fb5c0cc6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v28, a0);
				v43 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v44 = cat_w(v22, R([vdupq_n_u32(0); 1]));
				v45 = mul64(v43, v44);
				v47 = ceq_r(v22, splat(0u32 as u32));
				v48 = bic_r(v28, v47);
				v50 = cge_r(v22, splat(64u32 as u32));
				v51 = bic_r(v48, v50);
				v52 = (!0u64);
				v56 = bsl_w(v48, bsl_w(v51, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v44), splat(63))), splat64(1u64 as u64)), splat64(v52 as u64)), splat64(0u64 as u64));
				v58 = lo::<1, 2>(shr64(v45, (6u64 as u32) % 64));
				v60 = lo::<1, 2>(and_r(v45, splat64(63u64 as u64)));
				v61 = mul_r(splat(8u32 as u32), v58);
				v64 = lda_u64(add64(v42, cat_w(v61, R([vdupq_n_u32(0); 1]))), v28);
				v68 = lda_u64(add64(v42, cat_w(add_r(v61, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v28);
				v70 = shrv64(v64, and_r(lo::<1, 2>(cat_w(v60, R([vdupq_n_u32(0); 1]))), splat(63)));
				v71 = shl64(v68, (1u64 as u32) % 64);
				v78 = bsl_r(v28, (lo::<1, 2>(and_r(orr_r(v70, shlv64(v71, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v60), R([vdupq_n_u32(0); 1]))), splat(63)))), v56))), v39);
				v33 = v78;
				break 'b5;
			} else {
				v33 = v39;
				break 'b5;
			}
		} else {
			v31 = i732ac21c2b300791(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v15, a1);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i684b6d11ff6f99e0(cx: Cx) {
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
	i17c5712aaf106bb8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6888f44a272a16e2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = i97667266ee40fc80(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, splat(v26 as u32), splat(a2 as u32));
			v33 = v27;
			break 'b3;
		} else {
			v30 = i4f2823da95cfe187(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, splat(v19.wrapping_add(40u32) as u32), splat(a1 as u32), splat(a2 as u32));
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68a5c39799cb000c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v69: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v71: u32;
	let mut v76: R<1>;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v92: u32;
	let mut v112: R<1>;
	let mut v119: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla(cx.fp as u64 + 8192, 368);
	v25 = fla(cx.fp as u64 + 19968, 368);
	i21044f4f82631d4c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla(cx.fp as u64 + 63488, 368);
	cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v2, 368);
	cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v2, 368);
	v30 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
	(v32, v33, v34) = (v2, v30, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v35 = any(&v32);
			if v35 {
				v40 = cne_r(v33, splat(4294967295u32 as u32));
				v41 = and_r(v32, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = if64bc9b1407db3af(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = if64bc9b1407db3af(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
							v52 = bsl_r(v47, v51, v45);
							v55 = v52;
							break 'b9;
						} else {
							v55 = v45;
							break 'b9;
						}
					}
					'b14: {
						v57 = ceq_r(v55, R([vdupq_n_u32(0); 1]));
						v58 = and_r(v41, v57);
						v59 = bic_r(v41, v58);
						v60 = any(&v59);
						if v60 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v60 {
											if ((0u32 < a3)) {
												v71 = 0u32;
												'l25: loop {
													v72 = add_r(splat(a7 as u32), v34);
													v73 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a0, v22, v33, v71);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, splat64(a6 as u64), v72, splat(v71 as u32), v73);
													if v60 {
														v92 = v71.wrapping_add(1u32);
														if v60 {
															if ((v92 < a3)) {
																v71 = v92;
																continue 'l25;
															} else {
																break 'b22;
															}
														} else {
															break 'b22;
														}
													} else {
														break 'b22;
													}
												}
											} else {
												break 'b22;
											}
										} else {
											break 'b22;
										}
									}
									v76 = add_r(splat(a7 as u32), v34);
									v78 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v79 = mul_r(splat(4u32 as u32), v76);
									{ let i = words1(v79); stj_u32(v59, a5, |j| ((0u64.wrapping_add((v78 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i6f53a26b360f1502(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, splat64(a6 as u64), v76, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v69 = (a8 != 0u64);
								if v69 {
									v102 = bsl_r(v59, ceq_r(a5, splat(a10 as u32)), splat(if v69 { u32::MAX } else { 0 }));
									v105 = v102;
									break 'b26;
								} else {
									v105 = splat(if v69 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v106 = v105;
								v107 = and_r(v59, v106);
								v108 = any(&v107);
								if v108 {
									v112 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v34)));
									{ let i = words1(v112); stj_u64(v107, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v119 = bsl_r(v59, add_r(v34, splat(1u32 as u32)), v34);
							v65 = v119;
							break 'b14;
						} else {
							v65 = v34;
							break 'b14;
						}
					}
					if v42 {
						v121 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
						v122 = bsl_r(v41, v121, v33);
						(v32, v33, v34) = (v41, v122, v65);
						continue 'l1;
					} else {
						v37 = v65;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

