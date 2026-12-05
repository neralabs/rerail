//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_key_lowest`, called.
pub(super) unsafe fn ib58f181dc4145f80(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v38: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v162: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v164: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v165: R<2>;
	let mut v119: bool;
	let mut v132: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v196: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v129: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v276: R<4>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v283: bool;
	let mut v298: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = ceq_r(a5, splat(4294967295u32 as u32));
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v33, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v49 = any(&v40);
					if v49 {
						v57 = add_r(a1, splat(8u32 as u32));
						v60 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v40, v57), 1);
						v61 = bsl_r(v40, v60, v42);
						v62 = clt_r(v41, v61);
						v65 = and_r(v62, clt_r(v43, splat(2u32 as u32)));
						v66 = and_r(v40, v65);
						v67 = any(&v66);
						if v67 {
							'b14: {
								v70 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v66, v29, a2, v41);
								v71 = ceq_r(v70, splat(4294967295u32 as u32));
								v72 = v71;
								v73 = bic_r(v66, v72);
								v74 = any(&v73);
								if v74 {
									v81 = bsl_r(v73, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v41)))), v44);
									v84 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v73, v81), 1);
									v86 = bsl_r(v73, cne_r(v84, splat(1u32 as u32)), v71);
									(v89, v90) = (v86, v81);
									break 'b14;
								} else {
									(v89, v90) = (v71, v44);
									break 'b14;
								}
							}
							'b22: {
								v91 = v89;
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v92);
								v94 = bic_r(v93, v32);
								v95 = any(&v94);
								if v95 {
									'b26: {
										v98 = ceq_r(v43, splat(0u32 as u32));
										v99 = and_r(v94, v98);
										v100 = bic_r(v94, v98);
										v101 = any(&v99);
										if v101 {
											v112 = bsl_r(v99, v70, v45);
											v113 = i3063e2696ffa3d56(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, v29, a2, a3, a4, v41);
											v114 = bsl_w(v99, v113, v46);
											(v117, v118) = (v112, v114);
											break 'b26;
										} else {
											(v117, v118) = (v45, v46);
											break 'b26;
										}
									}
									'b35: {
										v119 = any(&v100);
										if v119 {
											v121 = bsl_r(v100, v70, v47);
											v122 = i3063e2696ffa3d56(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v100, a0, v29, a2, a3, a4, v41);
											v123 = bsl_w(v100, v122, v48);
											(v126, v127) = (v121, v123);
											break 'b35;
										} else {
											(v126, v127) = (v47, v48);
											break 'b35;
										}
									}
									v129 = bsl_r(v94, add_r(v43, splat(1u32 as u32)), v43);
									(v104, v105, v106, v107, v108) = (v129, v117, v118, v126, v127);
									break 'b22;
								} else {
									(v104, v105, v106, v107, v108) = (v43, v45, v46, v47, v48);
									break 'b22;
								}
							}
							v109 = bic_r(v66, v32);
							v110 = any(&v109);
							if v110 {
								v132 = bsl_r(v109, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v109, v132, v61, v104, v90, v105, v106, v107, v108);
								continue 'l3;
							} else {
								(v51, v52, v53, v54, v55) = (v104, v105, v107, v106, v108);
								break 'b9;
							}
						} else {
							(v51, v52, v53, v54, v55) = (v43, v45, v47, v46, v48);
							break 'b9;
						}
					} else {
						(v51, v52, v53, v54, v55) = (v43, v45, v47, v46, v48);
						break 'b9;
					}
				}
				if v34 {
					v135 = fla((cx.fp as u64).wrapping_add(10752), 352);
					v136 = fla((cx.fp as u64).wrapping_add(22016), 352);
					i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v33, a0, a5);
					v138 = fla((cx.fp as u64).wrapping_add(52736), 352);
					cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v33, 352);
					cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22016), &v33, 352);
					v141 = fla((cx.fp as u64).wrapping_add(11052), 352);
					{ let i = words2(iota(0)); stj_u32(v33, v51, |j| (((cx.fp as u64).wrapping_add(11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v143 = fla((cx.fp as u64).wrapping_add(11032), 352);
					v144 = cat_w(v52, R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u64(v33, orr_r(v144, shl64(cat_w(v53, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v149 = fla((cx.fp as u64).wrapping_add(11016), 352);
					{ let i = words2(iota(0)); stj_u64(v33, v54, |j| (((cx.fp as u64).wrapping_add(11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v151 = fla((cx.fp as u64).wrapping_add(11024), 352);
					{ let i = words2(iota(0)); stj_u64(v33, v55, |j| (((cx.fp as u64).wrapping_add(11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v153 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v33, v135);
					(v156, v157, v158, v159, v160, v161) = (v33, v153, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
					'l15: loop {
						'b25: {
							v162 = any(&v156);
							if v162 {
								v168 = cne_r(v157, splat(4294967295u32 as u32));
								v169 = and_r(v156, v168);
								v170 = any(&v169);
								if v170 {
									'b34: {
										v174 = cge_r(v157, v158);
										v175 = and_r(v169, v174);
										v176 = bic_r(v169, v175);
										v177 = bic_r(v176, v32);
										v178 = any(&v177);
										if v178 {
											(v190, v191, v192, v193, v194, v195) = (v177, splat(0u32 as u32), v159, splat(if true { u32::MAX } else { 0 }), v160, v161);
											'l33: loop {
												'b42: {
													v196 = any(&v190);
													if v196 {
														v206 = add_r(a1, splat(8u32 as u32));
														v209 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v190, v206), 1);
														v210 = bsl_r(v190, v209, v192);
														v213 = and_r(clt_r(v191, v210), v193);
														v214 = and_r(v190, v213);
														v215 = any(&v214);
														if v215 {
															'b45: {
																v222 = bsl_r(v214, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v191)))), v194);
																v225 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v214, v222), 1);
																v227 = ceq_r(v225, splat(3u32 as u32));
																v228 = and_r(v214, v227);
																v229 = bic_r(v214, v227);
																v230 = any(&v228);
																if v230 {
																	v233 = i3063e2696ffa3d56(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v228, a0, v29, a2, a5, v157, v191);
																	v234 = add_r(v222, splat(4u32 as u32));
																	v237 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v228, v234), 1);
																	v240 = i3063e2696ffa3d56(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v228, a0, v29, a2, a5, v157, and_r(R(core::array::from_fn(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v242 = bsl_r(v228, eq64(v233, v240), v193);
																	v245 = v242;
																	break 'b45;
																} else {
																	v245 = v193;
																	break 'b45;
																}
															}
															'b50: {
																v246 = any(&v229);
																if v246 {
																	'b51: {
																		v248 = ceq_r(v225, splat(4u32 as u32));
																		v251 = orr_r(v248, ceq_r(v225, splat(5u32 as u32)));
																		v252 = and_r(v229, v251);
																		v253 = bic_r(v229, v251);
																		v254 = any(&v252);
																		if v254 {
																			v262 = i3063e2696ffa3d56(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v252, a0, v29, a2, a5, v157, v191);
																			v263 = add_r(v222, splat(8u32 as u32));
																			v266 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v252, v263), 1);
																			v267 = cat_w(v266, R([vdupq_n_u32(0); 2]));
																			v268 = add_r(v222, splat(12u32 as u32));
																			v271 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v252, v268), 1);
																			v276 = bsl_w(v252, orr_r(v267, shl64(cat_w(v271, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v195);
																			v278 = bsl_r(v252, eq64(v262, v276), v245);
																			(v281, v282) = (v278, v276);
																			break 'b51;
																		} else {
																			(v281, v282) = (v245, v195);
																			break 'b51;
																		}
																	}
																	v283 = any(&v253);
																	if v283 {
																		v286 = ceq_r(v225, splat(1u32 as u32));
																		v287 = and_r(v253, v286);
																		v288 = any(&v287);
																		if v288 {
																			v291 = i3063e2696ffa3d56(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v287, a0, v29, a2, a5, v157, v191);
																			v292 = i3063e2696ffa3d56(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v287, a0, v29, a2, a3, a4, v191);
																			v294 = bsl_r(v287, eq64(v291, v292), v281);
																			(v257, v258) = (v294, v282);
																			break 'b50;
																		} else {
																			(v257, v258) = (v281, v282);
																			break 'b50;
																		}
																	} else {
																		(v257, v258) = (v281, v282);
																		break 'b50;
																	}
																} else {
																	(v257, v258) = (v245, v195);
																	break 'b50;
																}
															}
															v259 = bic_r(v214, v32);
															v260 = any(&v259);
															if v260 {
																v298 = bsl_r(v259, add_r(v191, splat(1u32 as u32)), v191);
																(v190, v191, v192, v193, v194, v195) = (v259, v298, v210, v257, v222, v258);
																continue 'l33;
															} else {
																(v198, v199, v200, v201) = (v257, v210, v222, v258);
																break 'b42;
															}
														} else {
															(v198, v199, v200, v201) = (v193, v210, v194, v195);
															break 'b42;
														}
													} else {
														(v198, v199, v200, v201) = (v193, v192, v194, v195);
														break 'b42;
													}
												}
												v202 = v198;
												v203 = and_r(v177, v202);
												v204 = bsl_r(v203, v157, v158);
												(v183, v184, v185, v186) = (v204, v199, v200, v201);
												break 'b34;
											}
										} else {
											(v183, v184, v185, v186) = (v158, v159, v160, v161);
											break 'b34;
										}
									}
									v187 = bic_r(v169, v32);
									v188 = any(&v187);
									if v188 {
										v301 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v187, v135);
										v302 = bsl_r(v187, v301, v157);
										(v156, v157, v158, v159, v160, v161) = (v187, v302, v183, v184, v185, v186);
										continue 'l15;
									} else {
										v164 = v183;
										break 'b25;
									}
								} else {
									v164 = v158;
									break 'b25;
								}
							} else {
								v164 = v158;
								break 'b25;
							}
						}
						v165 = bsl_r(v33, v164, splat(4294967295u32 as u32));
						v38 = v165;
						break 'b4;
					}
				} else {
					v38 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `own_of`, called.
pub(super) unsafe fn ib58f5c8bfff4796d(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v42: u64;
	let mut v44: u64;
	v3 = k;
	v13 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (cx.fp as u64).wrapping_add(6912);
	(((v16 as u64)) as *mut u64).write_unaligned(a1);
	v18 = (cx.fp as u64).wrapping_add(6920);
	(((v18 as u64)) as *mut u64).write_unaligned(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))));
	v24 = (cx.fp as u64).wrapping_add(6928);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
	v29 = (cx.fp as u64).wrapping_add(6932);
	v30 = (cx.fp as u64).wrapping_add(14592);
	id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v13);
	v32 = (cx.fp as u64).wrapping_add(27648);
	core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	v35 = (((v30.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	(((v29 as u64)) as *mut u32).write_unaligned(v35);
	v37 = (cx.fp as u64).wrapping_add(6936);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(((v37 as u64)) as *mut u8).write_unaligned((((v39 != 0u32)) as u8));
	v42 = v16.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v42 as u64) as *mut u8, 208);
	v44 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v16 as u64) as *const u8, (v44 as u64) as *mut u8, 240);
	return ;
}

