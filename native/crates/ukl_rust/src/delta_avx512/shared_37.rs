//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia956ddb367fc01fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v38: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v161: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v163: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v164: R<1>;
	let mut v119: bool;
	let mut v131: u32;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v195: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v129: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v299: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v282: bool;
	let mut v296: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<1>;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = ceq_r(a6, splat(4294967295u32 as u32));
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v33, 0u32, splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v49 = any(&v40);
					if v49 {
						v57 = add_r(a2, splat(8u32 as u32));
						v60 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v40, v57), 1);
						v61 = bsl_r(v40, v60, v42);
						v62 = clt_r(splat(v41 as u32), v61);
						v65 = and_r(v62, clt_r(v43, splat(2u32 as u32)));
						v66 = and_r(v40, v65);
						v67 = any(&v66);
						if v67 {
							'b14: {
								v70 = id1da2dcbad34314b(cx, fp.wrapping_add(35328), v66, v29, a3, v41);
								v71 = ceq_r(v70, splat(4294967295u32 as u32));
								v72 = v71;
								v73 = bic_r(v66, v72);
								v74 = any(&v73);
								if v74 {
									v81 = bsl_r(v73, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v41))) as u32)), v44);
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
											v113 = i8bca2e1fff50ba42(cx, fp.wrapping_add(35328), v99, a0, v29, a3, a4, a5, v41);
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
											v122 = i8bca2e1fff50ba42(cx, fp.wrapping_add(35328), v100, a0, v29, a3, a4, a5, v41);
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
								v131 = v41.wrapping_add(1u32);
								(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v109, v131, v61, v104, v90, v105, v106, v107, v108);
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
					v134 = fla((fp as u64).wrapping_add(10752), 352);
					v135 = fla((fp as u64).wrapping_add(22016), 352);
					i7a9be27d11920e0b(cx, fp.wrapping_add(35328), v33, a0, a6);
					v137 = fla((fp as u64).wrapping_add(52736), 352);
					cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(52736), &v33, 352);
					cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(22016), &v33, 352);
					v140 = fla((fp as u64).wrapping_add(11052), 352);
					stj_u32(v33, v51, |j| (((fp as u64).wrapping_add(11052)).wrapping_add(j as u64 * 352)) as *mut u8);
					v142 = fla((fp as u64).wrapping_add(11032), 352);
					v143 = cat_w(v52, R([vdupq_n_u32(0); 1]));
					stj_u64(v33, orr_r(v143, shl64(cat_w(v53, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11032)).wrapping_add(j as u64 * 352)) as *mut u8);
					v148 = fla((fp as u64).wrapping_add(11016), 352);
					stj_u64(v33, v54, |j| (((fp as u64).wrapping_add(11016)).wrapping_add(j as u64 * 352)) as *mut u8);
					v150 = fla((fp as u64).wrapping_add(11024), 352);
					stj_u64(v33, v55, |j| (((fp as u64).wrapping_add(11024)).wrapping_add(j as u64 * 352)) as *mut u8);
					v152 = i85411455be2e16af(cx, fp.wrapping_add(35328), v33, v134);
					(v155, v156, v157, v158, v159, v160) = (v33, v152, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
					'l15: loop {
						'b25: {
							v161 = any(&v155);
							if v161 {
								v167 = cne_r(v156, splat(4294967295u32 as u32));
								v168 = and_r(v155, v167);
								v169 = any(&v168);
								if v169 {
									'b34: {
										v173 = cge_r(v156, v157);
										v174 = and_r(v168, v173);
										v175 = bic_r(v168, v174);
										v176 = bic_r(v175, v32);
										v177 = any(&v176);
										if v177 {
											(v189, v190, v191, v192, v193, v194) = (v176, 0u32, v158, splat(if true { u32::MAX } else { 0 }), v159, v160);
											'l33: loop {
												'b42: {
													v195 = any(&v189);
													if v195 {
														v205 = add_r(a2, splat(8u32 as u32));
														v208 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v189, v205), 1);
														v209 = bsl_r(v189, v208, v191);
														v212 = and_r(clt_r(splat(v190 as u32), v209), v192);
														v213 = and_r(v189, v212);
														v214 = any(&v213);
														if v214 {
															'b45: {
																v221 = bsl_r(v213, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v190))) as u32)), v193);
																v224 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v213, v221), 1);
																v226 = ceq_r(v224, splat(3u32 as u32));
																v227 = and_r(v213, v226);
																v228 = bic_r(v213, v226);
																v229 = any(&v227);
																if v229 {
																	v232 = ifdfb38926da4d569(cx, fp.wrapping_add(35328), v227, a0, v29, a3, a6, v156, v190);
																	v233 = add_r(v221, splat(4u32 as u32));
																	v236 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v227, v233), 1);
																	v239 = i85187bef88904abd(cx, fp.wrapping_add(35328), v227, a0, v29, a3, a6, v156, and_r(R(core::array::from_fn(|r| vshlq_u32(v236.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v241 = bsl_r(v227, eq64(v232, v239), v192);
																	v244 = v241;
																	break 'b45;
																} else {
																	v244 = v192;
																	break 'b45;
																}
															}
															'b50: {
																v245 = any(&v228);
																if v245 {
																	'b51: {
																		v247 = ceq_r(v224, splat(4u32 as u32));
																		v250 = orr_r(v247, ceq_r(v224, splat(5u32 as u32)));
																		v251 = and_r(v228, v250);
																		v252 = bic_r(v228, v250);
																		v253 = any(&v251);
																		if v253 {
																			v261 = ifdfb38926da4d569(cx, fp.wrapping_add(35328), v251, a0, v29, a3, a6, v156, v190);
																			v262 = add_r(v221, splat(8u32 as u32));
																			v265 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v251, v262), 1);
																			v266 = cat_w(v265, R([vdupq_n_u32(0); 1]));
																			v267 = add_r(v221, splat(12u32 as u32));
																			v270 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v251, v267), 1);
																			v275 = bsl_w(v251, orr_r(v266, shl64(cat_w(v270, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v194);
																			v277 = bsl_r(v251, eq64(v261, v275), v244);
																			(v280, v281) = (v277, v275);
																			break 'b51;
																		} else {
																			(v280, v281) = (v244, v194);
																			break 'b51;
																		}
																	}
																	v282 = any(&v252);
																	if v282 {
																		v285 = ceq_r(v224, splat(1u32 as u32));
																		v286 = and_r(v252, v285);
																		v287 = any(&v286);
																		if v287 {
																			v290 = ifdfb38926da4d569(cx, fp.wrapping_add(35328), v286, a0, v29, a3, a6, v156, v190);
																			v291 = i8bca2e1fff50ba42(cx, fp.wrapping_add(35328), v286, a0, v29, a3, a4, a5, v190);
																			v293 = bsl_r(v286, eq64(v290, v291), v280);
																			(v256, v257) = (v293, v281);
																			break 'b50;
																		} else {
																			(v256, v257) = (v280, v281);
																			break 'b50;
																		}
																	} else {
																		(v256, v257) = (v280, v281);
																		break 'b50;
																	}
																} else {
																	(v256, v257) = (v244, v194);
																	break 'b50;
																}
															}
															v258 = bic_r(v213, v32);
															v259 = any(&v258);
															if v259 {
																v296 = v190.wrapping_add(1u32);
																(v189, v190, v191, v192, v193, v194) = (v258, v296, v209, v256, v221, v257);
																continue 'l33;
															} else {
																(v197, v198, v199, v200) = (v256, v209, v221, v257);
																break 'b42;
															}
														} else {
															(v197, v198, v199, v200) = (v192, v209, v193, v194);
															break 'b42;
														}
													} else {
														(v197, v198, v199, v200) = (v192, v191, v193, v194);
														break 'b42;
													}
												}
												v201 = v197;
												v202 = and_r(v176, v201);
												v203 = bsl_r(v202, v156, v157);
												(v182, v183, v184, v185) = (v203, v198, v199, v200);
												break 'b34;
											}
										} else {
											(v182, v183, v184, v185) = (v157, v158, v159, v160);
											break 'b34;
										}
									}
									v186 = bic_r(v168, v32);
									v187 = any(&v186);
									if v187 {
										v299 = i85411455be2e16af(cx, fp.wrapping_add(35328), v186, v134);
										(v155, v156, v157, v158, v159, v160) = (v186, v299, v182, v183, v184, v185);
										continue 'l15;
									} else {
										v163 = v182;
										break 'b25;
									}
								} else {
									v163 = v157;
									break 'b25;
								}
							} else {
								v163 = v157;
								break 'b25;
							}
						}
						v164 = bsl_r(v33, v163, splat(4294967295u32 as u32));
						v38 = v164;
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

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia95b764aa91dcda4(cx: Cx) {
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
	id3be5266f74ff3eb(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia974b80566959fe9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v111: u64;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: R<1>;
	v10 = k;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (fp as u64).wrapping_add(7936);
	v61 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(25088), v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = ibe6d247a837ab50d(cx, fp.wrapping_add(25088), v10, a5, a3, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v70 = iac6657bd4d719089(cx, fp.wrapping_add(25088), v10, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v87 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 != 0u32);
			if v88 {
				v95 = v88;
				break 'b5;
			} else {
				v92 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v93 = (v92 != 0u32);
				v95 = v93;
				break 'b5;
			}
		}
		if v95 {
			return ;
		} else {
			v98 = (fp as u64).wrapping_add(19712);
			v99 = v74.wrapping_add(24u64);
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v101 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v10, v60, v100);
			v103 = (((v74.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v104 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v10, v60, v103);
			v106 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v108 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v109 = (fp as u64).wrapping_add(21248);
			i5e8a8960bd849dd8(cx, fp.wrapping_add(25088), v10, v74, v101, v104, 8u32, v106, v108);
			v111 = (fp as u64).wrapping_add(28160);
			core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 48);
			core::ptr::copy((v109 as u64) as *const u8, (v98 as u64) as *mut u8, 48);
			v116 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(16u32) as u32), a28);
			v121 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v10, v123);
			v125 = bic_r(v10, v124);
			v126 = any(&v125);
			if v126 {
				v129 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v125, v60, v129);
				v132 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v125, v60, v132);
				v135 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v135 as u32), v116), splat(3u32 as u32))));
				v142 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v125, v139), 1);
				v143 = (((v77 as u64)) as *const u32).read_unaligned();
				v146 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v142.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
				v147 = and_r(v125, v146);
				v148 = orr_r(v124, v147);
				v149 = bic_r(v125, v148);
				v150 = any(&v149);
				if v150 {
					v153 = v74.wrapping_add(20u64);
					v154 = (((v153 as u64)) as *const u32).read_unaligned();
					v155 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v149, v60, v154);
					v156 = i8187ef3f3309d673(cx, fp.wrapping_add(25088), v149, v130, v155, v133, v116, v143, 5u32);
					v158 = ceq_r(v156, splat(4294967295u32 as u32));
					v159 = and_r(v149, v158);
					v160 = orr_r(v148, v159);
					v161 = bic_r(v149, v160);
					v162 = any(&v161);
					if v162 {
						'b16: {
							v165 = i1ff2f6f4e4167384(cx, fp.wrapping_add(25088), v161, v130, v133, v116, v143);
							v166 = v165;
							v167 = and_r(v161, v166);
							v168 = bic_r(v161, v166);
							v169 = any(&v167);
							if v169 {
								v173 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v174 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v167, v60, v173);
								v176 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v177 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v167, v60, v176);
								v178 = (((v153 as u64)) as *const u32).read_unaligned();
								v179 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v167, v60, v178);
								v180 = (((v99 as u64)) as *const u32).read_unaligned();
								v181 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v167, v60, v180);
								v183 = (((v74.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v184 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v167, v60, v183);
								v186 = ic170cdae5e905b3a(cx, fp.wrapping_add(25088), v167, v60, v130, v174, v177, v179, v181, v98, v133, v116, v156, 5u32, v184, and_r(v142, splat(268435455u32 as u32)));
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v189 = any(&v168);
						if v189 {
							v192 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v193 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v168, v60, v192);
							v195 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v196 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v168, v60, v195);
							v197 = (((v153 as u64)) as *const u32).read_unaligned();
							v198 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v168, v60, v197);
							v199 = (((v99 as u64)) as *const u32).read_unaligned();
							v200 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v168, v60, v199);
							v202 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v203 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v168, v60, v202);
							v205 = ic170cdae5e905b3a(cx, fp.wrapping_add(25088), v168, v60, v130, v193, v196, v198, v200, v98, v133, v116, v156, 5u32, v203, and_r(v142, splat(268435455u32 as u32)));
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
		}
	}
}

