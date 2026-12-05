//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id08741965857761f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v74: R<1>;
	let mut v154: R<1>;
	let mut v196: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v162: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v94: R<1>;
	let mut v157: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v100: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v175: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v106: bool;
	let mut v102: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v231: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v239: bool;
	let mut v311: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: u64;
	let mut v112: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v233: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v139: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v256: R<1>;
	let mut v328: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v262: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v383: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v334: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v268: bool;
	let mut v264: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v385: u32;
	let mut v390: R<1>;
	let mut v392: u64;
	let mut v393: R<1>;
	let mut v340: bool;
	let mut v336: R<1>;
	let mut v377: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: u64;
	let mut v274: R<1>;
	let mut v406: u32;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: u64;
	let mut v346: R<1>;
	let mut v301: R<1>;
	let mut v373: R<1>;
	'b5: {
		v2 = k;
		v18 = a2.wrapping_add(600u64);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v20 = mul_r(splat(4u32 as u32), a3);
		v21 = cat_w(v20, R([vdupq_n_u32(0); 1]));
		v25 = ld_u32((0u64.wrapping_add((v19 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v20), 1);
		v27 = ceq_r(v25, splat((0i64 as i32) as u32));
		v28 = and_r(v2, v27);
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = (((v18 as u64)) as *const u64).read_unaligned();
				v36 = ld_u32((0u64.wrapping_add((v32 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v29, v20), 1);
				v38 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v40 {
									v60 = fla((cx.fp as u64).wrapping_add(7680), 368);
									v61 = fla((cx.fp as u64).wrapping_add(19456), 368);
									if1a031e101428496(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, a0, a1, a2, a3, a5);
									v63 = fla((cx.fp as u64).wrapping_add(62976), 368);
									cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(62976), &v39, 368);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(19456), &v39, 368);
									v66 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, v60);
									(v69, v70, v71) = (v39, v66, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v72 = any(&v69);
											if v72 {
												v80 = cne_r(v70, splat(4294967295u32 as u32));
												v81 = and_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b45: {
														v85 = ia523468331e4d1e1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v81, a0, a1, v70, a2, a3, a5);
														v86 = v85;
														v87 = and_r(v81, v86);
														v88 = any(&v87);
														if v88 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v104, v105) = (v87, splat(0u32 as u32));
																	'l52: loop {
																		'b68: {
																			v106 = any(&v104);
																			if v106 {
																				v121 = clt_r(v105, splat(a4 as u32));
																				v122 = and_r(v104, v121);
																				v123 = any(&v122);
																				if v123 {
																					v126 = add_r(a7, v71);
																					v127 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, a1, v70);
																					v128 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, v127);
																					v130 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v122, 80);
																					v132 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, v128, v70, v105);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v122, a6, v126, v105, v132);
																					v134 = bic_r(v122, v28);
																					v135 = any(&v134);
																					if v135 {
																						v139 = bsl_r(v134, add_r(v105, splat(1u32 as u32)), v105);
																						(v104, v105) = (v134, v139);
																						continue 'l52;
																					} else {
																						break 'b68;
																					}
																				} else {
																					break 'b68;
																				}
																			} else {
																				break 'b68;
																			}
																		}
																		v108 = bic_r(v87, v28);
																		v109 = add_r(a7, v71);
																		v111 = (((base_on(&v108, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v112 = mul_r(splat(4u32 as u32), v109);
																		{ let i = words1(v112); stj_u32(v108, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v111 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i7af854df0a2cdeef(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v108, a6, v109, (-1i64 as i32));
																		v100 = v108;
																		break 'b53;
																	}
																} else {
																	v100 = v87;
																	break 'b53;
																}
															}
															v102 = bsl_r(v100, add_r(v71, splat(1u32 as u32)), v71);
															v94 = v102;
															break 'b45;
														} else {
															v94 = v71;
															break 'b45;
														}
													}
													v95 = bic_r(v81, v28);
													v96 = any(&v95);
													if v96 {
														v142 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v95, v60);
														v143 = bsl_r(v95, v142, v70);
														(v69, v70, v71) = (v95, v143, v94);
														continue 'l18;
													} else {
														v74 = v94;
														break 'b31;
													}
												} else {
													v74 = v71;
													break 'b31;
												}
											} else {
												v74 = v71;
												break 'b31;
											}
										}
										v75 = bic_r(v39, v28);
										v76 = bsl_r(v75, v74, splat(0u32 as u32));
										v77 = orr_r(v28, v75);
										(v48, v49) = (v77, v76);
										break 'b8;
									}
								} else {
									(v48, v49) = (v28, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v53 = orr_r(v28, v39);
					(v48, v49) = (v53, splat(0u32 as u32));
					break 'b8;
				} else {
					(v48, v49) = (v28, splat(0u32 as u32));
					break 'b8;
				}
			}
			v50 = bic_r(v29, v48);
			v51 = any(&v50);
			if v51 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v51 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a2, a3, v156);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a6, a7, v156, v157);
											if v51 {
												v175 = v156.wrapping_add(1u32);
												if v51 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v162 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v162); stj_u32(v50, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v161 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i7af854df0a2cdeef(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v50, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v50, splat(1u32 as u32), v49);
					v43 = v154;
					break 'b5;
				} else {
					if v51 {
						v183 = fla((cx.fp as u64).wrapping_add(7424), 368);
						v184 = fla((cx.fp as u64).wrapping_add(19200), 368);
						if1a031e101428496(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a0, a1, a2, a3, a5);
						v186 = fla((cx.fp as u64).wrapping_add(62976), 368);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(62976), &v50, 368);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19200), &v50, 368);
						v189 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, v183);
						(v192, v193, v194, v195) = (v50, v189, v49, v48);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = ia523468331e4d1e1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v214, v183);
											v219 = bsl_r(v214, v218, v193);
											(v192, v193, v194, v195) = (v214, v219, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v50, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v225 = fla((cx.fp as u64).wrapping_add(31232), 368);
										if1a031e101428496(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(31232), &v200, 368);
										v229 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, v183);
										(v236, v237, v238) = (v200, v229, splat(0u32 as u32));
										'l64: loop {
											v239 = any(&v236);
											if v239 {
												v242 = cne_r(v237, splat(4294967295u32 as u32));
												v243 = and_r(v236, v242);
												v244 = any(&v243);
												if v244 {
													'b88: {
														v247 = ia523468331e4d1e1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v243, a0, a1, v237, a2, a3, a5);
														v248 = v247;
														v249 = and_r(v243, v248);
														v250 = any(&v249);
														if v250 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v266, v267) = (v249, splat(0u32 as u32));
																	'l95: loop {
																		'b113: {
																			v268 = any(&v266);
																			if v268 {
																				v283 = clt_r(v267, splat(a4 as u32));
																				v284 = and_r(v266, v283);
																				v285 = any(&v284);
																				if v285 {
																					v288 = add_r(a7, v238);
																					v289 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, a1, v237);
																					v290 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, v289);
																					v292 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v284, 80);
																					v294 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, v290, v237, v267);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v284, a6, v288, v267, v294);
																					v296 = bic_r(v284, v198);
																					v297 = any(&v296);
																					if v297 {
																						v301 = bsl_r(v296, add_r(v267, splat(1u32 as u32)), v267);
																						(v266, v267) = (v296, v301);
																						continue 'l95;
																					} else {
																						break 'b113;
																					}
																				} else {
																					break 'b113;
																				}
																			} else {
																				break 'b113;
																			}
																		}
																		v270 = bic_r(v249, v198);
																		v271 = add_r(a7, v238);
																		v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v274 = mul_r(splat(4u32 as u32), v271);
																		{ let i = words1(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i7af854df0a2cdeef(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v270, a6, v271, (-1i64 as i32));
																		v262 = v270;
																		break 'b96;
																	}
																} else {
																	v262 = v249;
																	break 'b96;
																}
															}
															v264 = bsl_r(v262, add_r(v238, splat(1u32 as u32)), v238);
															v256 = v264;
															break 'b88;
														} else {
															v256 = v238;
															break 'b88;
														}
													}
													v257 = bic_r(v243, v198);
													v258 = any(&v257);
													if v258 {
														v304 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v257, v183);
														v305 = bsl_r(v257, v304, v237);
														(v236, v237, v238) = (v257, v305, v256);
														continue 'l64;
													} else {
														v233 = v256;
														break 'b77;
													}
												} else {
													v233 = v238;
													break 'b77;
												}
											} else {
												v233 = v238;
												break 'b77;
											}
										}
									} else {
										v231 = i721ac3fb850bcf6c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1);
										(v308, v309, v310) = (v200, splat(0u32 as u32), splat(0u32 as u32));
										'l65: loop {
											v311 = any(&v308);
											if v311 {
												v314 = clt_r(v309, v231);
												v315 = and_r(v308, v314);
												v316 = any(&v315);
												if v316 {
													'b94: {
														v319 = i4b187975a93b44d3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v315, a0, a1, v309);
														v320 = v319;
														v321 = and_r(v315, v320);
														v322 = any(&v321);
														if v322 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v338, v339) = (v321, splat(0u32 as u32));
																	'l102: loop {
																		'b118: {
																			v340 = any(&v338);
																			if v340 {
																				v355 = clt_r(v339, splat(a4 as u32));
																				v356 = and_r(v338, v355);
																				v357 = any(&v356);
																				if v357 {
																					v360 = add_r(a7, v310);
																					v361 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, a1, v309);
																					v362 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, v361);
																					v364 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v356, 80);
																					v366 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, v362, v309, v339);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v356, a6, v360, v339, v366);
																					v368 = bic_r(v356, v198);
																					v369 = any(&v368);
																					if v369 {
																						v373 = bsl_r(v368, add_r(v339, splat(1u32 as u32)), v339);
																						(v338, v339) = (v368, v373);
																						continue 'l102;
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			} else {
																				break 'b118;
																			}
																		}
																		v342 = bic_r(v321, v198);
																		v343 = add_r(a7, v310);
																		v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v346 = mul_r(splat(4u32 as u32), v343);
																		{ let i = words1(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i7af854df0a2cdeef(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v342, a6, v343, (-1i64 as i32));
																		v334 = v342;
																		break 'b103;
																	}
																} else {
																	v334 = v321;
																	break 'b103;
																}
															}
															v336 = bsl_r(v334, add_r(v310, splat(1u32 as u32)), v310);
															v328 = v336;
															break 'b94;
														} else {
															v328 = v310;
															break 'b94;
														}
													}
													v329 = bic_r(v315, v198);
													v330 = any(&v329);
													if v330 {
														v377 = bsl_r(v329, add_r(v309, splat(1u32 as u32)), v309);
														(v308, v309, v310) = (v329, v377, v328);
														continue 'l65;
													} else {
														v233 = v328;
														break 'b77;
													}
												} else {
													v233 = v310;
													break 'b77;
												}
											} else {
												v233 = v310;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v201 {
												if ((0u32 < a4)) {
													v385 = 0u32;
													'l108: loop {
														v386 = add_r(a7, v233);
														v387 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a2, a3, v385);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a6, v386, v385, v387);
														if v201 {
															v406 = v385.wrapping_add(1u32);
															if v201 {
																if ((v406 < a4)) {
																	v385 = v406;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v390 = add_r(a7, v233);
										v392 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v393 = mul_r(splat(4u32 as u32), v390);
										{ let i = words1(v393); stj_u32(v200, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v392 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i7af854df0a2cdeef(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v200, a6, v390, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v383 = bsl_r(v200, add_r(v233, splat(1u32 as u32)), v199);
								v43 = v383;
								break 'b5;
							} else {
								v43 = v199;
								break 'b5;
							}
						}
					} else {
						v43 = v49;
						break 'b5;
					}
				}
			} else {
				v43 = v49;
				break 'b5;
			}
		} else {
			v43 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v43;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0c6807853020fe7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v43: R<1>;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v14.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32 == 0u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v36 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v21, a4);
			v40 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = i73dc7f157f8ff9a4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, splat(v40 as u32));
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `ukl_tg_exclusive_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id12495709d1a9783(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v44: u32;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v94: u32;
	let mut v96: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	(v14, v15) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v16 = { let v = words1(v14); let l = words1(splat(v15 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
			v17 = iota(cx.lid0 % 32);
			v19 = cge_r(v17, splat(v15 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, v14, v16);
			v22 = cge_r(v10, splat(v15 as u32));
			v25 = and_r(v22, cgt_r(v21, v14));
			v26 = and_r(v1, v25);
			v27 = bsl_r(v26, v21, v14);
			v28 = any(&v1);
			if v28 {
				v44 = v15.wrapping_shl(1u32 as u32);
				if v28 {
					if ((v44 < 8u32)) {
						(v14, v15) = (v27, v44);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v30 = { let v = words1(v27); let l = words1(splat(1u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
			v32 = cge_r(v17, splat(1u32 as u32));
			v33 = bic_r(v1, v32);
			v34 = bsl_r(v33, v27, v30);
			v36 = ceq_r(v10, splat(0u32 as u32));
			v37 = and_r(v1, v36);
			v38 = bsl_r(v37, splat(0u32 as u32), v34);
			v40 = ceq_r(v10, splat(7u32 as u32));
			v41 = and_r(v1, v40);
			v42 = any(&v41);
			if v42 {
				{ let i = words1(v11); stj_u32(v41, v27, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v12)) {
				(v61, v62, v63) = (0u32, splat(0u32 as u32), 0u32);
				'l14: loop {
					'b18: {
						v67 = (((a3.wrapping_add((((v61 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v68 = clt_r(splat(v61 as u32), v11);
						v71 = and_r(v68, cgt_r(splat(v67 as u32), v62));
						v72 = and_r(v1, v71);
						v73 = bsl_r(v72, splat(v67 as u32), v62);
						if ((v67 > v63)) {
							v94 = v67;
							break 'b18;
						} else {
							v94 = v63;
							break 'b18;
						}
					}
					if v28 {
						v96 = v61.wrapping_add(1u32);
						if v28 {
							if ((v96 < v12)) {
								(v61, v62, v63) = (v96, v73, v94);
								continue 'l14;
							} else {
								(v76, v77) = (v73, v94);
								break 'b15;
							}
						} else {
							(v76, v77) = (v73, v94);
							break 'b15;
						}
					} else {
						(v76, v77) = (v73, v94);
						break 'b15;
					}
				}
			} else {
				(v76, v77) = (splat(0u32 as u32), 0u32);
				break 'b15;
			}
		}
		v79 = fla((cx.fp as u64).wrapping_add(2816), 8);
		v81 = cgt_r(v76, v38);
		v82 = bic_r(v1, v81);
		{ let i = words1(iota(0)); stj_u32(v1, bsl_r(v82, v38, v76), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v85 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v77 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v87 = fla((cx.fp as u64).wrapping_add(3584), 8);
		cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
		return ;
	}
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1480554357942be(cx: Cx) {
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
	i199400497597f4fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id18633e4d1c85f66(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	id452d5e211eea4f8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id19b182df502cc20(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: u64;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = (cx.fp as u64).wrapping_add(12544);
		v16 = (cx.fp as u64).wrapping_add(24064);
		ib7a0613eb14068d4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
		v18 = (cx.fp as u64).wrapping_add(61440);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 248);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 248);
		v21 = v15.wrapping_add(248u64);
		core::ptr::copy((a3 as u64) as *const u8, (v21 as u64) as *mut u8, 104);
		v23 = (cx.fp as u64).wrapping_add(12896);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64).wrapping_add(32256);
	core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 360);
	return ;
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1f3f369b7181dc4(cx: Cx) {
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
	i5b566b724bbc1c05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id229065100d4b219(cx: Cx) {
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
	i6a175f133ac4945e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id24389e0416aeb0f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v25: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u64;
	let mut v188: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v198: R<1>;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v239: u64;
	let mut v240: bool;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v232: R<1>;
	let mut v252: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v256: bool;
	let mut v260: u32;
	let mut v261: bool;
	let mut v264: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v271: R<1>;
	let mut v279: bool;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v293: R<1>;
	let mut v295: u32;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v785: u32;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v343: bool;
	let mut v795: bool;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v335: R<1>;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v345: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v797: R<1>;
	let mut v961: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: bool;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v963: R<1>;
	let mut v377: u32;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v825: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v854: u32;
	let mut v855: u64;
	let mut v856: u32;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<2>;
	let mut v864: R<2>;
	let mut v971: u32;
	let mut v972: u32;
	let mut v973: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v416: bool;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v870: bool;
	let mut v981: R<1>;
	let mut v977: R<1>;
	let mut v979: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v836: u32;
	let mut v837: u32;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v948: u32;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1014: u32;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v426: u32;
	let mut v427: u32;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v989: u32;
	let mut v993: R<1>;
	let mut v995: R<2>;
	let mut v999: R<1>;
	let mut v1002: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v409: R<1>;
	let mut v445: bool;
	let mut v847: R<1>;
	let mut v885: R<1>;
	let mut v889: R<1>;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v898: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1024: bool;
	let mut v1142: u64;
	let mut v1143: u64;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v1007: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: bool;
	let mut v1026: R<1>;
	let mut v457: u32;
	let mut v458: u32;
	let mut v460: u32;
	let mut v465: u32;
	let mut v469: u32;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v449: bool;
	let mut v903: u32;
	let mut v904: u32;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v1040: u32;
	let mut v1041: u32;
	let mut v1042: bool;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: bool;
	let mut v476: bool;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v1045: R<1>;
	let mut v1047: R<1>;
	let mut v1050: R<1>;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1068: u32;
	let mut v1069: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<2>;
	let mut v1076: R<2>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v564: R<1>;
	let mut v565: u64;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v919: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v929: R<1>;
	let mut v930: R<2>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: bool;
	let mut v1082: bool;
	let mut v489: u32;
	let mut v490: u32;
	let mut v491: u32;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v934: u32;
	let mut v935: u32;
	let mut v937: R<1>;
	let mut v938: u32;
	let mut v941: R<2>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v1059: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: bool;
	let mut v1134: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v496: bool;
	let mut v554: R<1>;
	let mut v576: u64;
	let mut v577: bool;
	let mut v945: R<1>;
	let mut v1090: u32;
	let mut v1091: u32;
	let mut v1092: bool;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v581: R<1>;
	let mut v1099: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v550: R<1>;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: bool;
	let mut v520: u32;
	let mut v523: u32;
	let mut v590: bool;
	let mut v1107: u32;
	let mut v1111: R<1>;
	let mut v1113: R<2>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1122: R<2>;
	let mut v1125: R<1>;
	let mut v1126: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v1127: R<1>;
	let mut v1128: bool;
	let mut v527: bool;
	let mut v605: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v1131: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v614: R<1>;
	let mut v621: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v535: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v630: u32;
	let mut v631: u32;
	let mut v633: u32;
	let mut v638: u32;
	let mut v642: u32;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v662: u32;
	let mut v663: u32;
	let mut v664: u32;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v669: bool;
	let mut v776: R<1>;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v772: R<1>;
	let mut v679: u32;
	let mut v680: u32;
	let mut v682: R<1>;
	let mut v687: u32;
	let mut v688: u64;
	let mut v690: u32;
	let mut v695: u32;
	let mut v698: u32;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v709: R<1>;
	let mut v711: R<2>;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v722: R<1>;
	let mut v724: R<2>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v759: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v768: R<1>;
	v25 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v25, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v25, v131);
		v133 = bic_r(v25, v132);
		v134 = any(&v133);
		if v134 {
			v146 = cne_r(v114, splat(0u32 as u32));
			v147 = and_r(v133, v146);
			v148 = orr_r(v132, v147);
			v149 = bic_r(v133, v148);
			v150 = any(&v149);
			if v150 {
				v154 = (((v100.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v154);
				v157 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v157);
				v160 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v161 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v160);
				v163 = (((v100.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v164 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v163);
				v166 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v166);
				v169 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v169);
				v171 = (((v103 as u64)) as *const u32).read_unaligned();
				v173 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v176 = (cx.fp as u64).wrapping_add(22528);
				v177 = v100.wrapping_add(56u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v178);
				v180 = v100.wrapping_add(60u64);
				v181 = (((v180 as u64)) as *const u32).read_unaligned();
				v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v181);
				v184 = (((v100.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v184);
				v186 = (cx.fp as u64).wrapping_add(24320);
				iadbe811e8bd759e5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v100, v179, v182, 5u32, v173, 2u32, v185);
				v188 = (cx.fp as u64).wrapping_add(35840);
				core::ptr::copy((v188 as u64) as *const u8, (v186 as u64) as *mut u8, 56);
				core::ptr::copy((v186 as u64) as *const u8, (v176 as u64) as *mut u8, 56);
				(v193, v194, v195) = (v149, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v196 = any(&v193);
						if v196 {
							v209 = clt_r(v194, splat(v175 as u32));
							v210 = and_r(v193, v209);
							v211 = any(&v210);
							if v211 {
								'b23: {
									v214 = (words1(v194)[first(&v210) & 7] as u32);
									v215 = i7d20300b48de8892(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v210, v155, v164, v167, v214, v171, v173);
									v216 = (v215 != 4294967295u32);
									if v216 {
										v219 = i08148e772f5b0a1c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v210, v155, v164, v167, v214, v171);
										v220 = bsl_r(v210, v219, splat(if v216 { u32::MAX } else { 0 }));
										v223 = v220;
										break 'b23;
									} else {
										v223 = splat(if v216 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v224 = v223;
								v225 = and_r(v210, v224);
								v227 = bsl_r(v225, add_r(v195, splat(1u32 as u32)), v195);
								v228 = bic_r(v210, v148);
								v229 = any(&v228);
								if v229 {
									v232 = bsl_r(v228, add_r(v194, splat(1u32 as u32)), v194);
									(v193, v194, v195) = (v228, v232, v227);
									continue 'l13;
								} else {
									v198 = v227;
									break 'b18;
								}
							} else {
								v198 = v195;
								break 'b18;
							}
						} else {
							v198 = v195;
							break 'b18;
						}
					}
					'b24: {
						v199 = (((v177 as u64)) as *const u32).read_unaligned();
						v200 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v149, v86, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = cgt_r(v198, splat(0u32 as u32));
						v204 = v203;
						v205 = and_r(v149, v204);
						v206 = any(&v205);
						if v206 {
							v239 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v202 as u32), v198))), R([vdupq_n_u32(0); 1])))[first(&v205) & 7] as u64);
							v240 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v205, v111, 14u32, v239);
							v242 = bsl_r(v205, splat(if ((!v240)) { u32::MAX } else { 0 }), v203);
							v245 = v242;
							break 'b24;
						} else {
							v245 = v203;
							break 'b24;
						}
					}
					v246 = v245;
					v247 = and_r(v149, v246);
					v248 = orr_r(v148, v247);
					v249 = bic_r(v149, v248);
					v250 = any(&v249);
					if v250 {
						'b31: {
							v252 = (((v177 as u64)) as *const u32).read_unaligned();
							v253 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v249, v86, v252);
							v255 = (((v253.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v256 = (v255 != 0u32);
							if v256 {
								v260 = (((v253.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v261 = (v260 == 0u32);
								v264 = v261;
								break 'b31;
							} else {
								v264 = v256;
								break 'b31;
							}
						}
						'b35: {
							v265 = splat(if v264 { u32::MAX } else { 0 });
							v266 = and_r(v249, v265);
							v267 = any(&v266);
							if v267 {
								(v275, v276, v277, v278) = (v266, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v279 = any(&v275);
										if v279 {
											v287 = clt_r(v276, splat(8u32 as u32));
											v288 = and_r(v275, v287);
											v289 = any(&v288);
											if v289 {
												'b51: {
													v293 = add_r(splat(v173.wrapping_mul(8u32) as u32), v276);
													v295 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v298 = add_r(add_r(splat(v295 as u32), mul_r(splat(128u32 as u32), v293)), splat(8u32 as u32));
													v301 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v288, v298), 1);
													v304 = ceq_r(cne_r(v301, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
													v305 = and_r(v288, v304);
													v306 = bic_r(v288, v305);
													v307 = bic_r(v306, v248);
													v308 = any(&v307);
													if v308 {
														v311 = bsl_r(v307, splat(if true { u32::MAX } else { 0 }), v277);
														v312 = add_r(splat(5u32 as u32), v276);
														v316 = ld_u32((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v307, v312), 4);
														v317 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v307, v86, v316);
														v319 = lda_u32(add64(v317, splat64(328u64 as u64)), v307);
														v321 = ceq_r(v319, splat(810440018u32 as u32));
														v322 = and_r(v307, v321);
														v324 = lda_u32(add64(v317, splat64(332u64 as u64)), v322);
														v326 = bsl_r(v322, add_r(v278, v324), v278);
														(v329, v330) = (v311, v326);
														break 'b51;
													} else {
														(v329, v330) = (v277, v278);
														break 'b51;
													}
												}
												v331 = bic_r(v288, v248);
												v332 = any(&v331);
												if v332 {
													v335 = bsl_r(v331, add_r(v276, splat(1u32 as u32)), v276);
													(v275, v276, v277, v278) = (v331, v335, v329, v330);
													continue 'l34;
												} else {
													(v281, v282) = (v330, v329);
													break 'b42;
												}
											} else {
												(v281, v282) = (v278, v277);
												break 'b42;
											}
										} else {
											(v281, v282) = (v278, v277);
											break 'b42;
										}
									}
									v283 = bic_r(v266, v248);
									v284 = any(&v283);
									if v284 {
										(v340, v341, v342) = (v283, splat(0u32 as u32), v281);
										'l52: loop {
											'b65: {
												v343 = any(&v340);
												if v343 {
													v351 = (((v164.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v353 = clt_r(v341, splat(v351 as u32));
													v354 = and_r(v340, v353);
													v355 = any(&v354);
													if v355 {
														'b82: {
															v358 = mul_r(splat(8u32 as u32), v341);
															v361 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(4u32 as u32))));
															v364 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v354, v361), 1);
															v365 = cne_r(v364, splat(4294967295u32 as u32));
															v366 = v365;
															v367 = and_r(v354, v366);
															v370 = and_r(v365, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v364.0[r], vdupq_n_s32(-3)))), splat(v173 as u32)));
															v371 = v370;
															v372 = and_r(v354, v371);
															v373 = any(&v372);
															if v373 {
																v377 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v380 = add_r(add_r(splat(v377 as u32), mul_r(splat(128u32 as u32), v364)), splat(8u32 as u32));
																v383 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v372, v380), 1);
																v385 = bsl_r(v372, cne_r(v383, splat(0u32 as u32)), v370);
																v388 = v385;
																break 'b82;
															} else {
																v388 = v370;
																break 'b82;
															}
														}
														'b104: {
															v389 = v388;
															v390 = and_r(v354, v389);
															v391 = any(&v390);
															if v391 {
																v395 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(2u32 as u32))));
																v398 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v390, v395), 1);
																v399 = ifc0c15a0162a79e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v390, v86, v398);
																v401 = bsl_r(v390, add_r(v342, v399), v342);
																v404 = v401;
																break 'b104;
															} else {
																v404 = v342;
																break 'b104;
															}
														}
														v405 = bic_r(v354, v248);
														v406 = any(&v405);
														if v406 {
															v409 = bsl_r(v405, add_r(v341, splat(1u32 as u32)), v341);
															(v340, v341, v342) = (v405, v409, v404);
															continue 'l52;
														} else {
															v345 = v404;
															break 'b65;
														}
													} else {
														v345 = v342;
														break 'b65;
													}
												} else {
													v345 = v342;
													break 'b65;
												}
											}
											v346 = v282;
											v347 = and_r(v283, v346);
											v348 = any(&v347);
											if v348 {
												(v414, v415) = (v347, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v416 = any(&v414);
														if v416 {
															v431 = clt_r(v415, mul_r(splat(2u32 as u32), v345));
															v432 = and_r(v414, v431);
															v433 = any(&v432);
															if v433 {
																v437 = bsl_r(v432, mul_r(v415, splat(2u32 as u32)), v415);
																v438 = bic_r(v432, v248);
																(v414, v415) = (v438, v437);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v418 = bic_r(v347, v248);
													v420 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v415));
													v421 = add_r(v420, splat(4u32 as u32));
													v422 = add_r(v421, splat(160u32 as u32));
													v424 = (((base_on(&v418, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v426 = (((base_on(&v418, (v155.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v427 = v424.wrapping_add(v426);
													(v441, v442, v443, v444) = (v418, splat(0u32 as u32), splat(0u32 as u32), v422);
													'l119: loop {
														'b139: {
															v445 = any(&v441);
															if v445 {
																v452 = clt_r(v442, splat(v427 as u32));
																v453 = and_r(v441, v452);
																v454 = any(&v453);
																if v454 {
																	v457 = (words1(v442)[first(&v453) & 7] as u32);
																	v458 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v453, v155, v457);
																	v460 = (((v155.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v465 = (((v155.wrapping_add(((v460.wrapping_add(4u32.wrapping_mul(v458)) as u64))) as u64)) as *const u32).read_unaligned();
																	v469 = (((v155.wrapping_add(((v465.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v472, v473, v474, v475) = (v453, splat(1u32 as u32), v443, v444);
																	'l145: loop {
																		'b164: {
																			v476 = any(&v472);
																			if v476 {
																				v484 = clt_r(v473, splat(v469 as u32));
																				v485 = and_r(v472, v484);
																				v486 = any(&v485);
																				if v486 {
																					'b187: {
																						v489 = (words1(v442)[first(&v485) & 7] as u32);
																						v490 = (words1(v473)[first(&v485) & 7] as u32);
																						v491 = i33698f5b171fa9b5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v155, v164, v173, v489, v490);
																						if ((v491 == 0u32)) {
																							(v501, v502) = (v474, v475);
																							break 'b187;
																						} else {
																							v496 = i43614e6605d7157c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v155, v164, v173, v489, v490, v491);
																							if ((!v496)) {
																								(v501, v502) = (v474, v475);
																								break 'b187;
																							} else {
																								if v486 {
																									'b208: {
																										v512 = (((v100.wrapping_add((((5u32.wrapping_add(((v491.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v513 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v485, v86, v512);
																										v515 = (((v513.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v515 == 810440018u32)) {
																											v520 = (((v513.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v523 = v520;
																											break 'b208;
																										} else {
																											v523 = 0u32;
																											break 'b208;
																										}
																									}
																									(v525, v526) = (v485, splat(16u32 as u32));
																									'l212: loop {
																										'b225: {
																											v527 = any(&v525);
																											if v527 {
																												v539 = clt_r(v526, splat(2u32.wrapping_mul(v523) as u32));
																												v540 = and_r(v525, v539);
																												v541 = any(&v540);
																												if v541 {
																													v545 = bsl_r(v540, mul_r(v526, splat(2u32 as u32)), v526);
																													v546 = bic_r(v540, v248);
																													(v525, v526) = (v546, v545);
																													continue 'l212;
																												} else {
																													break 'b225;
																												}
																											} else {
																												break 'b225;
																											}
																										}
																										v529 = bic_r(v485, v248);
																										v531 = bsl_r(v529, add_r(v474, splat(1u32 as u32)), v474);
																										v535 = bsl_r(v529, add_r(v475, mul_r(splat(4u32 as u32), add_r(v526, splat(v523 as u32)))), v475);
																										(v501, v502) = (v531, v535);
																										break 'b187;
																									}
																								} else {
																									(v501, v502) = (v474, v475);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v503 = bic_r(v485, v248);
																					v504 = any(&v503);
																					if v504 {
																						v550 = bsl_r(v503, add_r(v473, splat(1u32 as u32)), v473);
																						(v472, v473, v474, v475) = (v503, v550, v501, v502);
																						continue 'l145;
																					} else {
																						(v478, v479) = (v501, v502);
																						break 'b164;
																					}
																				} else {
																					(v478, v479) = (v474, v475);
																					break 'b164;
																				}
																			} else {
																				(v478, v479) = (v474, v475);
																				break 'b164;
																			}
																		}
																		v480 = bic_r(v453, v248);
																		v481 = any(&v480);
																		if v481 {
																			v554 = bsl_r(v480, add_r(v442, splat(1u32 as u32)), v442);
																			(v441, v442, v443, v444) = (v480, v554, v478, v479);
																			continue 'l119;
																		} else {
																			(v447, v448) = (v478, v479);
																			break 'b139;
																		}
																	}
																} else {
																	(v447, v448) = (v443, v444);
																	break 'b139;
																}
															} else {
																(v447, v448) = (v443, v444);
																break 'b139;
															}
														}
														v449 = any(&v418);
														if v449 {
															'b165: {
																v558 = cgt_r(v447, splat(8u32 as u32));
																v559 = and_r(v418, v558);
																v560 = any(&v559);
																if v560 {
																	{ let a = [(v253.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v559); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v565 = v111.wrapping_add(360u64);
																	(((v565 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v568 = orr_r(v248, v559);
																	v571 = v568;
																	break 'b165;
																} else {
																	v571 = v248;
																	break 'b165;
																}
															}
															v572 = bic_r(v418, v571);
															v573 = any(&v572);
															if v573 {
																v576 = (l64(cat_w(v448, R([vdupq_n_u32(0); 1])))[first(&v572) & 7] as u64);
																v577 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v572, v111, 15u32, v576);
																if ((!v577)) {
																	v581 = orr_r(v571, v572);
																	v271 = v581;
																	break 'b35;
																} else {
																	if v573 {
																		v584 = (((v180 as u64)) as *const u32).read_unaligned();
																		v585 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v572, v86, v584);
																		(v588, v589) = (v572, splat(0u32 as u32));
																		'l205: loop {
																			'b215: {
																				v590 = any(&v588);
																				if v590 {
																					v599 = clt_r(v589, v415);
																					v600 = and_r(v588, v599);
																					v601 = any(&v600);
																					if v601 {
																						v605 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v589));
																						{ let i = words1(v605); stj_u32(v600, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v609 = bic_r(v600, v571);
																						v610 = any(&v609);
																						if v610 {
																							v614 = bsl_r(v609, add_r(v589, splat(1u32 as u32)), v589);
																							(v588, v589) = (v609, v614);
																							continue 'l205;
																						} else {
																							break 'b215;
																						}
																					} else {
																						break 'b215;
																					}
																				} else {
																					break 'b215;
																				}
																			}
																			(((v585.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v572)] as u32));
																			{ let i = words1(v420); stj_u32(v572, v447, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v617, v618, v619, v620) = (v572, splat(0u32 as u32), splat(0u32 as u32), v422);
																			'l222: loop {
																				'b230: {
																					v621 = any(&v617);
																					if v621 {
																						v625 = clt_r(v618, splat(v427 as u32));
																						v626 = and_r(v617, v625);
																						v627 = any(&v626);
																						if v627 {
																							v630 = (words1(v618)[first(&v626) & 7] as u32);
																							v631 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v626, v155, v630);
																							v633 = (((v155.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v638 = (((v155.wrapping_add(((v633.wrapping_add(4u32.wrapping_mul(v631)) as u64))) as u64)) as *const u32).read_unaligned();
																							v642 = (((v155.wrapping_add(((v638.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v645, v646, v647, v648) = (v626, splat(1u32 as u32), v619, v620);
																							'l231: loop {
																								'b238: {
																									v649 = any(&v645);
																									if v649 {
																										v657 = clt_r(v646, splat(v642 as u32));
																										v658 = and_r(v645, v657);
																										v659 = any(&v658);
																										if v659 {
																											'b243: {
																												v662 = (words1(v618)[first(&v658) & 7] as u32);
																												v663 = (words1(v646)[first(&v658) & 7] as u32);
																												v664 = i33698f5b171fa9b5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v155, v164, v173, v662, v663);
																												if ((v664 == 0u32)) {
																													(v674, v675) = (v647, v648);
																													break 'b243;
																												} else {
																													v669 = i43614e6605d7157c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v155, v164, v173, v662, v663, v664);
																													if ((!v669)) {
																														(v674, v675) = (v647, v648);
																														break 'b243;
																													} else {
																														if v659 {
																															'b252: {
																																v679 = v664.wrapping_sub(1u32);
																																v680 = (v679 & 255u32);
																																v682 = add_r(v421, mul_r(splat(20u32 as u32), v647));
																																v687 = (((v100.wrapping_add((((5u32.wrapping_add(v680) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v688 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v658, v86, v687);
																																v690 = (((v688.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v690 == 810440018u32)) {
																																	v695 = (((v688.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v698 = v695;
																																	break 'b252;
																																} else {
																																	v698 = 0u32;
																																	break 'b252;
																																}
																															}
																															(v700, v701) = (v658, splat(16u32 as u32));
																															'l253: loop {
																																'b258: {
																																	v702 = any(&v700);
																																	if v702 {
																																		v731 = clt_r(v701, splat(2u32.wrapping_mul(v698) as u32));
																																		v732 = and_r(v700, v731);
																																		v733 = any(&v732);
																																		if v733 {
																																			v737 = bsl_r(v732, mul_r(v701, splat(2u32 as u32)), v701);
																																			v738 = bic_r(v732, v571);
																																			(v700, v701) = (v738, v737);
																																			continue 'l253;
																																		} else {
																																			break 'b258;
																																		}
																																	} else {
																																		break 'b258;
																																	}
																																}
																																v704 = bic_r(v658, v571);
																																v705 = add_r(v682, splat(0u32 as u32));
																																{ let i = words1(v705); stj_u32(v704, splat(v680 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v709 = add_r(v682, splat(4u32 as u32));
																																v711 = add64(splat64(v585 as u64), cat_w(v709, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v709); stj_u32(v704, splat(v679.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v682, splat(8u32 as u32));
																																{ let i = words1(v714); stj_u32(v704, v701, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v682, splat(12u32 as u32));
																																{ let i = words1(v718); stj_u32(v704, v648, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v722 = add_r(v682, splat(16u32 as u32));
																																v724 = add64(splat64(v585 as u64), cat_w(v722, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v722); stj_u32(v704, add_r(v648, mul_r(splat(4u32 as u32), v701)), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v741, v742) = (v704, splat(0u32 as u32));
																																'l259: loop {
																																	'b264: {
																																		v743 = any(&v741);
																																		if v743 {
																																			v753 = clt_r(v742, v701);
																																			v754 = and_r(v741, v753);
																																			v755 = any(&v754);
																																			if v755 {
																																				v759 = add_r(v648, mul_r(splat(4u32 as u32), v742));
																																				{ let i = words1(v759); stj_u32(v754, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v763 = bic_r(v754, v571);
																																				v764 = any(&v763);
																																				if v764 {
																																					v768 = bsl_r(v763, add_r(v742, splat(1u32 as u32)), v742);
																																					(v741, v742) = (v763, v768);
																																					continue 'l259;
																																				} else {
																																					break 'b264;
																																				}
																																			} else {
																																				break 'b264;
																																			}
																																		} else {
																																			break 'b264;
																																		}
																																	}
																																	v748 = bsl_r(v704, add_r(v648, mul_r(splat(4u32 as u32), add_r(v701, splat(v698 as u32)))), v648);
																																	v750 = bsl_r(v704, add_r(v647, splat(1u32 as u32)), v647);
																																	(v674, v675) = (v750, v748);
																																	break 'b243;
																																}
																															}
																														} else {
																															(v674, v675) = (v647, v648);
																															break 'b243;
																														}
																													}
																												}
																											}
																											v676 = bic_r(v658, v571);
																											v677 = any(&v676);
																											if v677 {
																												v772 = bsl_r(v676, add_r(v646, splat(1u32 as u32)), v646);
																												(v645, v646, v647, v648) = (v676, v772, v674, v675);
																												continue 'l231;
																											} else {
																												(v651, v652) = (v674, v675);
																												break 'b238;
																											}
																										} else {
																											(v651, v652) = (v647, v648);
																											break 'b238;
																										}
																									} else {
																										(v651, v652) = (v647, v648);
																										break 'b238;
																									}
																								}
																								v653 = bic_r(v626, v571);
																								v654 = any(&v653);
																								if v654 {
																									v776 = bsl_r(v653, add_r(v618, splat(1u32 as u32)), v618);
																									(v617, v618, v619, v620) = (v653, v776, v651, v652);
																									continue 'l222;
																								} else {
																									break 'b230;
																								}
																							}
																						} else {
																							break 'b230;
																						}
																					} else {
																						break 'b230;
																					}
																				}
																				if v573 {
																					(((v253.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v572)] as u32));
																					v271 = v571;
																					break 'b35;
																				} else {
																					v271 = v571;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v271 = v571;
																		break 'b35;
																	}
																}
															} else {
																v271 = v571;
																break 'b35;
															}
														} else {
															v271 = v248;
															break 'b35;
														}
													}
												}
											} else {
												v271 = v248;
												break 'b35;
											}
										}
									} else {
										v271 = v248;
										break 'b35;
									}
								}
							} else {
								v271 = v248;
								break 'b35;
							}
						}
						v272 = bic_r(v249, v271);
						v273 = any(&v272);
						if v273 {
							'b50: {
								if v273 {
									(v785, v786) = (0u32, splat64(0u64 as u64));
									'l49: loop {
										(v792, v793, v794) = (v272, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v795 = any(&v792);
												if v795 {
													v806 = clt_r(v793, splat(v175 as u32));
													v807 = and_r(v792, v806);
													v808 = any(&v807);
													if v808 {
														'b84: {
															v811 = i109d4d0b14963ded(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v807, v86, v155, v158, v161, v164, v176, v167, v170, v793, v171, v173);
															v812 = cne_r(v811, splat(4294967295u32 as u32));
															v813 = v812;
															v814 = and_r(v807, v813);
															v815 = any(&v814);
															if v815 {
																v818 = iedf780082279d425(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v814, v155, v164, v167, v793, v171);
																v822 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v818), splat(4u32 as u32))));
																v825 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v814, v822), 1);
																v828 = bsl_r(v814, ceq_r(and_r(v825, splat(7)), splat(v785 as u32)), v812);
																v831 = v828;
																break 'b84;
															} else {
																v831 = v812;
																break 'b84;
															}
														}
														'b108: {
															v832 = v831;
															v833 = and_r(v807, v832);
															v834 = any(&v833);
															if v834 {
																v836 = (words1(v811)[first(&v833) & 7] as u32);
																v837 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v833, v170, v836);
																v839 = bsl_r(v833, add_r(v794, splat(v837 as u32)), v794);
																v842 = v839;
																break 'b108;
															} else {
																v842 = v794;
																break 'b108;
															}
														}
														v843 = bic_r(v807, v271);
														v844 = any(&v843);
														if v844 {
															v847 = bsl_r(v843, add_r(v793, splat(1u32 as u32)), v793);
															(v792, v793, v794) = (v843, v847, v842);
															continue 'l53;
														} else {
															v797 = v842;
															break 'b68;
														}
													} else {
														v797 = v794;
														break 'b68;
													}
												} else {
													v797 = v794;
													break 'b68;
												}
											}
											'b86: {
												v799 = ceq_r(v797, splat(0u32 as u32));
												v800 = and_r(v272, v799);
												v801 = bic_r(v272, v800);
												v802 = bic_r(v801, v271);
												v803 = any(&v802);
												if v803 {
													v854 = (((v100.wrapping_add((((5u32.wrapping_add(v785) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v855 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v802, v86, v854);
													v856 = (words1(v797)[first(&v802) & 7] as u32);
													v857 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v802, v855, v856);
													v859 = ceq_r(v857, splat(4294967295u32 as u32));
													v860 = bic_r(v802, v859);
													v861 = bsl_r(v860, v857, splat(268435455u32 as u32));
													(v866, v867, v868, v869) = (v802, splat(0u32 as u32), v861, v786);
													'l85: loop {
														v870 = any(&v866);
														if v870 {
															v873 = clt_r(v867, splat(v175 as u32));
															v874 = and_r(v866, v873);
															v875 = any(&v874);
															if v875 {
																'b132: {
																	v878 = i109d4d0b14963ded(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v874, v86, v155, v158, v161, v164, v176, v167, v170, v867, v171, v173);
																	v879 = ceq_r(v878, splat(4294967295u32 as u32));
																	v880 = v879;
																	v881 = bic_r(v874, v880);
																	v882 = any(&v881);
																	if v882 {
																		v885 = iedf780082279d425(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v881, v155, v164, v167, v867, v171);
																		v889 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v885), splat(4u32 as u32))));
																		v892 = ld_u32((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v881, v889), 1);
																		v895 = bsl_r(v881, cne_r(and_r(v892, splat(7)), splat(v785 as u32)), v879);
																		v898 = v895;
																		break 'b132;
																	} else {
																		v898 = v879;
																		break 'b132;
																	}
																}
																'b148: {
																	v899 = v898;
																	v900 = bic_r(v874, v899);
																	v901 = any(&v900);
																	if v901 {
																		v903 = (words1(v878)[first(&v900) & 7] as u32);
																		v904 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v900, v170, v903);
																		v906 = bsl_r(v900, splat(if ((v904 == 0u32)) { u32::MAX } else { 0 }), v898);
																		v909 = v906;
																		break 'b148;
																	} else {
																		v909 = v898;
																		break 'b148;
																	}
																}
																'b168: {
																	v910 = v909;
																	v911 = and_r(v874, v910);
																	v912 = bic_r(v874, v911);
																	v913 = bic_r(v912, v271);
																	v914 = any(&v913);
																	if v914 {
																		v919 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v878), splat(3u32 as u32))));
																		{ let i = words1(v919); stj_u32(v913, v868, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v924 = cne_r(v868, splat(268435455u32 as u32));
																		v925 = and_r(v913, v924);
																		v926 = any(&v925);
																		if v926 {
																			v934 = (words1(v878)[first(&v925) & 7] as u32);
																			v935 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v925, v170, v934);
																			v937 = bsl_r(v925, add_r(v868, splat(v935 as u32)), v868);
																			v938 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v925, v170, v934);
																			v941 = bsl_w(v925, add64(v869, splat64(((v938 as u64)) as u64)), v869);
																			(v929, v930) = (v937, v941);
																			break 'b168;
																		} else {
																			(v929, v930) = (v868, v869);
																			break 'b168;
																		}
																	} else {
																		(v929, v930) = (v868, v869);
																		break 'b168;
																	}
																}
																v931 = bic_r(v874, v271);
																v932 = any(&v931);
																if v932 {
																	v945 = bsl_r(v931, add_r(v867, splat(1u32 as u32)), v867);
																	(v866, v867, v868, v869) = (v931, v945, v929, v930);
																	continue 'l85;
																} else {
																	v864 = v930;
																	break 'b86;
																}
															} else {
																v864 = v869;
																break 'b86;
															}
														} else {
															v864 = v869;
															break 'b86;
														}
													}
												} else {
													v864 = v786;
													break 'b86;
												}
											}
											if v273 {
												v948 = v785.wrapping_add(1u32);
												if v273 {
													if ((v948 < 8u32)) {
														(v785, v786) = (v948, v864);
														continue 'l49;
													} else {
														v788 = v864;
														break 'b50;
													}
												} else {
													v788 = v864;
													break 'b50;
												}
											} else {
												v788 = v864;
												break 'b50;
											}
										}
									}
								} else {
									v788 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v273 {
								(v958, v959, v960) = (v272, splat(0u32 as u32), splat(v202 as u32));
								'l62: loop {
									'b81: {
										v961 = any(&v958);
										if v961 {
											v966 = clt_r(v959, splat(v175 as u32));
											v967 = and_r(v958, v966);
											v968 = any(&v967);
											if v968 {
												'b101: {
													v971 = (words1(v959)[first(&v967) & 7] as u32);
													v972 = i7d20300b48de8892(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v967, v155, v164, v167, v971, v171, v173);
													v973 = (v972 == 4294967295u32);
													if v973 {
														v981 = splat(if v973 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v977 = i08148e772f5b0a1c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v967, v155, v164, v167, v971, v171);
														v979 = bsl_r(v967, ceq_r(v977, R([vdupq_n_u32(0); 1])), splat(if v973 { u32::MAX } else { 0 }));
														v981 = v979;
														break 'b101;
													}
												}
												'b126: {
													v982 = v981;
													v983 = and_r(v967, v982);
													v984 = bic_r(v967, v983);
													v985 = bic_r(v984, v271);
													v986 = any(&v985);
													if v986 {
														v989 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v993 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v989 as u32), v959), splat(3u32 as u32))));
														v995 = add64(splat64(v167 as u64), cat_w(v993, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v993); stj_u32(v985, orr_r(splat(1610612736u32 as u32), v960), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v999 = bsl_r(v985, add_r(v960, splat(1u32 as u32)), v960);
														v1002 = v999;
														break 'b126;
													} else {
														v1002 = v960;
														break 'b126;
													}
												}
												v1003 = bic_r(v967, v271);
												v1004 = any(&v1003);
												if v1004 {
													v1007 = bsl_r(v1003, add_r(v959, splat(1u32 as u32)), v959);
													(v958, v959, v960) = (v1003, v1007, v1002);
													continue 'l62;
												} else {
													v963 = v1002;
													break 'b81;
												}
											} else {
												v963 = v960;
												break 'b81;
											}
										} else {
											v963 = v960;
											break 'b81;
										}
									}
									if v273 {
										'b116: {
											(((v253.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v963)[last(&v272)] as u32));
											if v273 {
												(v1014, v1015) = (0u32, v788);
												'l115: loop {
													(v1021, v1022, v1023) = (v272, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1024 = any(&v1021);
															if v1024 {
																v1035 = clt_r(v1022, splat(v175 as u32));
																v1036 = and_r(v1021, v1035);
																v1037 = any(&v1036);
																if v1037 {
																	'b159: {
																		v1040 = (words1(v1022)[first(&v1036) & 7] as u32);
																		v1041 = i7d20300b48de8892(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1036, v155, v164, v167, v1040, v171, v173);
																		v1042 = (v1041 == v1014);
																		if v1042 {
																			v1045 = i08148e772f5b0a1c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1036, v155, v164, v167, v1040, v171);
																			v1047 = bsl_r(v1036, ceq_r(v1045, R([vdupq_n_u32(0); 1])), splat(if v1042 { u32::MAX } else { 0 }));
																			v1050 = v1047;
																			break 'b159;
																		} else {
																			v1050 = splat(if v1042 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1051 = v1050;
																	v1052 = and_r(v1036, v1051);
																	v1054 = bsl_r(v1052, add_r(v1023, splat(1u32 as u32)), v1023);
																	v1055 = bic_r(v1036, v271);
																	v1056 = any(&v1055);
																	if v1056 {
																		v1059 = bsl_r(v1055, add_r(v1022, splat(1u32 as u32)), v1022);
																		(v1021, v1022, v1023) = (v1055, v1059, v1054);
																		continue 'l127;
																	} else {
																		v1026 = v1054;
																		break 'b144;
																	}
																} else {
																	v1026 = v1023;
																	break 'b144;
																}
															} else {
																v1026 = v1023;
																break 'b144;
															}
														}
														'b161: {
															v1028 = ceq_r(v1026, splat(0u32 as u32));
															v1029 = and_r(v272, v1028);
															v1030 = bic_r(v272, v1029);
															v1031 = bic_r(v1030, v271);
															v1032 = any(&v1031);
															if v1032 {
																v1066 = (((v100.wrapping_add((((5u32.wrapping_add(v1014) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1067 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1031, v86, v1066);
																v1068 = (words1(v1026)[first(&v1031) & 7] as u32);
																v1069 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1031, v1067, v1068);
																v1071 = ceq_r(v1069, splat(4294967295u32 as u32));
																v1072 = bic_r(v1031, v1071);
																v1073 = bsl_r(v1072, v1069, splat(268435455u32 as u32));
																(v1078, v1079, v1080, v1081) = (v1031, splat(0u32 as u32), v1073, v1015);
																'l160: loop {
																	v1082 = any(&v1078);
																	if v1082 {
																		v1085 = clt_r(v1079, splat(v175 as u32));
																		v1086 = and_r(v1078, v1085);
																		v1087 = any(&v1086);
																		if v1087 {
																			'b202: {
																				v1090 = (words1(v1079)[first(&v1086) & 7] as u32);
																				v1091 = i7d20300b48de8892(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1086, v155, v164, v167, v1090, v171, v173);
																				v1092 = (v1091 != v1014);
																				if v1092 {
																					v1099 = splat(if v1092 { u32::MAX } else { 0 });
																					break 'b202;
																				} else {
																					v1096 = i08148e772f5b0a1c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1086, v155, v164, v167, v1090, v171);
																					v1097 = bsl_r(v1086, v1096, splat(if v1092 { u32::MAX } else { 0 }));
																					v1099 = v1097;
																					break 'b202;
																				}
																			}
																			'b211: {
																				v1100 = v1099;
																				v1101 = and_r(v1086, v1100);
																				v1102 = bic_r(v1086, v1101);
																				v1103 = bic_r(v1102, v271);
																				v1104 = any(&v1103);
																				if v1104 {
																					v1107 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1107 as u32), v1079), splat(3u32 as u32))));
																					v1113 = add64(splat64(v167 as u64), cat_w(v1111, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1111); stj_u32(v1103, orr_r(splat(1610612736u32 as u32), v1080), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1117 = cne_r(v1080, splat(268435455u32 as u32));
																					v1118 = and_r(v1103, v1117);
																					v1120 = bsl_r(v1118, add_r(v1080, splat(1u32 as u32)), v1080);
																					v1122 = bsl_w(v1118, add64(v1081, splat64(1u64 as u64)), v1081);
																					(v1125, v1126) = (v1120, v1122);
																					break 'b211;
																				} else {
																					(v1125, v1126) = (v1080, v1081);
																					break 'b211;
																				}
																			}
																			v1127 = bic_r(v1086, v271);
																			v1128 = any(&v1127);
																			if v1128 {
																				v1131 = bsl_r(v1127, add_r(v1079, splat(1u32 as u32)), v1079);
																				(v1078, v1079, v1080, v1081) = (v1127, v1131, v1125, v1126);
																				continue 'l160;
																			} else {
																				v1076 = v1126;
																				break 'b161;
																			}
																		} else {
																			v1076 = v1081;
																			break 'b161;
																		}
																	} else {
																		v1076 = v1081;
																		break 'b161;
																	}
																}
															} else {
																v1076 = v1015;
																break 'b161;
															}
														}
														if v273 {
															v1134 = v1014.wrapping_add(1u32);
															if v273 {
																if ((v1134 < 8u32)) {
																	(v1014, v1015) = (v1134, v1076);
																	continue 'l115;
																} else {
																	v1017 = v1076;
																	break 'b116;
																}
															} else {
																v1017 = v1076;
																break 'b116;
															}
														} else {
															v1017 = v1076;
															break 'b116;
														}
													}
												}
											} else {
												v1017 = v788;
												break 'b116;
											}
										}
										if v273 {
											v1142 = v253.wrapping_add(344u64);
											v1143 = (((v1142 as u64)) as *const u64).read_unaligned();
											(((v1142 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1143 as u64), v1017))[last(&v272)] as u64));
											return ;
										} else {
											return ;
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

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2687bc27607900c(cx: Cx) {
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
	i3c6e058a3611f1a6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2717653f782c338(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64).wrapping_add(3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i3ae446f30571e074(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