/// `phase_dscan`, called.
pub(super) unsafe fn ib5db86b2da8f4ed8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: u64) {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v28: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v62: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v81: R<2>;
	v3 = k;
	v12 = 0u64;
	v15 = lda_u64(a0, v3);
	v17 = lda_u32(add64(v15, splat64(0u64 as u64)), v3);
	v20 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v17, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v22, v23, v24, v25) = (v3, splat(0u32 as u32), splat64(v12 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v36 = clt_r(v23, v20);
				v37 = and_r(v22, v36);
				v38 = any(&v37);
				if v38 {
					'b11: {
						v41 = add_r(v23, a2);
						v43 = clt_r(v41, v20);
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v43);
						v46 = lda_u64(a1, v44);
						v47 = add64(a1, splat64(12u64 as u64));
						v48 = lda_u32(v47, v44);
						v49 = mul_r(splat(8u32 as u32), v41);
						v53 = lda_u64(add64(v46, cat_w(add_r(v48, v49), R([vdupq_n_u32(0); 2]))), v44);
						v55 = bsl_w(v45, splat64(0u64 as u64), bsl_w(v44, v53, v24));
						v56 = fla((cx.fp as u64).wrapping_add(7424), 16);
						v57 = fla((cx.fp as u64).wrapping_add(7936), 16);
						ic9ec73931c270567(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v37, v55, a2, a3, a4);
						v59 = fla((cx.fp as u64).wrapping_add(12288), 16);
						cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(12288), &v37, 16);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(7936), &v37, 16);
						v62 = any(&v44);
						if v62 {
							v65 = lda_u64(a1, v44);
							v66 = lda_u32(v47, v44);
							v69 = add64(v65, cat_w(add_r(v66, v49), R([vdupq_n_u32(0); 2])));
							v70 = ld_u64(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
							sta_u64(v69, v44, add64(v25, v70));
							break 'b11;
						} else {
							break 'b11;
						}
					}
					v75 = fla((cx.fp as u64).wrapping_add(7432), 16);
					v76 = ld_u64(((cx.fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
					v78 = bsl_w(v37, add64(v25, v76), v25);
					if v38 {
						v81 = bsl_r(v37, add_r(v23, splat(a3 as u32)), v23);
						(v22, v23, v24, v25) = (v37, v81, v55, v78);
						continue 'l1;
					} else {
						v28 = v78;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		v30 = cne_r(a2, splat(0u32 as u32));
		v31 = and_r(v3, v30);
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			v84 = lda_u64(a1, v32);
			v86 = lda_u32(add64(a1, splat64(12u64 as u64)), v32);
			sta_u64(add64(v84, cat_w(add_r(v86, mul_r(splat(8u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v32, v28);
			v92 = lda_u64(a0, v32);
			sta_u64(add64(v92, splat64(40u64 as u64)), v32, v28);
			return ;
		} else {
			return ;
		}
	}
}

/// `cand_id`, called.
pub(super) unsafe fn ib5e948529861d852(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v87: R<4>;
	let mut v91: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
			v23 = v22;
			v24 = and_r(v0, v23);
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = add64(a1, splat64(12u64 as u64));
				v33 = lda_u32(v32, v25);
				v34 = add64(a1, splat64(8u64 as u64));
				v35 = lda_u32(v34, v25);
				v38 = clt_r(a2, sub_r(v33, v35));
				v39 = and_r(v25, v38);
				v40 = lda_u32(v34, v39);
				v42 = bsl_r(v39, add_r(v40, a2), a2);
				v43 = orr_r(v24, v39);
				v44 = bic_r(v25, v43);
				v45 = any(&v44);
				if v45 {
					v48 = lda_u32(v32, v44);
					v49 = lda_u32(v34, v44);
					v52 = bsl_r(v44, sub_r(a2, sub_r(v48, v49)), a2);
					v54 = lda_u32(add64(a1, splat64(4u64 as u64)), v44);
					(v57, v58, v59, v60, v61, v62) = (v44, v54, v52, splat(v5 as u32), v42, v43);
					'l8: loop {
						'b13: {
							v63 = any(&v57);
							if v63 {
								v68 = lda_u32(a1, v57);
								v69 = cne_r(v58, v68);
								v72 = and_r(v69, cne_r(v58, splat(4294967295u32 as u32)));
								v73 = and_r(v57, v72);
								v74 = any(&v73);
								if v74 {
									'b16: {
										v77 = fla((cx.fp as u64).wrapping_add(6912), 80);
										v78 = fla((cx.fp as u64).wrapping_add(9472), 80);
										v79 = (l64(a0)[first(&v73) & 7] as u64);
										v81 = eq64(a0, splat64(v79 as u64));
										v82 = bic_r(v73, v81);
										v83 = any(&v82);
										if v83 {
											i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v73, a0, v58);
											v87 = fla((cx.fp as u64).wrapping_add(22016), 80);
											cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v73, 80);
											break 'b16;
										} else {
											i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v73, v79, v58);
											v91 = fla((cx.fp as u64).wrapping_add(22016), 80);
											cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v73, 80);
											break 'b16;
										}
									}
									'b19: {
										cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v73, 80);
										v95 = i656a630378dcdbc5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v73, v77);
										v97 = clt_r(v59, v95);
										v98 = and_r(v73, v97);
										v99 = any(&v98);
										if v99 {
											v101 = i8841ab1956344e12(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v98, a0, v77, v59);
											v102 = lda_u32(v34, v98);
											v104 = clt_r(v101, v102);
											v105 = and_r(v98, v104);
											v106 = bic_r(v98, v104);
											v108 = bsl_r(v106, splat(4294967295u32 as u32), bsl_r(v105, v101, v60));
											v109 = bsl_r(v98, v108, v61);
											v110 = orr_r(v62, v98);
											(v113, v114, v115) = (v110, v108, v109);
											break 'b19;
										} else {
											(v113, v114, v115) = (v62, v60, v61);
											break 'b19;
										}
									}
									v116 = bic_r(v73, v113);
									v118 = bsl_r(v116, sub_r(v59, v95), v59);
									v119 = fla((cx.fp as u64).wrapping_add(6964), 80);
									v120 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
									v121 = bsl_r(v116, v120, v58);
									(v57, v58, v59, v60, v61, v62) = (v116, v121, v118, v114, v115, v113);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						v65 = bic_r(v44, v62);
						v66 = bsl_r(v65, splat(4294967295u32 as u32), v61);
						v30 = v66;
						break 'b5;
					}
				} else {
					v30 = v42;
					break 'b5;
				}
			} else {
				v30 = a2;
				break 'b5;
			}
		} else {
			v28 = i48861cf263274b3a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ch_derived`, called.
pub(super) unsafe fn ib60e5e87701a6d58(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: bool;
	let mut v8: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	'b3: {
		v2 = k;
		v7 = false;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v14 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v20 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v18 = ifd2d47b8571a82be(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, v14);
			(v22, v23, v24, v25, v26) = (v2, splat(0u32 as u32), splat64(v12 as u64), splat(if v7 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = clt_r(v23, v18);
						v36 = and_r(v22, v35);
						v37 = any(&v36);
						if v37 {
							'b12: {
								v40 = i88d8d9246e413317(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v36, a0, v14, v23);
								v41 = v40;
								v42 = and_r(v36, v41);
								v43 = any(&v42);
								if v43 {
									v46 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v14, v23);
									v47 = fla((cx.fp as u64).wrapping_add(14592), 80);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v46);
									v49 = fla((cx.fp as u64).wrapping_add(26624), 80);
									cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v42, 80);
									v51 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, v47, v23, splat(2u32 as u32));
									v52 = bsl_w(v42, v51, v24);
									v54 = bsl_r(v42, eq64(v52, a1), v40);
									(v57, v58) = (v54, v52);
									break 'b12;
								} else {
									(v57, v58) = (v40, v24);
									break 'b12;
								}
							}
							v59 = v57;
							v60 = and_r(v36, v59);
							v61 = bsl_r(v60, splat(if true { u32::MAX } else { 0 }), v25);
							v62 = orr_r(v26, v60);
							v63 = bic_r(v36, v62);
							v64 = any(&v63);
							if v64 {
								v67 = bsl_r(v63, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v63, v67, v58, v61, v62);
								continue 'l4;
							} else {
								(v29, v30) = (v62, v61);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v2, v29);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v30);
				v20 = v32;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `ch_kf`, called.
pub(super) unsafe fn ib62032ab51178294(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v35: u32;
	let mut v33: u32;
	let mut v37: u64;
	let mut v43: u32;
	let mut v41: u32;
	let mut v45: u64;
	let mut v51: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v59: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v75: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v83: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v91: u32;
	let mut v89: u32;
	let mut v93: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v27 = (cx.fp as u64).wrapping_add(7680);
		core::ptr::copy((a0 as u64) as *const u8, (v27 as u64) as *mut u8, 176);
		v29 = (cx.fp as u64).wrapping_add(7856);
		if ((v12 == 18446744073709551615u64)) {
			v35 = 4294967295u32;
			break 'b3;
		} else {
			v33 = (v12 as u32);
			v35 = v33;
			break 'b3;
		}
	}
	'b6: {
		(((v29 as u64)) as *mut u32).write_unaligned(v35);
		v37 = (cx.fp as u64).wrapping_add(7860);
		if ((v14 == 18446744073709551615u64)) {
			v43 = 4294967295u32;
			break 'b6;
		} else {
			v41 = (v14 as u32);
			v43 = v41;
			break 'b6;
		}
	}
	'b9: {
		(((v37 as u64)) as *mut u32).write_unaligned(v43);
		v45 = (cx.fp as u64).wrapping_add(7864);
		if ((v16 == 18446744073709551615u64)) {
			v51 = 4294967295u32;
			break 'b9;
		} else {
			v49 = (v16 as u32);
			v51 = v49;
			break 'b9;
		}
	}
	'b12: {
		(((v45 as u64)) as *mut u32).write_unaligned(v51);
		v53 = (cx.fp as u64).wrapping_add(7868);
		if ((v18 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b12;
		} else {
			v57 = (v18 as u32);
			v59 = v57;
			break 'b12;
		}
	}
	'b15: {
		(((v53 as u64)) as *mut u32).write_unaligned(v59);
		v61 = (cx.fp as u64).wrapping_add(7872);
		if ((v20 == 18446744073709551615u64)) {
			v67 = 4294967295u32;
			break 'b15;
		} else {
			v65 = (v20 as u32);
			v67 = v65;
			break 'b15;
		}
	}
	'b18: {
		(((v61 as u64)) as *mut u32).write_unaligned(v67);
		v69 = (cx.fp as u64).wrapping_add(7876);
		if ((v22 == 18446744073709551615u64)) {
			v75 = 4294967295u32;
			break 'b18;
		} else {
			v73 = (v22 as u32);
			v75 = v73;
			break 'b18;
		}
	}
	'b21: {
		(((v69 as u64)) as *mut u32).write_unaligned(v75);
		v77 = (cx.fp as u64).wrapping_add(7880);
		if ((v24 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v24 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		(((v77 as u64)) as *mut u32).write_unaligned(v83);
		v85 = (cx.fp as u64).wrapping_add(7884);
		if ((v26 == 18446744073709551615u64)) {
			v91 = 4294967295u32;
			break 'b24;
		} else {
			v89 = (v26 as u32);
			v91 = v89;
			break 'b24;
		}
	}
	(((v85 as u64)) as *mut u32).write_unaligned(v91);
	v93 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v27 as u64) as *const u8, (v93 as u64) as *mut u8, 208);
	return ;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn ib68167b2ee884640(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v48: R<4>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = iaf628212e35bb8a7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = i525c3542e902ffc7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = i0b12af8cc09235ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn ib6af79e25f677526(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a2)[first(&v0) & 7] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v34 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v38 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v34)), a4), 1u32);
			v39 = lo::<2, 4>(v38);
			v41 = cne_r(v39, splat(255u32 as u32));
			v42 = bic_r(v0, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i2af014afff2f828c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, a0, a1, a2, a6, a7);
				v50 = bsl_r(v42, v49, v39);
				v47 = v50;
				break 'b5;
			} else {
				v47 = v39;
				break 'b5;
			}
		} else {
			v45 = ibc87e798d7cb1d4d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, v23, a3, a4, a5, a6, a7);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn ib6d73453443e446e(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v22: u32;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v42: bool;
	let mut v44: u32;
	v1 = k;
	v12 = (l64(a1)[first(&v1) & 7] as u64);
	v14 = eq64(a1, splat64(v12 as u64));
	v15 = bic_r(v1, v14);
	v16 = any(&v15);
	if v16 {
		if ((a6 < a7)) {
			v22 = a6;
			'l5: loop {
				'b8: {
					v24 = i2f94043841dfe238(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v22 as u32), splat(1u32 as u32));
					v26 = lo::<2, 4>(v24);
					v27 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, splat(a2 as u32), v26);
					v28 = fla((cx.fp as u64).wrapping_add(14592), 80);
					if v16 {
						i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v27);
						v33 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
						break 'b8;
					} else {
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v12, v27);
						v37 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
						break 'b8;
					}
				}
				v40 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v28, v26, splat(a5 as u32));
				i930a3cf9add95bf9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v40, 1u64);
				v42 = any(&v1);
				if v42 {
					v44 = v22.wrapping_add(1u32);
					if v42 {
						if ((v44 < a7)) {
							v22 = v44;
							continue 'l5;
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
		i925ed46c540e8be9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `runs_same`, called.
pub(super) unsafe fn ib6ec92c90c1c7f34(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v22: R<2>;
	let mut v43: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = false;
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(v14, v15, v16, v17) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(v12 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, splat64(a0 as u64), a1, v15);
					v32 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, splat64(a0 as u64), a2, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `merge_rowsout`'s chunk of every lane.
pub(super) unsafe fn ib716c28683538307(cx: Cx) {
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
	i79ca7f00ff1db0b3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_step`, called.
pub(super) unsafe fn ib74899e5b7bf94cf(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `enc_forms`, called.
pub(super) unsafe fn ib77c9eae1029ec0f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v15 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v23 = clt_r(a2, splat(v15 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			if ((v17 != 1u32)) {
				(v30, v31) = (v24, splat(1u32 as u32));
				break 'b5;
			} else {
				v36 = i7541178de76504be(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v24, a1, v15, a2);
				v38 = cne_r(v36, splat(0u32 as u32));
				v39 = bic_r(v24, v38);
				v40 = bsl_r(v39, splat(3u32 as u32), splat(6u32 as u32));
				(v30, v31) = (v24, v40);
				break 'b5;
			}
		} else {
			(v30, v31) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v32 = bic_r(v0, v30);
		v33 = any(&v32);
		if v33 {
			v43 = cge_r(a2, splat(v15.wrapping_add(v19) as u32));
			v48 = and_r(v43, cge_r(sub_r(sub_r(a2, splat(v15 as u32)), splat(v19 as u32)), splat(v21 as u32)));
			v49 = and_r(v32, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v31);
			v51 = orr_r(v30, v49);
			v52 = bic_r(v32, v51);
			v53 = bsl_r(v52, splat(1u32 as u32), v50);
			v56 = v53;
			break 'b8;
		} else {
			v56 = v31;
			break 'b8;
		}
	}
	return v56;
}

/// `packed_col`, called.
pub(super) unsafe fn ib7805452aa38d351(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = ia5366a055fbbec10(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `i128_max`, called.
pub(super) unsafe fn ib7aa8e6ee3102187(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla((cx.fp as u64).wrapping_add(3328), 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3336), 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(3328), &v0, 16);
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `wave_seed_seed_items`'s chunk of every lane.
pub(super) unsafe fn ib8882bbe6007cdf1(cx: Cx) {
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
	i6ba10166ed855fcf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_scan_inner`, called.
pub(super) unsafe fn ib8ba67b128a601e0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v41: u32;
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
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v201: u32;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v212: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v197: R<2>;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v223: u64;
	let mut v224: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v236: u64;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v247: u32;
	let mut v248: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v319: R<2>;
	let mut v321: R<4>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v332: bool;
	let mut v351: R<2>;
	let mut v334: u32;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v342: R<4>;
	let mut v347: R<2>;
	v11 = k;
	v41 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v11, v97);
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
		v108 = and_r(v11, v107);
		v109 = bic_r(v11, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147, v148) = (v125, splat(0u32 as u32), splat(v41 as u32), splat(v41 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v143);
						if v149 {
							v155 = clt_r(v144, splat(v136 as u32));
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b23: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v162 = bsl_r(v156, splat(v161 as u32), v145);
									v167 = bsl_r(v156, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v162, v144), splat(3u32 as u32)))), v146);
									v170 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v156, v167), 1);
									v173 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
									v174 = and_r(v156, v173);
									v175 = bic_r(v156, v174);
									v176 = bic_r(v175, v124);
									v177 = any(&v176);
									if v177 {
										v180 = ibda2e037b0e13991(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, splat64(v131 as u64), splat64(v134 as u64), v144, v140);
										v181 = v180;
										v182 = and_r(v176, v181);
										v183 = bic_r(v176, v181);
										v184 = and_r(v170, splat(268435455u32 as u32));
										v186 = bsl_r(v182, add_r(v147, v184), v147);
										v188 = bsl_r(v183, add_r(v148, v184), v148);
										(v191, v192) = (v186, v188);
										break 'b23;
									} else {
										(v191, v192) = (v147, v148);
										break 'b23;
									}
								}
								v193 = bic_r(v156, v124);
								v194 = any(&v193);
								if v194 {
									v197 = bsl_r(v193, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147, v148) = (v193, v197, v162, v167, v191, v192);
									continue 'l13;
								} else {
									(v151, v152) = (v192, v191);
									break 'b18;
								}
							} else {
								(v151, v152) = (v148, v147);
								break 'b18;
							}
						} else {
							(v151, v152) = (v148, v147);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v201 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v201 != 0u32)) {
								v212 = 0u32;
								break 'b28;
							} else {
								v207 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v207);
								v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v212 = v210;
								break 'b28;
							}
						}
						v213 = v76.wrapping_add(28u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v214);
						v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v218 = 4u32.wrapping_mul(v139);
						v223 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v212 as u32), v151))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v224 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v223);
						v226 = splat(if ((!v224)) { u32::MAX } else { 0 });
						v227 = and_r(v125, v226);
						v228 = orr_r(v124, v227);
						v229 = bic_r(v125, v228);
						v230 = any(&v229);
						if v230 {
							v236 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v217 as u32), v152))), R([vdupq_n_u32(0); 2])))[first(&v229) & 7] as u64);
							v237 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v229, v87, 7u32, v236);
							v239 = splat(if ((!v237)) { u32::MAX } else { 0 });
							v240 = and_r(v229, v239);
							v241 = orr_r(v228, v240);
							v242 = bic_r(v229, v241);
							v243 = any(&v242);
							if v243 {
								v247 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v248 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v242, v62, v247);
								v249 = (((v213 as u64)) as *const u32).read_unaligned();
								v250 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v242, v62, v249);
								v252 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v253 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v242, v62, v252);
								(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v242, splat(0u32 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v217 as u32), splat(v41 as u32), splat(v41 as u32), splat(v212 as u32));
								'l33: loop {
									'b38: {
										v266 = any(&v256);
										if v266 {
											v272 = clt_r(v257, splat(v136 as u32));
											v273 = and_r(v256, v272);
											v274 = any(&v273);
											if v274 {
												'b45: {
													v277 = v134.wrapping_add(324u64);
													v278 = (((v277 as u64)) as *const u32).read_unaligned();
													v279 = bsl_r(v273, splat(v278 as u32), v258);
													v284 = bsl_r(v273, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v279, v257), splat(3u32 as u32)))), v259);
													v287 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v273, v284), 1);
													v290 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v287.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
													v291 = and_r(v273, v290);
													v292 = bic_r(v273, v291);
													v293 = bic_r(v292, v241);
													v294 = any(&v293);
													if v294 {
														'b46: {
															v297 = ibda2e037b0e13991(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v293, splat64(v131 as u64), splat64(v134 as u64), v257, v140);
															v298 = v297;
															v299 = and_r(v293, v298);
															v300 = bic_r(v293, v298);
															v301 = any(&v299);
															if v301 {
																v313 = (((v277 as u64)) as *const u32).read_unaligned();
																v314 = bsl_r(v299, splat(v313 as u32), v260);
																v319 = bsl_r(v299, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v314, v257), splat(3u32 as u32)))), v261);
																v321 = add64(splat64(v134 as u64), cat_w(v319, R([vdupq_n_u32(0); 2])));
																{ let i = words2(v319); stj_u32(v299, orr_r(splat(1342177280u32 as u32), v262), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v326 = bsl_r(v299, add_r(v262, and_r(v287, splat(268435455u32 as u32))), v262);
																(v329, v330, v331) = (v314, v319, v326);
																break 'b46;
															} else {
																(v329, v330, v331) = (v260, v261, v262);
																break 'b46;
															}
														}
														v332 = any(&v300);
														if v332 {
															v334 = (((v277 as u64)) as *const u32).read_unaligned();
															v335 = bsl_r(v300, splat(v334 as u32), v263);
															v340 = bsl_r(v300, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v335, v257), splat(3u32 as u32)))), v264);
															v342 = add64(splat64(v134 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v340); stj_u32(v300, orr_r(splat(1342177280u32 as u32), v265), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v347 = bsl_r(v300, add_r(v265, and_r(v287, splat(268435455u32 as u32))), v265);
															(v304, v305, v306, v307, v308, v309) = (v329, v330, v331, v335, v340, v347);
															break 'b45;
														} else {
															(v304, v305, v306, v307, v308, v309) = (v329, v330, v331, v263, v264, v265);
															break 'b45;
														}
													} else {
														(v304, v305, v306, v307, v308, v309) = (v260, v261, v262, v263, v264, v265);
														break 'b45;
													}
												}
												v310 = bic_r(v273, v241);
												v311 = any(&v310);
												if v311 {
													v351 = bsl_r(v310, add_r(v257, splat(1u32 as u32)), v257);
													(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v310, v351, v279, v284, v304, v305, v306, v307, v308, v309);
													continue 'l33;
												} else {
													(v268, v269) = (v309, v306);
													break 'b38;
												}
											} else {
												(v268, v269) = (v265, v262);
												break 'b38;
											}
										} else {
											(v268, v269) = (v265, v262);
											break 'b38;
										}
									}
									if v243 {
										(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v268)[last(&v242)] as u32));
										(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v269)[last(&v242)] as u32));
										(((v250.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe fn ib8bd6781c9813a82(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v39: bool;
	let mut v42: u32;
	let mut v45: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v14);
		v17 = (((v15.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v15.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v25 {
			v28 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v29 = (v28 == 1u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v25;
			break 'b6;
		}
	}
	'b9: {
		v34 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v35 = (v34 == 4u32);
		if v35 {
			v39 = v32;
			break 'b9;
		} else {
			v39 = v35;
			break 'b9;
		}
	}
	'b12: {
		if v39 {
			v42 = (((v15.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v45 = v42;
			break 'b12;
		} else {
			v45 = 0u32;
			break 'b12;
		}
	}
	return v45;
}

/// `wv_doc`, called.
pub(super) unsafe fn ib8c387e8e022f773(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: R<4>;
	let mut v48: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v20 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v22 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v20)));
	v28 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v34 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v36 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v34)));
	v42 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v48 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v54 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v56 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words2(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i0ba56d3dad366b63(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `clif_f16_column`, called.
pub(super) unsafe fn ib8dfcadc18c108ab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `clif_f16_column`, called.
pub(super) unsafe fn ib8e5b1b4eced0d51(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v38: R<2>;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v36: R<2>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn ib8eca675c28e63e1(cx: Cx) {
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
	i76444d5197e2c431(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ranged_get`, called.
pub(super) unsafe fn ib9138e0c465926e6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v74: R<4>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v72: R<4>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i03e91dcbe027fef3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i03e91dcbe027fef3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v64 = i03e91dcbe027fef3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `wave_semi_scan_items_inner`, called.
pub(super) unsafe fn ib919a8e32ff6ba98(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_parts`, called.
pub(super) unsafe fn ib95722fc9cda83c6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<4>;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: u32;
	'b3: {
		v1 = k;
		v12 = fla((cx.fp as u64).wrapping_add(12544), 24);
		v13 = fla((cx.fp as u64).wrapping_add(13312), 24);
		v14 = (l64(a1)[first(&v1) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			ia06bf9be81d9b53b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
			v21 = fla((cx.fp as u64).wrapping_add(19456), 24);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
			break 'b3;
		} else {
			i495df60100717442(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, v14, a4);
			v25 = fla((cx.fp as u64).wrapping_add(19456), 24);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13312), &v1, 24);
	v29 = fla((cx.fp as u64).wrapping_add(14080), 48);
	zrob((cx.fp as u64).wrapping_add(14080), &v1, 48);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v32 = i56da556cbe34e3b8(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v31);
	{ let i = words2(iota(0)); stj_u64(v1, v32, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(14088), 48);
	v35 = fla((cx.fp as u64).wrapping_add(12548), 24);
	v36 = ld_u32(((cx.fp as u64).wrapping_add(12548)) as *const u8, iota(0), 24);
	v37 = i1e9233bd37033c86(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v36);
	v38 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v39 = i1e9233bd37033c86(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v38);
	{ let i = words2(iota(0)); stj_u64(v1, sub64(v37, v39), |j| (((cx.fp as u64).wrapping_add(14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(14096), 48);
	v44 = fla((cx.fp as u64).wrapping_add(12556), 24);
	v45 = ld_u32(((cx.fp as u64).wrapping_add(12556)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v45, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v48 = fla((cx.fp as u64).wrapping_add(14104), 48);
	v49 = fla((cx.fp as u64).wrapping_add(12560), 24);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(12560)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v50, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = fla((cx.fp as u64).wrapping_add(14112), 48);
	v54 = fla((cx.fp as u64).wrapping_add(12552), 24);
	v55 = ld_u32(((cx.fp as u64).wrapping_add(12552)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v55, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(14120), 48);
	v59 = fla((cx.fp as u64).wrapping_add(12564), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v60, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v64 = 0u32;
	'l4: loop {
		v66 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v67 = lo::<2, 4>(v66);
		v69 = ((v64 as u64)).wrapping_mul(8u64);
		v71 = ld_u64(((cx.fp as u64).wrapping_add(14080).wrapping_add((v69 as u64))) as *const u8, iota(0), 48);
		v72 = add_r(v67, splat(40u32 as u32));
		v74 = i2061d8bd1c1fc671(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v72, a4, v64, v71);
		v75 = any(&v1);
		if v75 {
			v77 = v64.wrapping_add(1u32);
			if v75 {
				if ((v77 < 6u32)) {
					v64 = v77;
					continue 'l4;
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

/// `probe_val`, called.
pub(super) unsafe fn ib977e51696da9d32(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v28: i64;
	let mut v30: i64;
	let mut v33: i64;
	let mut v36: i64;
	'b5: {
		v2 = k;
		v12 = a0.wrapping_add(176u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		if ((v13 == 0u64)) {
			if ((a1 == 0u32)) {
				v33 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v30 = v33;
				break 'b5;
			} else {
				v36 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v30 = v36;
				break 'b5;
			}
		} else {
			v18 = (((v12 as u64)) as *const u64).read_unaligned();
			v20 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
			v22 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
			v28 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v18, v20, ((((v22.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `merge_ranks`'s chunk of every lane.
pub(super) unsafe fn ib997f7103369715d(cx: Cx) {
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
	i1f7c444398070ad4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_ranks`'s chunk of every lane.
pub(super) unsafe fn ib9eaa6e7dbae9085(cx: Cx) {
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
	i27c76e05c0b19d93(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `room_of_room_of`'s chunk of every lane.
pub(super) unsafe fn ibaacfefa372321d5(cx: Cx) {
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
	i4d978dec2e29305f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_ranges_inner`, called.
pub(super) unsafe fn ibab835b44245bfb1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v183: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(99840);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v110 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v64, v67, false);
				v112 = fla((cx.fp as u64).wrapping_add(102400), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(102400), &v97, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v97, 208);
				v115 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v117);
				v119 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v120 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v121 = fla((cx.fp as u64).wrapping_add(35328), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v118, v120);
				v123 = fla((cx.fp as u64).wrapping_add(86016), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(86016), &v97, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v97, 64);
				v126 = (((v116 as u64)) as *const u32).read_unaligned();
				v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v126);
				v128 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v130 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v130);
				v132 = fla((cx.fp as u64).wrapping_add(82944), 64);
				cpyb((cx.fp as u64).wrapping_add(82944), (cx.fp as u64).wrapping_add(33280), &v97, 64);
				v134 = ld_u64(((cx.fp as u64).wrapping_add(82944)) as *const u8, iota(0), 64);
				v136 = lda_u32(add64(v134, splat64(4u64 as u64)), v97);
				v137 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ida86d00ae91b14a1(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, splat64(v131 as u64), v109, v136);
				v139 = fla((cx.fp as u64).wrapping_add(108544), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(108544), &v97, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v97, 104);
				v142 = fla((cx.fp as u64).wrapping_add(82944), 208);
				cpyb((cx.fp as u64).wrapping_add(82944), (cx.fp as u64).wrapping_add(19968), &v97, 208);
				v144 = fla((cx.fp as u64).wrapping_add(83128), 208);
				v145 = ld_u64(((cx.fp as u64).wrapping_add(83128)) as *const u8, iota(0), 208);
				v147 = lda_u32(add64(v145, splat64(0u64 as u64)), v97);
				v150 = clt_r(v78, add_r(v147, splat(8u32 as u32)));
				v151 = and_r(v97, v150);
				v152 = any(&v151);
				if v152 {
					v155 = fla((cx.fp as u64).wrapping_add(44288), 280);
					id9ae458b26fb7cc8(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v151, v109, splat64(v127 as u64));
					v157 = fla((cx.fp as u64).wrapping_add(107008), 280);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(107008), &v151, 280);
					i7fac6051d19cfd66(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v151, splat64(v127 as u64), v128, v155, v78);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v162 = fla((cx.fp as u64).wrapping_add(53248), 216);
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
			v164 = fla((cx.fp as u64).wrapping_add(98304), 216);
			cpyb((cx.fp as u64).wrapping_add(53248), (cx.fp as u64).wrapping_add(98304), &v97, 216);
			v166 = ld_u32(((cx.fp as u64).wrapping_add(53248)) as *const u8, iota(0), 216);
			v167 = fla((cx.fp as u64).wrapping_add(60160), 216);
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
			cpyb((cx.fp as u64).wrapping_add(60160), (cx.fp as u64).wrapping_add(98304), &v97, 216);
			v171 = ld_u32(((cx.fp as u64).wrapping_add(60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v172 = add_r(v166, v171);
			cpyb((cx.fp as u64).wrapping_add(82944), (cx.fp as u64).wrapping_add(33280), &v97, 64);
			v174 = ld_u64(((cx.fp as u64).wrapping_add(82944)) as *const u8, iota(0), 64);
			v176 = lda_u32(add64(v174, splat64(4u64 as u64)), v97);
			v179 = clt_r(v78, mul_r(v172, v176));
			v180 = and_r(v97, v179);
			v181 = any(&v180);
			if v181 {
				v183 = fla((cx.fp as u64).wrapping_add(67072), 472);
				ie9f3a09ff38754a3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v180, v109, splat64(v127 as u64));
				v185 = fla((cx.fp as u64).wrapping_add(119808), 472);
				cpyb((cx.fp as u64).wrapping_add(67072), (cx.fp as u64).wrapping_add(119808), &v180, 472);
				v187 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v188 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v189 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v190 = fla((cx.fp as u64).wrapping_add(37660), 104);
				v191 = ld_u32(((cx.fp as u64).wrapping_add(37660)) as *const u8, iota(0), 104);
				v193 = lda_u32(add64(v187, splat64(36u64 as u64)), v180);
				v195 = cne_r(v193, splat(0u32 as u32));
				v196 = bic_r(v180, v195);
				i15a311b854056cae(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v180, splat64(v127 as u64), v128, v183, bsl_r(v196, v189, v191), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `probe_cmp`, called.
pub(super) unsafe fn ibb017ccf276e1549(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v14: i32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v52: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v78: R<2>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = 0i32;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			(v32, v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v8 as u32), splat(v14 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v38 = any(&v32);
					if v38 {
						v46 = clt_r(v33, a3);
						v47 = and_r(v32, v46);
						v48 = any(&v47);
						if v48 {
							v52 = lda_u64(add64(a0, splat64(280u64 as u64)), v47);
							v58 = bsl_r(v47, and_r((lo::<2, 4>(shrv64(v52, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v33), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v34);
							v59 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a1, a2, v58);
							v60 = (words2(v33)[first(&v47) & 7] as u32);
							v61 = i37217a5e4e2ad607(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a0, v60);
							v63 = ne64(v59, v61);
							v64 = and_r(v47, v63);
							v66 = lt64s(v59, v61);
							v67 = and_r(v64, v66);
							v68 = bic_r(v64, v66);
							v70 = bsl_r(v68, splat((1i64 as i32) as u32), bsl_r(v67, splat((-1i64 as i32) as u32), v35));
							v71 = bsl_r(v64, v70, v36);
							v72 = orr_r(v37, v64);
							v73 = bic_r(v47, v72);
							v74 = any(&v73);
							if v74 {
								v78 = bsl_r(v73, add_r(v33, splat(1u32 as u32)), v33);
								(v32, v33, v34, v35, v36, v37) = (v73, v78, v58, v70, v71, v72);
								continue 'l3;
							} else {
								(v40, v41) = (v72, v71);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat((0i64 as i32) as u32), v41);
				v30 = v43;
				break 'b4;
			}
		} else {
			v28 = i27ba1b3dce016723(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, a3);
			v30 = v28;
			break 'b4;
		}
	}
	return v30;
}