/// `wv_compare`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b09659d7a3c5dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9bb996234768ce7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v59: bool;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<1>;
	let mut v168: u32;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: u32;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v193: u32;
	let mut v194: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v282: u64;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v293: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v299: u32;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v318: u64;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v327: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v268: u32;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v435: u32;
	let mut v439: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v355: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v433: R<1>;
	let mut v387: u64;
	let mut v389: u64;
	let mut v391: u64;
	let mut v392: u64;
	let mut v393: u32;
	let mut v394: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v401: R<1>;
	let mut v403: R<2>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	v16 = k;
	v46 = 0u32;
	v48 = R([vdupq_n_u32(0); 1]);
	v59 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(33280), v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ibe6d247a837ab50d(cx, fp.wrapping_add(33280), v16, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = iac6657bd4d719089(cx, fp.wrapping_add(33280), v16, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v103 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v104 = (v103 != 0u32);
			if v104 {
				v111 = v104;
				break 'b5;
			} else {
				v108 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v109 = (v108 != 0u32);
				v111 = v109;
				break 'b5;
			}
		}
		if v111 {
			return ;
		} else {
			v116 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(16u32) as u32), a28);
			v121 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v16, v123);
			v125 = bic_r(v16, v124);
			v126 = any(&v125);
			if v126 {
				v129 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ifb8ac3a607b61b54(cx, fp.wrapping_add(33280), v125, v76, v129);
				v132 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb8ac3a607b61b54(cx, fp.wrapping_add(33280), v125, v76, v132);
				v135 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb8ac3a607b61b54(cx, fp.wrapping_add(33280), v125, v76, v135);
				v138 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v139 = ifb8ac3a607b61b54(cx, fp.wrapping_add(33280), v125, v76, v138);
				v141 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = ifb8ac3a607b61b54(cx, fp.wrapping_add(33280), v125, v76, v141);
				v144 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb8ac3a607b61b54(cx, fp.wrapping_add(33280), v125, v76, v144);
				v146 = v142.wrapping_add(324u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v116), splat(3u32 as u32))));
				v154 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v125, v151), 1);
				v157 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v158 = and_r(v125, v157);
				v159 = orr_r(v124, v158);
				v160 = bic_r(v125, v159);
				v161 = any(&v160);
				if v161 {
					'b16: {
						v164 = (((v93 as u64)) as *const u32).read_unaligned();
						v166 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = i9e5e08f33552e506(cx, fp.wrapping_add(33280), v160, v130, v139, v142, v116, v164);
						v168 = (((v146 as u64)) as *const u32).read_unaligned();
						v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v168 as u32), v116), splat(0u32 as u32))));
						v175 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v172), 1);
						v176 = i87f6cc60ea8e3fa5(cx, fp.wrapping_add(33280), v160, v130, v175, v164);
						v178 = (((v145.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v179 = v178.wrapping_sub(1u32);
						v180 = (fp as u64).wrapping_add(22784);
						v182 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v183 = ifb8ac3a607b61b54(cx, fp.wrapping_add(33280), v160, v76, v182);
						v185 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v186 = ifb8ac3a607b61b54(cx, fp.wrapping_add(33280), v160, v76, v185);
						v187 = (fp as u64).wrapping_add(24320);
						i5e8a8960bd849dd8(cx, fp.wrapping_add(33280), v160, v90, v183, v186, 5u32, v166, 2u32);
						v189 = (fp as u64).wrapping_add(36352);
						core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 48);
						core::ptr::copy((v187 as u64) as *const u8, (v180 as u64) as *mut u8, 48);
						v193 = (((v187.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v194 = (((v146 as u64)) as *const u32).read_unaligned();
						v198 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v194 as u32), v116), splat(2u32 as u32))));
						v201 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v198), 1);
						v202 = v201;
						v203 = ia1cd1c762ee7e78c(cx, fp.wrapping_add(33280), v160, v130, v139, v142, v116, v164);
						v204 = cne_r(v203, splat(4294967295u32 as u32));
						v205 = i9f1795f569ebe55a(cx, fp.wrapping_add(33280), v160, v130, v139, v142, v116, v164, v166);
						v206 = if36eab2e6b9e5d93(cx, fp.wrapping_add(33280), v160, v76, v130, v133, v136, v139, v180, v142, v116, v176, v205);
						v207 = and_r(v206, splat(v179 as u32));
						if v161 {
							if ((0u32 <= v179)) {
								(v210, v211, v212, v213, v214, v215) = (v160, v207, splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v216 = v145.wrapping_add(384u64);
										v217 = mul_r(splat(16u32 as u32), v211);
										v219 = add64(splat64(v216 as u64), cat_w(v217, R([vdupq_n_u32(0); 1])));
										v220 = { let a = at(0u64.wrapping_add((v216 as u64)), v217, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v210); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v221 = bsl_r(v210, v220, v212);
										v223 = ceq_r(v221, splat(0u32 as u32));
										v224 = and_r(v210, v223);
										v225 = any(&v224);
										if v225 {
											v236 = { let a = at(0u64.wrapping_add((v216 as u64)), v217, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v116, splat(1u32 as u32))); let b = bits(&v224); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v237 = bsl_r(v224, v236, v221);
											v240 = v237;
											break 'b24;
										} else {
											v240 = v221;
											break 'b24;
										}
									}
									'b30: {
										v242 = ceq_r(v240, splat(0u32 as u32));
										v243 = and_r(v210, v242);
										v244 = bsl_r(v243, splat(if true { u32::MAX } else { 0 }), v213);
										v245 = orr_r(v214, v243);
										v246 = bic_r(v210, v245);
										v247 = bic_r(v246, v159);
										v248 = any(&v247);
										if v248 {
											v251 = idf9cdea9673a6a46(cx, fp.wrapping_add(33280), v247, v76, v130, v133, v136, v139, v180, v142, v116, v176, v205, sub_r(v240, splat(1u32 as u32)), v164, v166);
											v252 = v251;
											v253 = and_r(v247, v252);
											v254 = orr_r(v245, v253);
											v255 = bic_r(v247, v254);
											v256 = bic_r(v255, v159);
											v259 = bsl_r(v256, and_r(add_r(v211, splat(1u32 as u32)), splat(v179 as u32)), v211);
											(v262, v263) = (v254, v259);
											break 'b30;
										} else {
											(v262, v263) = (v245, v211);
											break 'b30;
										}
									}
									v264 = bic_r(v210, v262);
									v265 = bic_r(v264, v159);
									v266 = any(&v265);
									if v266 {
										v268 = v215.wrapping_add(1u32);
										if v266 {
											if ((v268 <= v179)) {
												(v210, v211, v212, v213, v214, v215) = (v265, v263, v221, v244, v262, v268);
												continue 'l17;
											} else {
												(v227, v228) = (v263, v244);
												break 'b16;
											}
										} else {
											(v227, v228) = (v263, v244);
											break 'b16;
										}
									} else {
										(v227, v228) = (v263, v244);
										break 'b16;
									}
								}
							} else {
								(v227, v228) = (v207, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v227, v228) = (v207, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v161 {
						'b25: {
							v276 = v204;
							v277 = and_r(v160, v276);
							v278 = bic_r(v160, v276);
							v279 = any(&v277);
							if v279 {
								v282 = v145.wrapping_add(384u64);
								v285 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v227), splat(1u32 as u32)));
								v287 = add64(splat64(v282 as u64), cat_w(v285, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v282 as u64)), v285, 1); let xs = words1(v202); let ys = [0; 16]; let b = bits(&v277); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v292 = v228;
								break 'b25;
							} else {
								v292 = splat(if v59 { u32::MAX } else { 0 });
								break 'b25;
							}
						}
						'b33: {
							v293 = any(&v278);
							if v293 {
								'b36: {
									v295 = and_r(v205, splat(2147483647u32 as u32));
									v297 = add_r(splat(v166.wrapping_mul(8u32) as u32), v295);
									v299 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v302 = add_r(add_r(splat(v299 as u32), mul_r(splat(128u32 as u32), v297)), splat(8u32 as u32));
									v305 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v278, v302), 1);
									v306 = cne_r(v305, splat(0u32 as u32));
									v307 = v306;
									v308 = and_r(v278, v307);
									v309 = any(&v308);
									if v309 {
										v318 = v145.wrapping_add(384u64);
										v321 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v227), splat(2u32 as u32)));
										v323 = add64(splat64(v318 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
										v324 = ie6f652c52938f131(cx, fp.wrapping_add(33280), v308, v76, v130, v139, v180, v142, v116);
										{ let a = at(0u64.wrapping_add((v318 as u64)), v321, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v324)))); let ys = [0; 16]; let b = bits(&v308); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b36;
									} else {
										break 'b36;
									}
								}
								v331 = ceq_r(v228, R([vdupq_n_u32(0); 1]));
								v332 = and_r(v278, v331);
								v333 = bic_r(v278, v331);
								v334 = bsl_r(v332, splat(if false { u32::MAX } else { 0 }), v292);
								v335 = any(&v333);
								if v335 {
									'b49: {
										v339 = and_r(v306, splat(if ((v193 != 0u32)) { u32::MAX } else { 0 }));
										v340 = and_r(v333, v339);
										v341 = bic_r(v333, v339);
										v342 = any(&v340);
										if v342 {
											'b50: {
												v345 = fla((fp as u64).wrapping_add(27904), 128);
												v346 = i574b79267339cc28(cx, fp.wrapping_add(33280), v340, v76, v130, v133, v136, v139, v180, v142, v116, v176, v345);
												v347 = i419a66bc3c0ce2b2(cx, fp.wrapping_add(33280), v340, v76, v139, v180, v295, v345, v346);
												v348 = cne_r(v167, splat(4294967295u32 as u32));
												v349 = v348;
												v350 = and_r(v340, v349);
												v351 = any(&v350);
												if v351 {
													v357 = i4c8d3bc3cd31c003(cx, fp.wrapping_add(33280), v350, v76, v130, v133, v136, v139, v180, v142, v116, v176, v167);
													v359 = bsl_r(v350, cne_r(v357, splat(4294967295u32 as u32)), v348);
													v362 = v359;
													break 'b50;
												} else {
													v362 = v348;
													break 'b50;
												}
											}
											v364 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v202.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v365 = and_r(v340, v364);
											v366 = bic_r(v340, v364);
											v367 = ceq_r(v347, splat(0u32 as u32));
											v369 = bsl_r(v365, and_r(v367, v362), v334);
											v370 = any(&v366);
											if v370 {
												v372 = v367;
												v373 = and_r(v366, v372);
												v374 = bic_r(v366, v372);
												v376 = bsl_r(v373, ceq_r(v362, R([vdupq_n_u32(0); 1])), v369);
												v377 = any(&v374);
												if v377 {
													'b62: {
														v381 = ceq_r(and_r(v347, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v382 = v381;
														v383 = and_r(v374, v382);
														v384 = any(&v383);
														if v384 {
															v387 = (fp as u64).wrapping_add(33280);
															core::ptr::copy((v76 as u64) as *const u8, (v387 as u64) as *mut u8, 176);
															v389 = (fp as u64).wrapping_add(38912);
															core::ptr::copy((v180 as u64) as *const u8, (v389 as u64) as *mut u8, 48);
															v391 = (((v389 as u64)) as *const u64).read_unaligned();
															v392 = (fp as u64).wrapping_add(38936);
															v393 = (((v392 as u64)) as *const u32).read_unaligned();
															v394 = add_r(splat(v393 as u32), v295);
															v398 = ldg_u32_o((0u64.wrapping_add((v391 as u64))) as *const u8, ix_on(v383, v394), 4);
															v399 = ib79f82d60b64de57(cx, fp.wrapping_add(41472), v383, v387, v398);
															v401 = sub_r(and_r(v347, splat(268435455u32 as u32)), splat(1u32 as u32));
															v403 = lda_u64_o(add64(v399, splat64(600u64 as u64)), v383);
															v409 = lda_u32_o(add64(v399, add64(v403, cat_w(mul_r(splat(4u32 as u32), v401), R([vdupq_n_u32(0); 1])))), v383);
															v411 = bsl_r(v383, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v409.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v381);
															v414 = v411;
															break 'b62;
														} else {
															v414 = v381;
															break 'b62;
														}
													}
													v415 = bsl_r(v374, v414, v376);
													v354 = v415;
													break 'b49;
												} else {
													v354 = v376;
													break 'b49;
												}
											} else {
												v354 = v369;
												break 'b49;
											}
										} else {
											v354 = v334;
											break 'b49;
										}
									}
									v355 = any(&v341);
									if v355 {
										'b59: {
											v417 = ceq_r(v167, splat(4294967295u32 as u32));
											v418 = v417;
											v419 = bic_r(v341, v418);
											v420 = any(&v419);
											if v420 {
												v423 = i4c8d3bc3cd31c003(cx, fp.wrapping_add(33280), v419, v76, v130, v133, v136, v139, v180, v142, v116, v176, v167);
												v424 = cne_r(v423, splat(4294967295u32 as u32));
												v425 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v202.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v426 = and_r(v424, splat(1));
												v429 = bsl_r(v419, ceq_r(v426, and_r(v425, splat(1))), v417);
												v432 = v429;
												break 'b59;
											} else {
												v432 = v417;
												break 'b59;
											}
										}
										v433 = bsl_r(v341, v432, v354);
										v312 = v433;
										break 'b33;
									} else {
										v312 = v354;
										break 'b33;
									}
								} else {
									v312 = v334;
									break 'b33;
								}
							} else {
								v312 = v292;
								break 'b33;
							}
						}
						v314 = ceq_r(v312, R([vdupq_n_u32(0); 1]));
						v315 = and_r(v160, v314);
						v316 = any(&v315);
						if v316 {
							v435 = (((v146 as u64)) as *const u32).read_unaligned();
							v439 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v435 as u32), v116), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v142 as u64))) as *mut u8, v439, 1, v315, splat(1879048191u32 as u32));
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
		}
	}
}

