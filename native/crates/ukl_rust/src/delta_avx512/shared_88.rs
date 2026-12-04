//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id57bea7d6d4ee0c5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i4d6b80304aa19a4b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ie777120449ec9160(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5a5fb53ecaf958e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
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
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v74: R<1>;
	let mut v149: R<1>;
	let mut v191: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v151: u32;
	let mut v156: u64;
	let mut v157: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v94: R<1>;
	let mut v152: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v100: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v170: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v106: bool;
	let mut v102: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v220: R<2>;
	let mut v224: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v226: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v234: bool;
	let mut v301: bool;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: u64;
	let mut v112: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v228: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v134: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v251: R<1>;
	let mut v318: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v257: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v368: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v324: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v263: bool;
	let mut v259: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v370: u32;
	let mut v375: R<1>;
	let mut v377: u64;
	let mut v378: R<1>;
	let mut v330: bool;
	let mut v326: R<1>;
	let mut v362: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: u64;
	let mut v269: R<1>;
	let mut v391: u32;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: u64;
	let mut v336: R<1>;
	let mut v291: R<1>;
	let mut v358: R<1>;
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
									v60 = fla(cx.fp as u64 + 7680, 352);
									v61 = fla(cx.fp as u64 + 18944, 352);
									i19c46680895d6e21(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v39, a0, a1, a2, a3, a5);
									v63 = fla(cx.fp as u64 + 60928, 352);
									cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 60928), &v39, 352);
									cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 18944), &v39, 352);
									v66 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v39, v60);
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
														v85 = idaa0328eb9a075d3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v81, splat64(a0 as u64), a1, v70, splat64(a2 as u64), a3, a5);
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
																					v127 = ib7a3d9e88b6ed40a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v122, a0, a1, v70, v105);
																					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v122, splat64(a6 as u64), v126, v105, v127);
																					v129 = bic_r(v122, v28);
																					v130 = any(&v129);
																					if v130 {
																						v134 = bsl_r(v129, add_r(v105, splat(1u32 as u32)), v105);
																						(v104, v105) = (v129, v134);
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
																		ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v108, splat64(a6 as u64), v109, splat((-1i64 as i32) as u32));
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
														v137 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v95, v60);
														v138 = bsl_r(v95, v137, v70);
														(v69, v70, v71) = (v95, v138, v94);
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
										v151 = 0u32;
										'l39: loop {
											v152 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v50, splat64(a2 as u64), a3, splat(v151 as u32));
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v50, splat64(a6 as u64), a7, splat(v151 as u32), v152);
											if v51 {
												v170 = v151.wrapping_add(1u32);
												if v51 {
													if ((v170 < a4)) {
														v151 = v170;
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
							v156 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v157 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v157); stj_u32(v50, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v156 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i0455d095f42686bc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v149 = bsl_r(v50, splat(1u32 as u32), v49);
					v43 = v149;
					break 'b5;
				} else {
					if v51 {
						v178 = fla(cx.fp as u64 + 7424, 352);
						v179 = fla(cx.fp as u64 + 18688, 352);
						i19c46680895d6e21(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v50, a0, a1, a2, a3, a5);
						v181 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 18688), (cx.fp as u64 + 60928), &v50, 352);
						cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 18688), &v50, 352);
						v184 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v50, v178);
						(v187, v188, v189, v190) = (v50, v184, v49, v48);
						'l28: loop {
							'b42: {
								v191 = any(&v187);
								if v191 {
									v199 = cne_r(v188, splat(4294967295u32 as u32));
									v200 = and_r(v187, v199);
									v201 = any(&v200);
									if v201 {
										v204 = idaa0328eb9a075d3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v200, splat64(a0 as u64), a1, v188, splat64(a2 as u64), a3, a4);
										v205 = v204;
										v206 = and_r(v200, v205);
										v207 = bsl_r(v206, splat(0u32 as u32), v189);
										v208 = orr_r(v190, v206);
										v209 = bic_r(v200, v208);
										v210 = any(&v209);
										if v210 {
											v213 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v209, v178);
											v214 = bsl_r(v209, v213, v188);
											(v187, v188, v189, v190) = (v209, v214, v207, v208);
											continue 'l28;
										} else {
											(v193, v194) = (v208, v207);
											break 'b42;
										}
									} else {
										(v193, v194) = (v190, v189);
										break 'b42;
									}
								} else {
									(v193, v194) = (v190, v189);
									break 'b42;
								}
							}
							v195 = bic_r(v50, v193);
							v196 = any(&v195);
							if v196 {
								'b77: {
									if ((a5 > 0u32)) {
										v220 = fla(cx.fp as u64 + 30208, 352);
										i19c46680895d6e21(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v195, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 60928), &v195, 352);
										cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 30208), &v195, 352);
										v224 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v195, v178);
										(v231, v232, v233) = (v195, v224, splat(0u32 as u32));
										'l64: loop {
											v234 = any(&v231);
											if v234 {
												v237 = cne_r(v232, splat(4294967295u32 as u32));
												v238 = and_r(v231, v237);
												v239 = any(&v238);
												if v239 {
													'b88: {
														v242 = idaa0328eb9a075d3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v238, splat64(a0 as u64), a1, v232, splat64(a2 as u64), a3, a5);
														v243 = v242;
														v244 = and_r(v238, v243);
														v245 = any(&v244);
														if v245 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v261, v262) = (v244, splat(0u32 as u32));
																	'l95: loop {
																		'b113: {
																			v263 = any(&v261);
																			if v263 {
																				v278 = clt_r(v262, splat(a4 as u32));
																				v279 = and_r(v261, v278);
																				v280 = any(&v279);
																				if v280 {
																					v283 = add_r(a7, v233);
																					v284 = ib7a3d9e88b6ed40a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v279, a0, a1, v232, v262);
																					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v279, splat64(a6 as u64), v283, v262, v284);
																					v286 = bic_r(v279, v193);
																					v287 = any(&v286);
																					if v287 {
																						v291 = bsl_r(v286, add_r(v262, splat(1u32 as u32)), v262);
																						(v261, v262) = (v286, v291);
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
																		v265 = bic_r(v244, v193);
																		v266 = add_r(a7, v233);
																		v268 = (((base_on(&v265, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v269 = mul_r(splat(4u32 as u32), v266);
																		{ let i = words1(v269); stj_u32(v265, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v268 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v265, splat64(a6 as u64), v266, splat((-1i64 as i32) as u32));
																		v257 = v265;
																		break 'b96;
																	}
																} else {
																	v257 = v244;
																	break 'b96;
																}
															}
															v259 = bsl_r(v257, add_r(v233, splat(1u32 as u32)), v233);
															v251 = v259;
															break 'b88;
														} else {
															v251 = v233;
															break 'b88;
														}
													}
													v252 = bic_r(v238, v193);
													v253 = any(&v252);
													if v253 {
														v294 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v252, v178);
														v295 = bsl_r(v252, v294, v232);
														(v231, v232, v233) = (v252, v295, v251);
														continue 'l64;
													} else {
														v228 = v251;
														break 'b77;
													}
												} else {
													v228 = v233;
													break 'b77;
												}
											} else {
												v228 = v233;
												break 'b77;
											}
										}
									} else {
										v226 = i300307f5d034b2ba(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v195, a0, a1);
										(v298, v299, v300) = (v195, splat(0u32 as u32), splat(0u32 as u32));
										'l65: loop {
											v301 = any(&v298);
											if v301 {
												v304 = clt_r(v299, v226);
												v305 = and_r(v298, v304);
												v306 = any(&v305);
												if v306 {
													'b94: {
														v309 = if7baebcf74b677ec(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v305, a0, a1, v299);
														v310 = v309;
														v311 = and_r(v305, v310);
														v312 = any(&v311);
														if v312 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v328, v329) = (v311, splat(0u32 as u32));
																	'l102: loop {
																		'b118: {
																			v330 = any(&v328);
																			if v330 {
																				v345 = clt_r(v329, splat(a4 as u32));
																				v346 = and_r(v328, v345);
																				v347 = any(&v346);
																				if v347 {
																					v350 = add_r(a7, v300);
																					v351 = ib7a3d9e88b6ed40a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v346, a0, a1, v299, v329);
																					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v346, splat64(a6 as u64), v350, v329, v351);
																					v353 = bic_r(v346, v193);
																					v354 = any(&v353);
																					if v354 {
																						v358 = bsl_r(v353, add_r(v329, splat(1u32 as u32)), v329);
																						(v328, v329) = (v353, v358);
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
																		v332 = bic_r(v311, v193);
																		v333 = add_r(a7, v300);
																		v335 = (((base_on(&v332, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v336 = mul_r(splat(4u32 as u32), v333);
																		{ let i = words1(v336); stj_u32(v332, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v335 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v332, splat64(a6 as u64), v333, splat((-1i64 as i32) as u32));
																		v324 = v332;
																		break 'b103;
																	}
																} else {
																	v324 = v311;
																	break 'b103;
																}
															}
															v326 = bsl_r(v324, add_r(v300, splat(1u32 as u32)), v300);
															v318 = v326;
															break 'b94;
														} else {
															v318 = v300;
															break 'b94;
														}
													}
													v319 = bic_r(v305, v193);
													v320 = any(&v319);
													if v320 {
														v362 = bsl_r(v319, add_r(v299, splat(1u32 as u32)), v299);
														(v298, v299, v300) = (v319, v362, v318);
														continue 'l65;
													} else {
														v228 = v318;
														break 'b77;
													}
												} else {
													v228 = v300;
													break 'b77;
												}
											} else {
												v228 = v300;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v196 {
												if ((0u32 < a4)) {
													v370 = 0u32;
													'l108: loop {
														v371 = add_r(a7, v228);
														v372 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v195, splat64(a2 as u64), a3, splat(v370 as u32));
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v195, splat64(a6 as u64), v371, splat(v370 as u32), v372);
														if v196 {
															v391 = v370.wrapping_add(1u32);
															if v196 {
																if ((v391 < a4)) {
																	v370 = v391;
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
										v375 = add_r(a7, v228);
										v377 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v378 = mul_r(splat(4u32 as u32), v375);
										{ let i = words1(v378); stj_u32(v195, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v377 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i0455d095f42686bc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, a6, v375, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v368 = bsl_r(v195, add_r(v228, splat(1u32 as u32)), v194);
								v43 = v368;
								break 'b5;
							} else {
								v43 = v194;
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

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5b9d69bea2466c0(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v67: u32;
	let mut v68: u64;
	let mut v71: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v79: u32;
	let mut v80: u64;
	let mut v84: u32;
	let mut v85: u64;
	let mut v87: u64;
	v1 = k;
	v8 = (cx.fp as u64 + 512);
	v9 = (!63u32);
	(((v8 as u64)) as *mut u64).write_unaligned(a0.wrapping_add(((((623u32 & v9)) as u64))));
	v14 = (cx.fp as u64 + 520);
	(((v14 as u64)) as *mut u32).write_unaligned(a1);
	v16 = (cx.fp as u64 + 524);
	(((v16 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	v21 = (cx.fp as u64 + 528);
	(((v21 as u64)) as *mut u32).write_unaligned(64u32);
	v23 = 4u32.wrapping_mul(a1);
	v26 = (64u32.wrapping_add(v23).wrapping_add(63u32) & v9);
	v27 = (cx.fp as u64 + 532);
	(((v27 as u64)) as *mut u32).write_unaligned(v26);
	v31 = (v26.wrapping_add(v23).wrapping_add(63u32) & v9);
	v32 = (cx.fp as u64 + 536);
	(((v32 as u64)) as *mut u32).write_unaligned(v31);
	v36 = (v31.wrapping_add(v23).wrapping_add(63u32) & v9);
	v37 = (cx.fp as u64 + 540);
	(((v37 as u64)) as *mut u32).write_unaligned(v36);
	v39 = (((v16 as u64)) as *const u32).read_unaligned();
	v44 = (v36.wrapping_add(4u32.wrapping_mul(v39.wrapping_add(1u32))).wrapping_add(63u32) & v9);
	v45 = (cx.fp as u64 + 544);
	(((v45 as u64)) as *mut u32).write_unaligned(v44);
	v47 = (((v16 as u64)) as *const u32).read_unaligned();
	v52 = (v44.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))).wrapping_add(63u32) & v9);
	v53 = (cx.fp as u64 + 548);
	(((v53 as u64)) as *mut u32).write_unaligned(v52);
	v57 = (v52.wrapping_add(v23).wrapping_add(63u32) & v9);
	v58 = (cx.fp as u64 + 552);
	(((v58 as u64)) as *mut u32).write_unaligned(v57);
	v62 = (v57.wrapping_add(v23).wrapping_add(63u32) & v9);
	v63 = (cx.fp as u64 + 556);
	(((v63 as u64)) as *mut u32).write_unaligned(v62);
	v67 = (v62.wrapping_add(v23).wrapping_add(63u32) & v9);
	v68 = (cx.fp as u64 + 560);
	(((v68 as u64)) as *mut u32).write_unaligned(v67);
	v71 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v74 = (v67.wrapping_add(v71).wrapping_add(63u32) & v9);
	v75 = (cx.fp as u64 + 564);
	(((v75 as u64)) as *mut u32).write_unaligned(v74);
	v79 = (v74.wrapping_add(v23).wrapping_add(63u32) & v9);
	v80 = (cx.fp as u64 + 568);
	(((v80 as u64)) as *mut u32).write_unaligned(v79);
	v84 = (v79.wrapping_add(v71).wrapping_add(63u32) & v9);
	v85 = (cx.fp as u64 + 572);
	(((v85 as u64)) as *mut u32).write_unaligned(v84);
	v87 = (cx.fp as u64 + 3072);
	{ let f = [(v8 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v87 as u64) as *mut u8, 64); }
	return ;
}

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5bc439c7b7cac2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words1(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(splat(a4 as u32), a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v36 = fla(cx.fp as u64 + 2304, 24);
			i1d2663e648eaa1c0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v35, a4);
			v38 = (cx.fp as u64 + 11264);
			cpy(at((cx.fp as u64 + 2304), iota(0), 24), [(v38 as u64); 16], &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v41 = fla(cx.fp as u64 + 7680, 32);
			cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v30, 32);
			v45 = v30;
			break 'b3;
		} else {
			v45 = v11;
			break 'b3;
		}
	}
	v46 = bic_r(v4, v45);
	v47 = any(&v46);
	if v47 {
		'b8: {
			v50 = bsl_r(v46, sub_r(splat(a4 as u32), a3), splat(a4 as u32));
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v46, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla(cx.fp as u64 + 1280, 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla(cx.fp as u64 + 9472, 24);
				zrob((cx.fp as u64 + 9472), &v57, 24);
				{ let i = words1(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words1(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla(cx.fp as u64 + 10240, 24);
				cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v57, 24);
				v74 = fla(cx.fp as u64 + 2816, 24);
				cpyb((cx.fp as u64 + 2816), (cx.fp as u64 + 10240), &v57, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla(cx.fp as u64 + 7680, 32);
				cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v57, 32);
				v80 = orr_r(v45, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v45;
				break 'b8;
			}
		}
		v84 = bic_r(v46, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla(cx.fp as u64 + 1280, 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla(cx.fp as u64 + 9472, 24);
					zrob((cx.fp as u64 + 9472), &v89, 24);
					{ let i = words1(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words1(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla(cx.fp as u64 + 10240, 24);
					cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v89, 24);
					v107 = fla(cx.fp as u64 + 2816, 24);
					cpyb((cx.fp as u64 + 2816), (cx.fp as u64 + 10240), &v89, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla(cx.fp as u64 + 7680, 32);
					cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words1(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words1(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla(cx.fp as u64 + 1280, 32);
						v152 = fla(cx.fp as u64 + 9472, 24);
						zrob((cx.fp as u64 + 9472), &v147, 24);
						{ let i = words1(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words1(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla(cx.fp as u64 + 10240, 24);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v147, 24);
						v163 = fla(cx.fp as u64 + 3840, 24);
						cpyb((cx.fp as u64 + 3840), (cx.fp as u64 + 10240), &v147, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v147, 24);
						v166 = fla(cx.fp as u64 + 7680, 32);
						cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					v175 = fla(cx.fp as u64 + 3840, 56);
					v176 = fla(cx.fp as u64 + 5632, 56);
					icc51a8471759097c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
					v178 = fla(cx.fp as u64 + 12288, 56);
					cpyb((cx.fp as u64 + 5632), (cx.fp as u64 + 12288), &v172, 56);
					cpyb((cx.fp as u64 + 3840), (cx.fp as u64 + 5632), &v172, 56);
					v181 = and_r(v172, v131);
					v182 = bic_r(v172, v131);
					v183 = fla(cx.fp as u64 + 3890, 56);
					v184 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v185 = and_r(v184, splat(1));
					v186 = fla(cx.fp as u64 + 3888, 56);
					v187 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v182, and_r(v187, splat(1)), v185), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v194 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v182, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v198 = fla(cx.fp as u64 + 7680, 32);
					cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v172, 32);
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

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5cbb81bf5a9b30b(cx: Cx) {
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
	i22ac2532913218a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ix_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5d5d3a650253525(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i169524a75f421a4d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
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

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id60881290694e518(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	'b3: {
		v2 = k;
		v14 = fla(cx.fp as u64 + 7424, 208);
		v15 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v17 = fla(cx.fp as u64 + 58880, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v20 = fla(cx.fp as u64 + 20736, 64);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v22);
		v24 = fla(cx.fp as u64 + 7628, 208);
		v25 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v26 = fla(cx.fp as u64 + 22784, 64);
		v28 = splat(if ((v23 == v23)) { u32::MAX } else { 0 });
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, splat64(v23 as u64), v25);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23, v25);
			v37 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v41 = (((v21 as u64)) as *const u32).read_unaligned();
		v42 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v41);
		v43 = fla(cx.fp as u64 + 39424, 64);
		cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v2, 64);
		v45 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(8u64 as u64)), v2);
		v49 = cne_r(v47, splat(0u32 as u32));
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			'b9: {
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v50, 64);
				v54 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v56 = lda_u32(add64(v54, splat64(0u64 as u64)), v50);
				v57 = fla(cx.fp as u64 + 25088, 216);
				v58 = (l64(v14)[first(&v50)] as u64);
				v60 = eq64(v14, splat64(v58 as u64));
				v61 = bic_r(v50, v60);
				v62 = any(&v61);
				if v62 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v14);
					v68 = fla(cx.fp as u64 + 54784, 216);
					cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v50, 216);
					break 'b9;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v58);
					v72 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v72 as u64); 16], &v50, 216);
					break 'b9;
				}
			}
			'b12: {
				v75 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v76 = fla(cx.fp as u64 + 32000, 216);
				if v62 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v14);
					v79 = fla(cx.fp as u64 + 54784, 216);
					cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v50, 216);
					break 'b12;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v58);
					v83 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v83 as u64); 16], &v50, 216);
					break 'b12;
				}
			}
			v87 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v88 = add_r(v75, v87);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v50, 64);
			v90 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v92 = lda_u32(add64(v90, splat64(4u64 as u64)), v50);
			v93 = mul_r(v88, v92);
			v95 = cgt_r(v56, v93);
			v96 = bic_r(v50, v95);
			v97 = bsl_r(v96, v93, v56);
			v98 = fla(cx.fp as u64 + 7608, 208);
			v99 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
			v100 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v99);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v50, 64);
			v102 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v104 = lda_u32(add64(v102, splat64(4u64 as u64)), v50);
			v107 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v104, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v109, v110) = (v50, splat(1u32 as u32));
			'l13: loop {
				'b18: {
					v111 = any(&v109);
					if v111 {
						v121 = clt_r(v110, v107);
						v122 = and_r(v109, v121);
						v123 = any(&v122);
						if v123 {
							v127 = bsl_r(v122, mul_r(v110, splat(2u32 as u32)), v110);
							(v109, v110) = (v122, v127);
							continue 'l13;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v113 = mul_r(v100, v110);
				v115 = cgt_r(v97, v113);
				v116 = bic_r(v50, v115);
				v118 = bsl_r(v50, bsl_r(v116, v113, v97), splat(0u32 as u32));
				v65 = v118;
				break 'b8;
			}
		} else {
			v65 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v65;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id612bab23aad338b(cx: Cx) {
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
	i536c2072f0882a9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ow_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6137bb3be7cf36a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v63: R<1>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, a4);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v48 = add64(a3, mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v49 = lda_u32(v48, v42);
							v50 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a1, v49);
							v51 = lda_u32(v48, v42);
							v52 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a2, v51);
							v54 = ne64(v50, v52);
							v55 = and_r(v42, v54);
							v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v31);
							v57 = orr_r(v32, v55);
							v58 = bic_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v58, v63, v56, v57);
								continue 'l3;
							} else {
								(v35, v36) = (v57, v56);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i3444e6ac655e7cfa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id673a8d1a037d542(cx: Cx) {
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
	i7b5d1754c49a1761(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id687ab86a2f283ec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id68a93e91058ebd2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v209: u64;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73216);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(16u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v124 = fla(cx.fp as u64 + 26624, 208);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v120, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v120, 64);
						break 'b12;
					} else {
						i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 37632, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 40960, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v120, 104);
						break 'b15;
					} else {
						i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v120, 104);
					v186 = fla(cx.fp as u64 + 44288, 352);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v120, 352);
						break 'b18;
					} else {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v170, v187, v192, v197);
						v209 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v209 as u64); 16], &v120, 352);
						break 'b18;
					}
				}
				i627f6e99202bd780(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v186, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i068f92485db11020(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6adde619f48f9da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<2>;
	v0 = k;
	v6 = id0b0de9c87cdbc5d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i2ca807deafb03f91(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<1, 2>(v7)));
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6d585c04e0f5151(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v65: i32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v111: u32;
	let mut v92: u32;
	let mut v97: u32;
	let mut v115: u32;
	let mut v119: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v141: u32;
	let mut v142: bool;
	let mut v156: R<1>;
	let mut v153: u32;
	let mut v154: bool;
	let mut v147: u32;
	let mut v148: bool;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v161: u32;
	let mut v163: R<1>;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u32;
	let mut v190: u32;
	let mut v173: u32;
	let mut v167: i32;
	let mut v169: R<1>;
	let mut v195: u32;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: u32;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u32;
	let mut v218: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v657: u64;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v661: u64;
	let mut v662: u32;
	let mut v663: i64;
	let mut v667: i64;
	let mut v665: i64;
	let mut v245: u64;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v669: u64;
	let mut v671: u32;
	let mut v674: u64;
	let mut v677: u64;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v273: bool;
	let mut v275: R<2>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v282: R<1>;
	let mut v278: R<2>;
	let mut v325: R<1>;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: u32;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v298: R<1>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v307: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v452: u32;
	let mut v459: u32;
	let mut v460: R<1>;
	let mut v454: u32;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v376: R<1>;
	let mut v377: u32;
	let mut v378: R<1>;
	let mut v511: u32;
	let mut v470: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v512: bool;
	let mut v476: bool;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v433: u32;
	let mut v408: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v417: R<2>;
	let mut v421: u32;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v478: R<1>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v424: u32;
	let mut v425: u32;
	let mut v521: R<1>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v479: R<1>;
	let mut v480: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v431: u32;
	let mut v523: u32;
	let mut v530: u32;
	let mut v525: u32;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v506: R<1>;
	let mut v444: u32;
	let mut v531: u32;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v577: R<2>;
	let mut v578: u64;
	let mut v579: u32;
	let mut v580: R<2>;
	let mut v585: R<1>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<1>;
	let mut v594: R<1>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v603: R<1>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<1>;
	let mut v612: R<1>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<1>;
	let mut v621: R<1>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v630: R<1>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<1>;
	let mut v540: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v648: R<2>;
	let mut v649: R<1>;
	let mut v650: u32;
	let mut v651: u32;
	let mut v652: u32;
	let mut v545: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v547: R<1>;
	let mut v548: u32;
	let mut v567: R<1>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v50 = 0u32;
		v65 = 0i32;
		v68 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v74 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v78 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v74 >= v78)) {
				return;
			} else {
				v83 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v88 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v83 >= v88)) {
					return;
				} else {
					v92 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v97 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v92 >= v97)) {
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
	v102 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v103 = iota(cx.lid0);
	v104 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v105 = (cx.fp as u64 + 16896);
	v106 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v108 = (cx.fp as u64 + 52736);
	{ let f = [(v108 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v106 as u64) as *mut u8, 176); }
	{ let f = [(v106 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v105 as u64) as *mut u8, 176); }
	v111 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v102);
	if ((v111 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v115 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v111);
			v119 = v17.wrapping_add((((v111.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v122 = v18.wrapping_add(((v111.wrapping_mul(v70) as u64)));
			v128 = ((v111.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v129 = v20.wrapping_add(v128);
			v130 = v21.wrapping_add(v128);
			v131 = v102.wrapping_sub(v115);
			v133 = ceq_r(v103, splat(0u32 as u32));
			v134 = any(&v133);
			if v134 {
				'b17: {
					v136 = v49.wrapping_add(0u64);
					v141 = (((v129.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v142 = (v131 >= v141);
					if v142 {
						v156 = splat(if v142 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v153 = (((v130.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v154 = (v153 != 0u32);
							if v154 {
								v165 = splat(if v154 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v161 = (((v130.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v163 = bsl_r(v133, splat(if ((v161 != 0u32)) { u32::MAX } else { 0 }), splat(if v154 { u32::MAX } else { 0 }));
								v165 = v163;
								break 'b24;
							}
						}
						v167 = (words1(and_r(v165, splat(1)))[first(&v133)] as i32);
						v169 = bsl_r(v133, splat(if ((v167 != 0)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
						v156 = v169;
						break 'b17;
					}
				}
				'b27: {
					v157 = (words1(v156)[first(&v133)] != 0);
					if v157 {
						v173 = 1u32;
						break 'b27;
					} else {
						v173 = 0u32;
						break 'b27;
					}
				}
				(((v136 as u64)) as *mut u32).write_unaligned(v173);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v147 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v148 = (v147 != 0u32);
		if v148 {
			return;
		} else {
			'b28: {
				v177 = (cx.fp as u64 + 29184);
				{ let f = [(v122 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v177 as u64) as *mut u8, 24); }
				v180 = (((v119.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v105, v180);
				v183 = (((v119.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v184 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v105, v183);
				v185 = (((v177 as u64)) as *const u64).read_unaligned();
				v186 = (v185 as u32);
				v188 = (((v181.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v190 = (((v181.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v188 < v190)) {
					v195 = v188;
					break 'b28;
				} else {
					v195 = v190;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v195)) {
					(v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (0u32, splat(v65 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), 4294967295u32, splat(v50 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v211 = add_r(splat(v198 as u32), v103);
							v212 = clt_r(v211, splat(v195 as u32));
							v213 = v212;
							v214 = any(&v213);
							if v214 {
								v228 = (((v181.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v229 = mul_r(splat(4u32 as u32), v211);
								v234 = ld_u32((0u64.wrapping_add((v228 as u64)).wrapping_add((v181 as u64))) as *const u8, ix_on(v213, v229), 1);
								v235 = bsl_r(v213, v234, v199);
								v237 = bsl_r(v213, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v235.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v212);
								(v240, v241) = (v237, v235);
								break 'b37;
							} else {
								(v240, v241) = (v212, v199);
								break 'b37;
							}
						}
						'b43: {
							v242 = v240;
							v243 = any(&v242);
							if v243 {
								v245 = (cx.fp as u64 + 29196);
								v246 = (((v245 as u64)) as *const u32).read_unaligned();
								v247 = fla(cx.fp as u64 + 32256, 12);
								v248 = i0b2027197cb23c4b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v246, v247);
								v249 = bsl_r(v242, v248, splat(if false { u32::MAX } else { 0 }));
								v250 = (cx.fp as u64 + 29200);
								v251 = (((v250 as u64)) as *const u32).read_unaligned();
								v252 = fla(cx.fp as u64 + 32768, 12);
								v253 = i0b2027197cb23c4b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v251, v252);
								v255 = bsl_r(v242, and_r(v253, v249), splat(if false { u32::MAX } else { 0 }));
								v256 = (cx.fp as u64 + 29204);
								v257 = (((v256 as u64)) as *const u32).read_unaligned();
								v258 = fla(cx.fp as u64 + 33280, 12);
								v259 = i0b2027197cb23c4b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, splat64(v105 as u64), v186, v181, v211, v257, v258);
								v261 = bsl_r(v242, and_r(v259, v255), splat(if false { u32::MAX } else { 0 }));
								v264 = v261;
								break 'b43;
							} else {
								v264 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v265 = fla(cx.fp as u64 + 34304, 8);
							v266 = v264;
							v267 = bic_r(v15, v266);
							v269 = bsl_r(v267, splat(0u32 as u32), bsl_r(v266, splat(1u32 as u32), v200));
							v270 = and_r(v103, splat(15));
							v271 = R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-4))));
							v272 = v104.checked_div(16u32).unwrap_or(0);
							v273 = (v272 <= 1u32);
							if v273 {
								v275 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v280, v281, v282) = (v269, 1u32, v201);
								'l46: loop {
									v283 = { let v = words1(v280); let l = words1(splat(v281 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v284 = iota(cx.lid0 % 32);
									v286 = cge_r(v284, splat(v281 as u32));
									v287 = bic_r(v15, v286);
									v289 = bsl_r(v287, v280, bsl_r(v286, v283, v282));
									v291 = cge_r(v270, splat(v281 as u32));
									v293 = bsl_r(v291, add_r(v280, v289), v280);
									v294 = v281.wrapping_shl(1u32 as u32);
									if ((v294 < 16u32)) {
										(v280, v281, v282) = (v293, v294, v289);
										continue 'l46;
									} else {
										v298 = { let v = words1(v293); let l = words1(splat(15u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v298; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
										v300 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v293, v269), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v303 = fla(cx.fp as u64 + 37636, 8);
										v304 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
										v305 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v305 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v307 = fla(cx.fp as u64 + 38912, 8);
										cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 37632), &v15, 8);
										(v310, v311, v312, v313) = (v289, v202, v203, v204);
										break 'b52;
									}
								}
							} else {
								v278 = fla(cx.fp as u64 + 37888, 4);
								(v325, v326, v327) = (v269, 1u32, v202);
								'l47: loop {
									v328 = { let v = words1(v325); let l = words1(splat(v326 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v329 = iota(cx.lid0 % 32);
									v331 = cge_r(v329, splat(v326 as u32));
									v332 = bic_r(v15, v331);
									v334 = bsl_r(v332, v325, bsl_r(v331, v328, v327));
									v336 = cge_r(v270, splat(v326 as u32));
									v338 = bsl_r(v336, add_r(v325, v334), v325);
									v339 = v326.wrapping_shl(1u32 as u32);
									if ((v339 < 16u32)) {
										(v325, v326, v327) = (v338, v339, v334);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<1> = v338; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
											v345 = ceq_r(v270, splat(15u32 as u32));
											v346 = any(&v345);
											if v346 {
												v350 = add64(splat64(v49 as u64), mul64(cat_w(v271, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v351 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(v271); stj_u32(v345, v351, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v272 <= 16u32)) {
												v359 = clt_r(v270, splat(v272 as u32));
												v360 = bic_r(v15, v359);
												v364 = ld_u32(base_on(&v359, 0u64.wrapping_add((v49 as u64))), ix_on(v359, v270), 4);
												v366 = bsl_r(v360, splat(0u32 as u32), bsl_r(v359, v364, v203));
												(v376, v377, v378) = (v366, 1u32, v204);
												'l66: loop {
													v379 = { let v = words1(v376); let l = words1(splat(v377 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v381 = cge_r(v329, splat(v377 as u32));
													v382 = bic_r(v15, v381);
													v384 = bsl_r(v382, v376, bsl_r(v381, v379, v378));
													v386 = cge_r(v270, splat(v377 as u32));
													v388 = bsl_r(v386, add_r(v376, v384), v376);
													v389 = v377.wrapping_shl(1u32 as u32);
													if ((v389 < 16u32)) {
														(v376, v377, v378) = (v388, v389, v384);
														continue 'l66;
													} else {
														v393 = fla(cx.fp as u64 + 37632, 8);
														v394 = sub_r(v388, v366);
														v396 = { let v = words1(v394); let l = words1(and_r(v271, splat(15u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v397 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v396, v397), v269), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v401 = fla(cx.fp as u64 + 37636, 8);
														v402 = { let v = words1(v388); let l = words1(splat(15u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v402, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v369, v370) = (v366, v384);
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v134 {
														'b83: {
															if v134 {
																if ((0u32 < v272)) {
																	(v424, v425) = (0u32, 0u32);
																	'l88: loop {
																		v428 = v49.wrapping_add((((v424 as u64)).wrapping_mul(4u64)));
																		v429 = (((v428 as u64)) as *const u32).read_unaligned();
																		(((v428 as u64)) as *mut u32).write_unaligned(v425);
																		v431 = v425.wrapping_add(v429);
																		if v134 {
																			v444 = v424.wrapping_add(1u32);
																			if v134 {
																				if ((v444 < v272)) {
																					(v424, v425) = (v444, v431);
																					continue 'l88;
																				} else {
																					v433 = v431;
																					break 'b83;
																				}
																			} else {
																				v433 = v431;
																				break 'b83;
																			}
																		} else {
																			v433 = v431;
																			break 'b83;
																		}
																	}
																} else {
																	v433 = 0u32;
																	break 'b83;
																}
															} else {
																v433 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v272 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v433);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v408 = fla(cx.fp as u64 + 37632, 8);
												v412 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v271, 4);
												v413 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v412, v413), v269), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v417 = fla(cx.fp as u64 + 37636, 8);
												v421 = (((v49.wrapping_add((((v272 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v421 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v369, v370) = (v203, v204);
												break 'b80;
											}
										}
										v372 = fla(cx.fp as u64 + 37632, 8);
										v373 = fla(cx.fp as u64 + 38912, 8);
										cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 37632), &v15, 8);
										(v310, v311, v312, v313) = (v201, v334, v369, v370);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v314 = fla(cx.fp as u64 + 38912, 8);
							v315 = fla(cx.fp as u64 + 34560, 8);
							cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 38912), &v15, 8);
							cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 34560), &v15, 8);
							v320 = and_r(v240, ceq_r(v264, R([vdupq_n_u32(0); 1])));
							v321 = bic_r(v15, v320);
							v323 = bsl_r(v321, splat(4294967295u32 as u32), bsl_r(v320, v211, v205));
							if v273 {
								v452 = { let v = words1(v323); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v459, v460) = (v452, v206);
								break 'b58;
							} else {
								'b65: {
									v454 = { let v = words1(v323); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v456 = ceq_r(v270, splat(0u32 as u32));
									v457 = any(&v456);
									if v457 {
										{ let i = words1(v271); stj_u32(v456, splat(v454 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v470 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v473, v474, v475) = (v15, v270, v206);
								'l70: loop {
									'b87: {
										v476 = any(&v473);
										if v476 {
											v484 = clt_r(v474, splat(v272 as u32));
											v485 = and_r(v473, v484);
											v486 = any(&v485);
											if v486 {
												v491 = add64(splat64(v49 as u64), mul64(cat_w(v474, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v492 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v485, v474), 4);
												v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v495 = clt_r(v492, v493);
												v496 = and_r(v485, v495);
												v497 = bic_r(v485, v495);
												v498 = ld_u32(base_on(&v496, 0u64.wrapping_add((v49 as u64))), ix_on(v496, v474), 4);
												v499 = bsl_r(v496, v498, v475);
												v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v501 = bsl_r(v497, v500, v499);
												{ let i = words1(iota(0)); stj_u32(v485, v501, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v486 {
													v506 = bsl_r(v485, add_r(v474, splat(16u32 as u32)), v474);
													(v473, v474, v475) = (v485, v506, v501);
													continue 'l70;
												} else {
													v478 = v501;
													break 'b87;
												}
											} else {
												v478 = v475;
												break 'b87;
											}
										} else {
											v478 = v475;
											break 'b87;
										}
									}
									v479 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v480 = { let v = words1(v479); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v459, v460) = (v480, v478);
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v459 < v207)) {
								v511 = v459;
								break 'b69;
							} else {
								v511 = v207;
								break 'b69;
							}
						}
						'b84: {
							v512 = any(&v266);
							if v512 {
								v514 = fla(cx.fp as u64 + 33288, 12);
								v515 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v517 = bsl_r(v266, R(core::array::from_fn(|r| vshlq_u32(v515.0[r], vdupq_n_s32(-3)))), v208);
								v520 = v517;
								break 'b84;
							} else {
								v520 = v208;
								break 'b84;
							}
						}
						'b95: {
							v521 = bsl_r(v267, splat(0u32 as u32), v520);
							if v273 {
								v523 = { let v = words1(v521); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v530 = v523;
								break 'b95;
							} else {
								'b102: {
									v525 = { let v = words1(v521); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v527 = ceq_r(v270, splat(0u32 as u32));
									v528 = any(&v527);
									if v528 {
										{ let i = words1(v271); stj_u32(v527, splat(v525 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v540 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v543, v544) = (v15, v270);
								'l106: loop {
									'b113: {
										v545 = any(&v543);
										if v545 {
											v552 = clt_r(v544, splat(v272 as u32));
											v553 = and_r(v543, v552);
											v554 = any(&v553);
											if v554 {
												v560 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v553, v544), 4);
												v561 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v553, add_r(v561, v560), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v554 {
													v567 = bsl_r(v553, add_r(v544, splat(16u32 as u32)), v544);
													(v543, v544) = (v553, v567);
													continue 'l106;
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
									v547 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v548 = { let v = words1(v547); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v530 = v548;
									break 'b95;
								}
							}
						}
						'b105: {
							v531 = v209.wrapping_add(v530);
							if v512 {
								v570 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v572 = mul_r(splat(8u32 as u32), add_r(splat(v210 as u32), v570));
								v575 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(0u32 as u32))));
								v577 = add64(splat64(v184 as u64), cat_w(v575, R([vdupq_n_u32(0); 1])));
								v578 = (cx.fp as u64 + 29192);
								v579 = (((v578 as u64)) as *const u32).read_unaligned();
								v580 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v266, v181, v211, v579);
								{ let i = words1(v575); stj_u64(v266, v580, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v585 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(1u32 as u32))));
								v587 = add64(splat64(v184 as u64), cat_w(v585, R([vdupq_n_u32(0); 1])));
								v588 = fla(cx.fp as u64 + 32256, 12);
								v589 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words1(v585); stj_u64(v266, cat_w(v589, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v594 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(2u32 as u32))));
								v596 = add64(splat64(v184 as u64), cat_w(v594, R([vdupq_n_u32(0); 1])));
								v597 = fla(cx.fp as u64 + 32768, 12);
								v598 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words1(v594); stj_u64(v266, cat_w(v598, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v603 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(3u32 as u32))));
								v605 = add64(splat64(v184 as u64), cat_w(v603, R([vdupq_n_u32(0); 1])));
								v606 = fla(cx.fp as u64 + 33280, 12);
								v607 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words1(v603); stj_u64(v266, cat_w(v607, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v612 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(4u32 as u32))));
								v614 = add64(splat64(v184 as u64), cat_w(v612, R([vdupq_n_u32(0); 1])));
								v615 = fla(cx.fp as u64 + 32260, 12);
								v616 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words1(v612); stj_u64(v266, cat_w(v616, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v621 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(5u32 as u32))));
								v623 = add64(splat64(v184 as u64), cat_w(v621, R([vdupq_n_u32(0); 1])));
								v624 = fla(cx.fp as u64 + 32264, 12);
								v625 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words1(v621); stj_u64(v266, cat_w(v625, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v630 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(6u32 as u32))));
								v632 = add64(splat64(v184 as u64), cat_w(v630, R([vdupq_n_u32(0); 1])));
								v633 = fla(cx.fp as u64 + 32772, 12);
								v634 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words1(v630); stj_u64(v266, cat_w(v634, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v639 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v572, splat(7u32 as u32))));
								v641 = add64(splat64(v184 as u64), cat_w(v639, R([vdupq_n_u32(0); 1])));
								v642 = fla(cx.fp as u64 + 32776, 12);
								v643 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words1(v639); stj_u64(v266, cat_w(v643, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v648 = fla(cx.fp as u64 + 34308, 8);
						v649 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v650 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v651 = v210.wrapping_add(v650);
						v652 = v198.wrapping_add(v104);
						if ((v652 < v195)) {
							(v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (v652, v241, v269, v310, v311, v312, v313, v323, v460, v511, v521, v531, v651);
							continue 'l31;
						} else {
							(v216, v217, v218) = (v511, v651, v531);
							break 'b32;
						}
					}
				} else {
					(v216, v217, v218) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v221 = cne_r(v103, splat(0u32 as u32));
			v222 = bic_r(v15, v221);
			v223 = any(&v222);
			if v223 {
				'b42: {
					v657 = v184.wrapping_add(336u64);
					if ((v216 != 4294967295u32)) {
						v661 = (cx.fp as u64 + 29192);
						v662 = (((v661 as u64)) as *const u32).read_unaligned();
						v663 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v222, v181, v216, v662);
						v667 = v663;
						break 'b42;
					} else {
						v665 = (9223372036854775808u64 as i64);
						v667 = v665;
						break 'b42;
					}
				}
				(((v657 as u64)) as *mut i64).write_unaligned(v667);
				v669 = v184.wrapping_add(320u64);
				v671 = 32u32.wrapping_add(64u32.wrapping_mul(v217));
				(((v669 as u64)) as *mut u64).write_unaligned(((v671 as u64)));
				v674 = v184.wrapping_add(328u64);
				(((v674 as u64)) as *mut u64).write_unaligned(((v217 as u64)));
				v677 = v184.wrapping_add(344u64);
				(((v677 as u64)) as *mut u64).write_unaligned(((v218 as u64)));
				(((v130.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v671);
				return;
			} else {
				return;
			}
		}
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id71bf637ff8772eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