/// `merge_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9be2716c408a3dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i9669d6ed81a21f95(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_sk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9c5b16cb7ded2e8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = i897101ba1ce75b4a(cx, fp.wrapping_add(17408), v0, a0, v6, a1);
	v8 = fla((fp as u64).wrapping_add(14080), 80);
	i0fb6a01d49108bcc(cx, fp.wrapping_add(17408), v0, a0, v7);
	v10 = fla((fp as u64).wrapping_add(26112), 80);
	cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v0, 80);
	v12 = i2d34457fe18b1ecb(cx, fp.wrapping_add(17408), v0, v8, a1, splat(2u32 as u32));
	return v12;
}

/// `phase_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9f0b0158623d5fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (fp as u64).wrapping_add(9984);
				i01b005a650a63131(cx, fp.wrapping_add(18432), v15, a0, a2);
				v38 = (fp as u64).wrapping_add(35328);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 240);
				v40 = i5f97b0cd2e68171c(cx, fp.wrapping_add(18432), v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = ifb8ac3a607b61b54(cx, fp.wrapping_add(18432), v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = i8911c92ecc5f397c(cx, fp.wrapping_add(18432), v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned(((v110 as u64)));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `order_rank_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa022fd877cd01ec(cx: Cx) {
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
	ie368ba41f4fbf021(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa38cd02d1d79620(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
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
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ibe6d247a837ab50d(cx, fp.wrapping_add(20480), v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = iac6657bd4d719089(cx, fp.wrapping_add(20480), v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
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
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(8u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v118 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					ieb7b9a293100fd50(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9370bba299e94a4e(cx, fp.wrapping_add(20480), v102, v121, v125);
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

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa4023b82accdd2e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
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
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ldg_u32_o((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = ib2a69ba8524e02f1(cx, fp.wrapping_add(8704), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i3e4099f31a9eb4a8(cx, fp.wrapping_add(10240), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa6b0609b2259934(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i79060921bfbe4ec3(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf08027ea8b0227(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(56320), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ibe6d247a837ab50d(cx, fp.wrapping_add(56320), v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = iac6657bd4d719089(cx, fp.wrapping_add(56320), v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (fp as u64).wrapping_add(19968);
				v102 = (fp as u64).wrapping_add(26624);
				iebc0905816ff92cb(cx, fp.wrapping_add(56320), v98, v49, v63, v66, false);
				v104 = (fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ifb8ac3a607b61b54(cx, fp.wrapping_add(56320), v98, v49, v111);
				v113 = (fp as u64).wrapping_add(35328);
				ib6f89b729b1e0310(cx, fp.wrapping_add(56320), v98, v112, v108);
				v115 = (fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = ifb8ac3a607b61b54(cx, fp.wrapping_add(56320), v98, v49, v118);
				v120 = (fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = ifb8ac3a607b61b54(cx, fp.wrapping_add(56320), v98, v49, v122);
				v124 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (fp as u64).wrapping_add(40960);
				i1d79a193ccc6d78c(cx, fp.wrapping_add(56320), v98, v123, v101, v128);
				v131 = (fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (fp as u64).wrapping_add(44288);
				i4eb4fe002a109f30(cx, fp.wrapping_add(56320), v98, v101, v109, v119, v120);
				v136 = (fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				i58ecac4a1d0e6c85(cx, fp.wrapping_add(56320), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab06cae500d6dce5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i596cfacefb1c2e6f(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab08f3b5a6574bc5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: bool;
	let mut v128: u64;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u64;
	let mut v139: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(21504), v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ibe6d247a837ab50d(cx, fp.wrapping_add(21504), v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = iac6657bd4d719089(cx, fp.wrapping_add(21504), v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v15, v105);
			v107 = bic_r(v15, v106);
			v108 = any(&v107);
			if v108 {
				v111 = cne_r(v98, splat(0u32 as u32));
				v112 = and_r(v107, v111);
				v113 = orr_r(v106, v112);
				v114 = bic_r(v107, v113);
				v115 = any(&v114);
				if v115 {
					'b14: {
						v119 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v120 = ifb8ac3a607b61b54(cx, fp.wrapping_add(21504), v114, v58, v119);
						v121 = (((v75 as u64)) as *const u64).read_unaligned();
						v122 = v120.wrapping_add(336u64);
						v123 = (((v122 as u64)) as *const u64).read_unaligned();
						v124 = (v123 == 0u64);
						if v124 {
							v128 = (((v120.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v129 = (v128 == v121);
							v132 = v129;
							break 'b14;
						} else {
							v132 = v124;
							break 'b14;
						}
					}
					'b17: {
						(((v120.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v135 = v120.wrapping_add(344u64);
						if v132 {
							v139 = 1u32;
							break 'b17;
						} else {
							v139 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v135 as u64)) as *mut u64).write_unaligned(((v139 as u64)));
						if ((!v132)) {
							(((v120.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v122 as u64)) as *mut u64).write_unaligned(1u64);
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

/// `wv_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab1370d06fada8ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: i64;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: i64;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v266: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v253: R<2>;
	let mut v260: R<1>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v249: R<1>;
	let mut v251: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = add64(a1, splat64(16u64 as u64));
			v40 = lda_u64(v39, v38);
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v47 = lda_u32_o(add64(v40, cat_w(bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v38);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 1])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = idd7b2ce772953ddf(cx, fp.wrapping_add(3584), v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 1])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = add64(a1, splat64(8u64 as u64));
							v91 = lda_u64(v90, v86);
							v92 = add64(a1, splat64(32u64 as u64));
							v93 = lda_u64(v90, v86);
							v94 = id4509361f726e9a8(cx, fp.wrapping_add(2560), v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 1])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = add64(a1, splat64(8u64 as u64));
								v113 = lda_u64(v112, v108);
								v114 = add64(a1, splat64(32u64 as u64));
								v115 = lda_u64(v112, v108);
								v116 = i1a8a124c762371d7(cx, fp.wrapping_add(2560), v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 1])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = i0af49d0d82e32919(cx, fp.wrapping_add(2560), v132, a1, a4);
									v138 = ceq_r(v136, splat(4294967295u32 as u32));
									v139 = bic_r(v132, v138);
									v140 = ((-1i64 as i32) as i64);
									v143 = bsl_w(v132, bsl_w(v139, cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(v140 as u64)), v123);
									v144 = orr_r(v122, v132);
									(v147, v148) = (v144, v143);
									break 'b23;
								} else {
									(v147, v148) = (v122, v123);
									break 'b23;
								}
							}
							v149 = bic_r(v124, v147);
							v150 = any(&v149);
							if v150 {
								'b28: {
									v153 = and_r(v127, v58);
									v154 = and_r(v149, v153);
									v155 = any(&v154);
									if v155 {
										v158 = idd7b2ce772953ddf(cx, fp.wrapping_add(3584), v154, a1, a4);
										v164 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v158, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v167 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v164), 1);
										v169 = bsl_w(v154, cat_w(v167, R([vdupq_n_u32(0); 1])), v148);
										v170 = orr_r(v147, v154);
										(v173, v174) = (v170, v169);
										break 'b28;
									} else {
										(v173, v174) = (v147, v148);
										break 'b28;
									}
								}
								v175 = bic_r(v149, v173);
								v176 = any(&v175);
								if v176 {
									'b35: {
										v179 = and_r(v128, v83);
										v180 = and_r(v175, v179);
										v181 = any(&v180);
										if v181 {
											'b36: {
												v184 = i0af49d0d82e32919(cx, fp.wrapping_add(2560), v180, a1, a4);
												v186 = ceq_r(v184, splat(4294967295u32 as u32));
												v187 = bic_r(v180, v186);
												v188 = ((-1i64 as i32) as i64);
												v189 = any(&v187);
												if v189 {
													v197 = ifafaf875f8a85319(cx, fp.wrapping_add(2560), v187, a1, v184, a4);
													v198 = bsl_w(v187, v197, splat64(v188 as u64));
													v201 = v198;
													break 'b36;
												} else {
													v201 = splat64(v188 as u64);
													break 'b36;
												}
											}
											v202 = bsl_w(v180, v201, v174);
											v203 = orr_r(v173, v180);
											(v192, v193) = (v203, v202);
											break 'b35;
										} else {
											(v192, v193) = (v173, v174);
											break 'b35;
										}
									}
									v194 = bic_r(v175, v192);
									v195 = any(&v194);
									if v195 {
										'b41: {
											v207 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v208 = and_r(v194, v207);
											v209 = any(&v208);
											if v209 {
												v212 = lda_u64(v39, v208);
												v217 = lda_u32_o(add64(v212, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v208);
												v219 = bsl_w(v208, cat_w(v217, R([vdupq_n_u32(0); 1])), v193);
												v220 = orr_r(v192, v208);
												(v223, v224) = (v220, v219);
												break 'b41;
											} else {
												(v223, v224) = (v192, v193);
												break 'b41;
											}
										}
										v225 = bic_r(v194, v223);
										v226 = any(&v225);
										if v226 {
											'b48: {
												v230 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v231 = and_r(v225, v230);
												v232 = any(&v231);
												if v232 {
													v235 = fla((fp as u64).wrapping_add(1536), 4);
													v266 = (fp as u64).wrapping_add(1536);
													{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v231, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v231, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
													v237 = i5a9e52e6b6fef520(cx, fp.wrapping_add(2560), v231, a1, a4, v266);
													v238 = v237;
													v239 = and_r(v231, v238);
													v240 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
													v241 = bsl_w(v239, v240, v224);
													v242 = orr_r(v223, v239);
													v243 = bic_r(v231, v242);
													v244 = any(&v243);
													if v244 {
														v253 = lda_u64(v39, v243);
														v260 = lda_u32_o(add64(v253, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v243);
														v262 = bsl_w(v243, cat_w(v260, R([vdupq_n_u32(0); 1])), v241);
														v263 = orr_r(v242, v243);
														(v247, v248) = (v263, v262);
														break 'b48;
													} else {
														(v247, v248) = (v242, v241);
														break 'b48;
													}
												} else {
													(v247, v248) = (v223, v224);
													break 'b48;
												}
											}
											v249 = bic_r(v225, v247);
											v251 = bsl_w(v249, cat_w(a4, R([vdupq_n_u32(0); 1])), v248);
											v55 = v251;
											break 'b5;
										} else {
											v55 = v224;
											break 'b5;
										}
									} else {
										v55 = v193;
										break 'b5;
									}
								} else {
									v55 = v174;
									break 'b5;
								}
							} else {
								v55 = v148;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab1cf80e90a924a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i897101ba1ce75b4a(cx, fp.wrapping_add(17408), v16, a0, a1, a2);
				v22 = fla((fp as u64).wrapping_add(14080), 80);
				i0fb6a01d49108bcc(cx, fp.wrapping_add(17408), v16, a0, v21);
				v24 = fla((fp as u64).wrapping_add(26112), 80);
				cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i2d34457fe18b1ecb(cx, fp.wrapping_add(17408), v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = ifd25853bdc49a619(cx, fp.wrapping_add(7680), v16, a3, a4, v17);
				v30 = ne64(v27, v28);
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac6657bd4d719089(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac80ffd84f350ec2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = a3;
		v10 = and_r(v1, v9);
		v11 = lda_u32(a1, v10);
		v14 = and_r(a3, ceq_r(v11, splat(0u32 as u32)));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = lda_u32(add64(a1, splat64(16u64 as u64)), v15);
			v22 = ifb95d5685e3a048b(cx, fp.wrapping_add(13312), v15, a0, add_r(v20, splat(a2 as u32)), 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v25);
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacdc34e337878d72(cx: Cx) {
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
	i9d0bfe5b24994924(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

