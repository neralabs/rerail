//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcd75c98b5cebf78(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v69: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v137: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v126: R<1>;
	let mut v151: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v166: bool;
	let mut v122: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v220: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v223: R<2>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v214: R<1>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v210: R<1>;
	let mut v255: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v274: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v297: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v19 = 0i64;
		v20 = 0i32;
		v22 = (l64(a0)[first(&v3)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = (l64(a1)[first(&v3)] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v3)] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45, v46, v47, v48) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v10, splat(if v18 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, a5);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							(v64, v65, v66, v67, v68) = (v58, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v45, v46);
							'l10: loop {
								'b18: {
									v69 = any(&v64);
									if v69 {
										v83 = clt_r(v65, splat(4u32 as u32));
										v84 = and_r(v64, v83);
										v85 = any(&v84);
										if v85 {
											'b28: {
												v88 = v66;
												v89 = and_r(v84, v88);
												v90 = any(&v89);
												if v90 {
													v94 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v44));
													v95 = mul_r(splat(8u32 as u32), v65);
													v99 = lda_u64(add64(a1, cat_w(add_r(v94, v95), R([vdupq_n_u32(0); 1]))), v89);
													v101 = bsl_w(v89, v99, v67);
													v107 = lda_u64(add64(a1, cat_w(add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v95), R([vdupq_n_u32(0); 1]))), v89);
													v109 = bsl_w(v89, v107, v68);
													v111 = bsl_r(v89, eq64(v101, v109), v66);
													(v114, v115, v116) = (v111, v101, v109);
													break 'b28;
												} else {
													(v114, v115, v116) = (v66, v67, v68);
													break 'b28;
												}
											}
											v117 = bsl_r(v84, v114, v66);
											v118 = bic_r(v84, v47);
											v119 = any(&v118);
											if v119 {
												v122 = bsl_r(v118, add_r(v65, splat(1u32 as u32)), v65);
												(v64, v65, v66, v67, v68) = (v118, v122, v117, v115, v116);
												continue 'l10;
											} else {
												(v71, v72, v73) = (v117, v115, v116);
												break 'b18;
											}
										} else {
											(v71, v72, v73) = (v66, v67, v68);
											break 'b18;
										}
									} else {
										(v71, v72, v73) = (v66, v67, v68);
										break 'b18;
									}
								}
								v74 = bic_r(v58, v47);
								v75 = v71;
								v76 = and_r(v74, v75);
								v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v48);
								v78 = orr_r(v47, v76);
								v79 = bic_r(v58, v78);
								v80 = any(&v79);
								if v80 {
									v126 = bsl_r(v79, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47, v48) = (v79, v126, v72, v73, v78, v77);
									continue 'l3;
								} else {
									(v51, v52) = (v78, v77);
									break 'b9;
								}
							}
						} else {
							(v51, v52) = (v47, v48);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v48);
						break 'b9;
					}
				}
				v53 = bic_r(v3, v51);
				v54 = any(&v53);
				if v54 {
					(v131, v132, v133, v134, v135, v136) = (v53, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v51, v52);
					'l15: loop {
						'b27: {
							v137 = any(&v131);
							if v137 {
								v145 = clt_r(v132, a3);
								v146 = and_r(v131, v145);
								v147 = any(&v146);
								if v147 {
									v151 = lda_u64(add64(a2, splat64(600u64 as u64)), v146);
									v157 = lda_u32(add64(a2, add64(v151, cat_w(mul_r(splat(4u32 as u32), v132), R([vdupq_n_u32(0); 1])))), v146);
									v158 = bsl_r(v146, v157, v133);
									v159 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v158.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									(v162, v163, v164, v165) = (v146, splat(0u32 as u32), v159, v134);
									'l29: loop {
										'b40: {
											v166 = any(&v162);
											if v166 {
												v179 = clt_r(v163, splat(4u32 as u32));
												v180 = and_r(v162, v179);
												v181 = any(&v180);
												if v181 {
													'b49: {
														v184 = v164;
														v185 = and_r(v180, v184);
														v186 = any(&v185);
														if v186 {
															v189 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v185, a2, v132, v163);
															v191 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
															v196 = lda_u64(add64(a1, cat_w(add_r(v191, mul_r(splat(8u32 as u32), v163)), R([vdupq_n_u32(0); 1]))), v185);
															v198 = bsl_w(v185, v196, v165);
															v200 = bsl_r(v185, eq64(v189, v198), v164);
															(v203, v204) = (v200, v198);
															break 'b49;
														} else {
															(v203, v204) = (v164, v165);
															break 'b49;
														}
													}
													v205 = bsl_r(v180, v203, v164);
													v206 = bic_r(v180, v135);
													v207 = any(&v206);
													if v207 {
														v210 = bsl_r(v206, add_r(v163, splat(1u32 as u32)), v163);
														(v162, v163, v164, v165) = (v206, v210, v205, v204);
														continue 'l29;
													} else {
														(v168, v169) = (v205, v204);
														break 'b40;
													}
												} else {
													(v168, v169) = (v164, v165);
													break 'b40;
												}
											} else {
												(v168, v169) = (v164, v165);
												break 'b40;
											}
										}
										v170 = bic_r(v146, v135);
										v171 = v168;
										v172 = and_r(v170, v171);
										v173 = bsl_r(v172, splat(if false { u32::MAX } else { 0 }), v136);
										v174 = orr_r(v135, v172);
										v175 = bic_r(v146, v174);
										v176 = any(&v175);
										if v176 {
											v214 = bsl_r(v175, add_r(v132, splat(1u32 as u32)), v132);
											(v131, v132, v133, v134, v135, v136) = (v175, v214, v158, v169, v174, v173);
											continue 'l15;
										} else {
											(v139, v140) = (v174, v173);
											break 'b27;
										}
									}
								} else {
									(v139, v140) = (v135, v136);
									break 'b27;
								}
							} else {
								(v139, v140) = (v135, v136);
								break 'b27;
							}
						}
						v141 = bic_r(v53, v139);
						v142 = any(&v141);
						if v142 {
							if ((a4 == 4294967295u32)) {
								v220 = bsl_r(v141, splat(if true { u32::MAX } else { 0 }), v140);
								v41 = v220;
								break 'b4;
							} else {
								if v142 {
									'b50: {
										v223 = fla(cx.fp as u64 + 6912, 352);
										v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
										v229 = lda_u64(add64(a1, cat_w(add_r(v225, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v141);
										v230 = v229;
										v231 = fla(cx.fp as u64 + 18176, 352);
										v232 = (l64(a0)[first(&v141)] as u64);
										v234 = eq64(a0, splat64(v232 as u64));
										v235 = bic_r(v141, v234);
										v236 = any(&v235);
										if v236 {
											i53238745dc903850(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, a0, splat(a4 as u32), 0u32, v230);
											v240 = fla(cx.fp as u64 + 59904, 352);
											cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 59904), &v141, 352);
											break 'b50;
										} else {
											i972a413b442f535d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, v232, a4, 0u32, v230);
											v244 = fla(cx.fp as u64 + 59904, 352);
											cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 59904), &v141, 352);
											break 'b50;
										}
									}
									cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v141, 352);
									v248 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, v223);
									(v250, v251, v252, v253, v254) = (v141, v248, splat64(v19 as u64), v139, v140);
									'l53: loop {
										'b58: {
											v255 = any(&v250);
											if v255 {
												v263 = cne_r(v251, splat(4294967295u32 as u32));
												v264 = and_r(v250, v263);
												v265 = any(&v264);
												if v265 {
													(v270, v271, v272, v273) = (v264, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v252);
													'l59: loop {
														'b64: {
															v274 = any(&v270);
															if v274 {
																v287 = clt_r(v271, splat(4u32 as u32));
																v288 = and_r(v270, v287);
																v289 = any(&v288);
																if v289 {
																	'b69: {
																		v292 = v272;
																		v293 = and_r(v288, v292);
																		v294 = any(&v293);
																		if v294 {
																			v297 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v293, a0, splat(a4 as u32), v251, v271);
																			v302 = lda_u64(add64(a1, cat_w(add_r(v225, mul_r(splat(8u32 as u32), v271)), R([vdupq_n_u32(0); 1]))), v293);
																			v304 = bsl_w(v293, v302, v273);
																			v306 = bsl_r(v293, eq64(v297, v304), v272);
																			(v309, v310) = (v306, v304);
																			break 'b69;
																		} else {
																			(v309, v310) = (v272, v273);
																			break 'b69;
																		}
																	}
																	v311 = bsl_r(v288, v309, v272);
																	v312 = bic_r(v288, v253);
																	v313 = any(&v312);
																	if v313 {
																		v316 = bsl_r(v312, add_r(v271, splat(1u32 as u32)), v271);
																		(v270, v271, v272, v273) = (v312, v316, v311, v310);
																		continue 'l59;
																	} else {
																		(v276, v277) = (v311, v310);
																		break 'b64;
																	}
																} else {
																	(v276, v277) = (v272, v273);
																	break 'b64;
																}
															} else {
																(v276, v277) = (v272, v273);
																break 'b64;
															}
														}
														v278 = bic_r(v264, v253);
														v279 = v276;
														v280 = and_r(v278, v279);
														v281 = bsl_r(v280, splat(if false { u32::MAX } else { 0 }), v254);
														v282 = orr_r(v253, v280);
														v283 = bic_r(v264, v282);
														v284 = any(&v283);
														if v284 {
															v319 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v283, v223);
															v320 = bsl_r(v283, v319, v251);
															(v250, v251, v252, v253, v254) = (v283, v320, v277, v282, v281);
															continue 'l53;
														} else {
															(v257, v258) = (v282, v281);
															break 'b58;
														}
													}
												} else {
													(v257, v258) = (v253, v254);
													break 'b58;
												}
											} else {
												(v257, v258) = (v253, v254);
												break 'b58;
											}
										}
										v259 = bic_r(v141, v257);
										v260 = bsl_r(v259, splat(if true { u32::MAX } else { 0 }), v258);
										v41 = v260;
										break 'b4;
									}
								} else {
									v41 = v140;
									break 'b4;
								}
							}
						} else {
							v41 = v140;
							break 'b4;
						}
					}
				} else {
					v41 = v52;
					break 'b4;
				}
			}
		} else {
			v39 = if52d4bae0a36de64(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, v31, a3, a4, a5);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcee41cb7ae0553f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if8e255a6dbf0409e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd3e8aa1c24dc863(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd57e4c22aea2fa7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25088, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32256, 64);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28416, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		} else {
			ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		}
	}
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25164, 104);
	v75 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
	v76 = mul_r(splat(2u32 as u32), v75);
	v77 = fla(cx.fp as u64 + 25180, 104);
	v78 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
	return bsl_r(v73, mul_r(v76, v78), splat(0u32 as u32));
}

/// `enc_slope`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd9dedc5ac2c47a7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v6: R<1>;
	let mut v46: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v82: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v46 = splat64((0i64 as i64) as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 768, 16);
				v17 = fla(cx.fp as u64 + 7424, 16);
				{ let i = words1(iota(0)); stj_u64(v6, a1, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v20 = fla(cx.fp as u64 + 7432, 16);
				{ let i = words1(iota(0)); stj_u64(v6, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v23 = fla(cx.fp as u64 + 8192, 16);
				cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 7424), &v6, 16);
				v25 = fla(cx.fp as u64 + 1792, 16);
				cpyb((cx.fp as u64 + 1792), (cx.fp as u64 + 8192), &v6, 16);
				{ let i = words1(iota(0)); stj_u64(v6, a0, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words1(iota(0)); stj_u64(v6, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 7424), &v6, 16);
				v32 = fla(cx.fp as u64 + 2304, 16);
				cpyb((cx.fp as u64 + 2304), (cx.fp as u64 + 8192), &v6, 16);
				v34 = fla(cx.fp as u64 + 1280, 16);
				v35 = (l64(v25)[first(&v6)] as u64);
				v37 = eq64(v25, splat64(v35 as u64));
				v38 = bic_r(v6, v37);
				v39 = (l64(v32)[first(&v6)] as u64);
				v41 = eq64(v32, splat64(v39 as u64));
				v42 = bic_r(v6, v41);
				v43 = orr_r(v38, v42);
				v44 = any(&v43);
				if v44 {
					ifb42c1f4e56a1747(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v25, v32);
					v49 = fla(cx.fp as u64 + 8704, 16);
					cpyb((cx.fp as u64 + 1280), (cx.fp as u64 + 8704), &v6, 16);
					break 'b6;
				} else {
					i53a8d9363bc5c550(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v35, v39);
					v53 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), [(v53 as u64); 8], &v6, 16);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 768), (cx.fp as u64 + 1280), &v6, 16);
				v57 = fla(cx.fp as u64 + 776, 16);
				v58 = ld_u64(((cx.fp as u64 + 776)) as *const u8, iota(0), 16);
				v59 = lt64s(v58, splat64((0i64 as i64) as u64));
				{ let i = words1(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words1(iota(0)); stj_u64(v6, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 7424), &v6, 16);
				v63 = fla(cx.fp as u64 + 4096, 16);
				cpyb((cx.fp as u64 + 4096), (cx.fp as u64 + 8192), &v6, 16);
				v65 = fla(cx.fp as u64 + 3584, 16);
				v66 = (l64(v63)[first(&v6)] as u64);
				v68 = eq64(v63, splat64(v66 as u64));
				v69 = bic_r(v6, v68);
				v70 = (l64(v16)[first(&v6)] as u64);
				v72 = eq64(v16, splat64(v70 as u64));
				v73 = bic_r(v6, v72);
				v74 = orr_r(v69, v73);
				v75 = any(&v74);
				if v75 {
					ifb42c1f4e56a1747(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v63, v16);
					v78 = fla(cx.fp as u64 + 8704, 16);
					cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 8704), &v6, 16);
					break 'b9;
				} else {
					i53a8d9363bc5c550(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v66, v70);
					v82 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), [(v82 as u64); 8], &v6, 16);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 3584), &v6, 16);
			v86 = fla(cx.fp as u64 + 7936, 16);
			cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 768), &v6, 16);
			v88 = fla(cx.fp as u64 + 8448, 16);
			v89 = v59;
			v90 = and_r(v6, v89);
			v91 = bic_r(v6, v89);
			v92 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 16);
			v93 = ld_u64(((cx.fp as u64 + 7936)) as *const u8, iota(0), 16);
			{ let i = words1(iota(0)); stj_u64(v6, bsl_w(v91, v93, v92), |j| (((cx.fp as u64 + 8448)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v96 = fla(cx.fp as u64 + 8456, 16);
			v97 = ld_u64(((cx.fp as u64 + 7432)) as *const u8, iota(0), 16);
			v98 = fla(cx.fp as u64 + 7944, 16);
			v99 = ld_u64(((cx.fp as u64 + 7944)) as *const u8, iota(0), 16);
			{ let i = words1(iota(0)); stj_u64(v6, bsl_w(v91, v99, v97), |j| (((cx.fp as u64 + 8456)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v102 = fla(cx.fp as u64 + 9216, 16);
			cpyb((cx.fp as u64 + 9216), (cx.fp as u64 + 8448), &v6, 16);
			v104 = fla(cx.fp as u64 + 3072, 16);
			cpyb((cx.fp as u64 + 3072), (cx.fp as u64 + 9216), &v6, 16);
			cpyb((cx.fp as u64 + 768), (cx.fp as u64 + 3072), &v6, 16);
			v108 = (a2.wrapping_sub(1u32) as u64);
			v109 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v110 = shl64(v109, (16u64 as u32) % 64);
			v111 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v112 = shr64(v111, (48u64 as u32) % 64);
			v114 = shl64(bsl_w(v6, { let w0 = l64(v112); let w1 = l64(splat64(v108 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v116 = orr_r(v114, shr64(v110, (32u64 as u32) % 64));
			v117 = bsl_w(v6, { let w0 = l64(v116); let w1 = l64(splat64(v108 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
			v119 = shl64(bsl_w(v6, { let w0 = l64(v116); let w1 = l64(splat64(v108 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v122 = orr_r(v119, and_r(v110, splat64(((4294967295u32 as u64)) as u64)));
			v123 = shl64(v117, (32u64 as u32) % 64);
			v125 = orr_r(v123, bsl_w(v6, { let w0 = l64(v122); let w1 = l64(splat64(v108 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v127 = sub64(splat64(0u64 as u64), v125);
			v129 = bsl_w(v91, v125, v127);
			v46 = v129;
			break 'b3;
		}
	}
	return v46;
}

/// `k0_nodes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda1526ffeb8d6a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddb39ac71a517c88(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<1, 2>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = if777e31731de1395(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v25, a0, bsl_r(v35, (lo::<1, 2>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = ie27cf4c6f68ef60b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddd1bff80e512e73(cx: Cx) {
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
	ia4f435c0fa201ddd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddfd06dcda7c75ac(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v95, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v95, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 81920, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v95, 104);
					break 'b16;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 81920, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v95, 104);
				v166 = fla(cx.fp as u64 + 44288, 352);
				v167 = (l64(v113)[first(&v95)] as u64);
				v169 = eq64(v113, splat64(v167 as u64));
				v170 = bic_r(v95, v169);
				v171 = orr_r(v153, v170);
				v173 = splat(if ((v136 == v136)) { u32::MAX } else { 0 });
				v174 = bic_r(v95, v173);
				v175 = orr_r(v171, v174);
				v176 = (l64(v137)[first(&v95)] as u64);
				v178 = eq64(v137, splat64(v176 as u64));
				v179 = bic_r(v95, v178);
				v180 = orr_r(v175, v179);
				v181 = any(&v180);
				if v181 {
					i523f9eb2a3a03fbe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 87552, 352);
					cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v95, 352);
					break 'b19;
				} else {
					i199bf6cc4f5f1dfc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v150, v167, v136, v176);
					v188 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v188 as u64); 8], &v95, 352);
					break 'b19;
				}
			}
			ic80e825b52be1b8a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v166, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide222302c64a5a83(cx: Cx) {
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
	i1c80233016def458(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide4fc2860cb3883f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 55296);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 57856, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v119, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 41472, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v119, 64);
						break 'b12;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 41472, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v119, 64);
						break 'b12;
					}
				}
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v119, 64);
				v153 = lda_u32(v131, v119);
				v154 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v153);
				i11e0ff4e81cd34ee(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v122, v130, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i408066938324e9e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide6cfed2a8396bff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v217: R<2>;
	let mut v221: u64;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v227: R<2>;
	let mut v231: u64;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v242: u64;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<2>;
	let mut v259: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: u64;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v272: R<2>;
	let mut v276: u64;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	v7 = k;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 99840);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v7, v59);
		v61 = bic_r(v7, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words1(v57)[first(&v61)] as u32);
				v67 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v76 = lda_u32(add64(a3, splat64(16u64 as u64)), v61);
				v80 = bsl_w(v61, add64(splat64(a2 as u64), cat_w(mul_r(v57, v76), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v86 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v88 = bsl_w(v61, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v61, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(8u32 as u32)), a28);
				v94 = lda_u32(a3, v61);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v61);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v61, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v61, v119);
			v121 = orr_r(v60, v120);
			v122 = bic_r(v61, v121);
			v123 = any(&v122);
			if v123 {
				'b12: {
					v125 = fla(cx.fp as u64 + 19968, 208);
					v126 = fla(cx.fp as u64 + 26624, 208);
					v127 = (l64(v74)[first(&v122)] as u64);
					v128 = (l64(v80)[first(&v122)] as u64);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v51, v127, v128, true);
					v130 = fla(cx.fp as u64 + 102400, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 102400), &v122, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v122, 208);
					v133 = fla(cx.fp as u64 + 33280, 64);
					v134 = add64(v74, splat64(4u64 as u64));
					v135 = lda_u32(v134, v122);
					v136 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v51, v135);
					v137 = fla(cx.fp as u64 + 20172, 208);
					v138 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v139 = fla(cx.fp as u64 + 35328, 64);
					v140 = (l64(v136)[first(&v122)] as u64);
					v142 = eq64(v136, splat64(v140 as u64));
					v143 = bic_r(v122, v142);
					v144 = any(&v143);
					if v144 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v136, v138);
						v148 = fla(cx.fp as u64 + 86016, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v122, 64);
						break 'b12;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v140, v138);
						v152 = fla(cx.fp as u64 + 86016, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v122, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v122, 64);
					v156 = lda_u32(v134, v122);
					v157 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v51, v156);
					v158 = fla(cx.fp as u64 + 37632, 104);
					v160 = lda_u32(add64(v74, splat64(12u64 as u64)), v122);
					v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v51, v160);
					v162 = fla(cx.fp as u64 + 82944, 64);
					cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v122, 64);
					v164 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
					v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v122);
					v167 = fla(cx.fp as u64 + 40960, 104);
					v168 = (l64(v161)[first(&v122)] as u64);
					v170 = eq64(v161, splat64(v168 as u64));
					v171 = bic_r(v122, v170);
					v172 = (l64(v125)[first(&v122)] as u64);
					v174 = eq64(v125, splat64(v172 as u64));
					v175 = bic_r(v122, v174);
					v176 = orr_r(v171, v175);
					v177 = any(&v176);
					if v177 {
						i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v161, v125, v166);
						v180 = fla(cx.fp as u64 + 108544, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v122, 104);
						break 'b15;
					} else {
						ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v168, v172, v166);
						v184 = fla(cx.fp as u64 + 108544, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v122, 104);
						break 'b15;
					}
				}
				'b20: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v122, 104);
					v188 = fla(cx.fp as u64 + 82944, 208);
					cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 19968), &v122, 208);
					v190 = fla(cx.fp as u64 + 83128, 208);
					v191 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
					v193 = lda_u32(add64(v191, splat64(0u64 as u64)), v122);
					v196 = clt_r(v93, add_r(v193, splat(8u32 as u32)));
					v197 = and_r(v122, v196);
					v198 = any(&v197);
					if v198 {
						'b21: {
							v200 = fla(cx.fp as u64 + 44288, 280);
							v201 = (l64(v125)[first(&v197)] as u64);
							v203 = eq64(v125, splat64(v201 as u64));
							v204 = bic_r(v197, v203);
							v205 = (l64(v157)[first(&v197)] as u64);
							v207 = eq64(v157, splat64(v205 as u64));
							v208 = bic_r(v197, v207);
							v209 = orr_r(v204, v208);
							v210 = any(&v209);
							if v210 {
								i12ab63e50316cedf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v197, v125, v157);
								v217 = fla(cx.fp as u64 + 107008, 280);
								cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 107008), &v197, 280);
								break 'b21;
							} else {
								i195c167a44b2b00a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v197, v201, v205);
								v221 = (cx.fp as u64 + 107008);
								cpy(at((cx.fp as u64 + 44288), iota(0), 280), [(v221 as u64); 8], &v197, 280);
								break 'b21;
							}
						}
						i07c8ab4c7aaaa8dd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v197, v157, v158, v200, v93);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					v213 = fla(cx.fp as u64 + 53248, 216);
					v214 = any(&v175);
					if v214 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v125);
						v227 = fla(cx.fp as u64 + 98304, 216);
						cpyb((cx.fp as u64 + 53248), (cx.fp as u64 + 98304), &v122, 216);
						break 'b24;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v172);
						v231 = (cx.fp as u64 + 98304);
						cpy(at((cx.fp as u64 + 53248), iota(0), 216), [(v231 as u64); 8], &v122, 216);
						break 'b24;
					}
				}
				'b27: {
					v234 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
					v235 = fla(cx.fp as u64 + 60160, 216);
					if v214 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v125);
						v238 = fla(cx.fp as u64 + 98304, 216);
						cpyb((cx.fp as u64 + 60160), (cx.fp as u64 + 98304), &v122, 216);
						break 'b27;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v122, v172);
						v242 = (cx.fp as u64 + 98304);
						cpy(at((cx.fp as u64 + 60160), iota(0), 216), [(v242 as u64); 8], &v122, 216);
						break 'b27;
					}
				}
				v246 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v247 = add_r(v234, v246);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v122, 64);
				v249 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v251 = lda_u32(add64(v249, splat64(4u64 as u64)), v122);
				v254 = clt_r(v93, mul_r(v247, v251));
				v255 = and_r(v122, v254);
				v256 = any(&v255);
				if v256 {
					'b32: {
						v258 = fla(cx.fp as u64 + 67072, 472);
						v259 = (l64(v125)[first(&v255)] as u64);
						v261 = eq64(v125, splat64(v259 as u64));
						v262 = bic_r(v255, v261);
						v263 = (l64(v157)[first(&v255)] as u64);
						v265 = eq64(v157, splat64(v263 as u64));
						v266 = bic_r(v255, v265);
						v267 = orr_r(v262, v266);
						v268 = any(&v267);
						if v268 {
							ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v255, v125, v157);
							v272 = fla(cx.fp as u64 + 119808, 472);
							cpyb((cx.fp as u64 + 67072), (cx.fp as u64 + 119808), &v255, 472);
							break 'b32;
						} else {
							i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v255, v259, v263);
							v276 = (cx.fp as u64 + 119808);
							cpy(at((cx.fp as u64 + 67072), iota(0), 472), [(v276 as u64); 8], &v255, 472);
							break 'b32;
						}
					}
					v279 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v280 = fla(cx.fp as u64 + 37656, 104);
					v281 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v282 = fla(cx.fp as u64 + 37660, 104);
					v283 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v285 = lda_u32(add64(v279, splat64(36u64 as u64)), v255);
					v287 = cne_r(v285, splat(0u32 as u32));
					v288 = bic_r(v255, v287);
					i20b9d9635bdcf76d(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v255, v157, v158, v258, bsl_r(v288, v281, v283), v93);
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
		i128ddbfe7f00050e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `src_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idee59ce713a5c5ff(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v12: i32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v34: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v71: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v12 = 0i32;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u64(v20, v1);
			v23 = lda_u32(add64(v21, splat64(0u64 as u64)), v1);
			(v29, v30, v31, v32, v33) = (v1, splat(0u32 as u32), splat(v12 as u32), splat(v12 as u32), v5);
			'l3: loop {
				'b9: {
					v34 = any(&v29);
					if v34 {
						v42 = clt_r(v30, v23);
						v43 = and_r(v29, v42);
						v44 = any(&v43);
						if v44 {
							v47 = lda_u64(v20, v43);
							v51 = lda_u8(add64(v47, cat_w(add_r(splat(48u32 as u32), v30), R([vdupq_n_u32(0); 1]))), v43);
							v52 = v51;
							v53 = i72781c187f932e8d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v43, a0, a1, v52);
							v54 = i72781c187f932e8d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v43, a0, a2, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = lt64s(v53, v54);
							v60 = and_r(v57, v59);
							v61 = bic_r(v57, v59);
							v63 = bsl_r(v61, splat((1i64 as i32) as u32), bsl_r(v60, splat((-1i64 as i32) as u32), v31));
							v64 = bsl_r(v57, v63, v32);
							v65 = orr_r(v33, v57);
							v66 = bic_r(v43, v65);
							v67 = any(&v66);
							if v67 {
								v71 = bsl_r(v66, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32, v33) = (v66, v71, v63, v64, v65);
								continue 'l3;
							} else {
								(v36, v37) = (v65, v64);
								break 'b9;
							}
						} else {
							(v36, v37) = (v33, v32);
							break 'b9;
						}
					} else {
						(v36, v37) = (v33, v32);
						break 'b9;
					}
				}
				v38 = bic_r(v1, v36);
				v39 = bsl_r(v38, splat((0i64 as i32) as u32), v37);
				v27 = v39;
				break 'b4;
			}
		} else {
			v25 = iec738d2d15be41b5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idee9326aa3ccf9a8(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v96: u64;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	'b5: {
		v2 = k;
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a3)[first(&v2)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 7424, 208);
				v29 = fla(cx.fp as u64 + 14080, 208);
				v30 = any(&v20);
				if v30 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v2, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v17, a1, a2, true);
					v41 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v45 = fla(cx.fp as u64 + 20736, 64);
				v46 = a1.wrapping_add(4u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v47 as u32));
				v49 = fla(cx.fp as u64 + 7628, 208);
				v50 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v51 = fla(cx.fp as u64 + 22784, 64);
				v52 = (l64(v48)[first(&v2)] as u64);
				v54 = eq64(v48, splat64(v52 as u64));
				v55 = bic_r(v2, v54);
				v56 = any(&v55);
				if v56 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v50);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v52, v50);
					v63 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v2, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
			v67 = (((v46 as u64)) as *const u32).read_unaligned();
			v68 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v67 as u32));
			v69 = fla(cx.fp as u64 + 39424, 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v2, 64);
			v71 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v2);
			v75 = cne_r(v73, splat(0u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = any(&v76);
			if v77 {
				'b14: {
					cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v76, 64);
					v80 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v82 = lda_u32(add64(v80, splat64(0u64 as u64)), v76);
					v83 = fla(cx.fp as u64 + 25088, 216);
					v84 = (l64(v28)[first(&v76)] as u64);
					v86 = eq64(v28, splat64(v84 as u64));
					v87 = bic_r(v76, v86);
					v88 = any(&v87);
					if v88 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v92 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v76, 216);
						break 'b14;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v96 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v96 as u64); 8], &v76, 216);
						break 'b14;
					}
				}
				'b17: {
					v99 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v100 = fla(cx.fp as u64 + 32000, 216);
					if v88 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v103 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v76, 216);
						break 'b17;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v107 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v107 as u64); 8], &v76, 216);
						break 'b17;
					}
				}
				v111 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v76, 64);
				v114 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v76);
				v117 = mul_r(v112, v116);
				v119 = cgt_r(v82, v117);
				v120 = bic_r(v76, v119);
				v121 = bsl_r(v120, v117, v82);
				v122 = fla(cx.fp as u64 + 7608, 208);
				v123 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v124 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v123);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v76, 64);
				v126 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v128 = lda_u32(add64(v126, splat64(4u64 as u64)), v76);
				v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v128, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v133, v134) = (v76, splat(1u32 as u32));
				'l18: loop {
					'b23: {
						v135 = any(&v133);
						if v135 {
							v145 = clt_r(v134, v131);
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								v151 = bsl_r(v146, mul_r(v134, splat(2u32 as u32)), v134);
								(v133, v134) = (v146, v151);
								continue 'l18;
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					v137 = mul_r(v124, v134);
					v139 = cgt_r(v121, v137);
					v140 = bic_r(v76, v139);
					v142 = bsl_r(v76, bsl_r(v140, v137, v121), splat(0u32 as u32));
					v34 = v142;
					break 'b5;
				}
			} else {
				v34 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v32 = id8c6d82a1fd5ebf8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, a2, v21, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf0392501011c1ba(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf154a4a0fee5076(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v9: R<1>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: u64;
	let mut v54: i64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: bool;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: i64;
	let mut v94: bool;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v103: i64;
	let mut v104: bool;
	let mut v108: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v152: bool;
	let mut v154: u64;
	let mut v164: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v162: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v178: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v176: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v196: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u64;
	let mut v243: u64;
	let mut v245: u64;
	let mut v246: u64;
	let mut v248: u64;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = (cx.fp as u64 + 3072);
		{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v40 as u64) as *mut u8, 88); }
		v42 = (cx.fp as u64 + 3160);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		(((v42 as u64)) as *mut u8).write_unaligned((v48 as u8));
		v50 = v40.wrapping_add(96u64);
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64 + 24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64 + 24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64 + 24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64 + 24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64 + 24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64 + 24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64 + 24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64 + 24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64 + 24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64 + 24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64 + 26112);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v75 as u64) as *mut u8, 64); }
	v77 = (cx.fp as u64 + 11008);
	{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v77 as u64) as *mut u8, 64); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v50 as u64) as *mut u8, 64); }
	v80 = ((((v42 as u64)) as *const u8).read_unaligned() != 0);
	if v80 {
		v82 = (cx.fp as u64 + 15360);
		{ let f = [(v40 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v82 as u64) as *mut u8, 248); }
		return ;
	} else {
		'b11: {
			v85 = (cx.fp as u64 + 13312);
			v86 = a0.wrapping_add(56u64);
			v87 = (cx.fp as u64 + 13824);
			i53a8d9363bc5c550(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v9, v86, v30);
			v89 = (cx.fp as u64 + 25088);
			{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v87 as u64) as *mut u8, 16); }
			{ let f = [(v87 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v85 as u64) as *mut u8, 16); }
			v92 = (v31 as i64);
			v94 = (v92.wrapping_shr((63i64 as i64) as u32) == v33);
			v95 = (cx.fp as u64 + 3304);
			v96 = (!0u64);
			(((v95 as u64)) as *mut u64).write_unaligned(v96);
			v98 = (cx.fp as u64 + 3248);
			(((v98 as u64)) as *mut u32).write_unaligned(64u32);
			v100 = (cx.fp as u64 + 3256);
			(((v100 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v102 = (cx.fp as u64 + 13320);
			v103 = (((v102 as u64)) as *const i64).read_unaligned();
			v104 = (v103 == (0i64 as i64));
			if v104 {
				v108 = v94;
				break 'b11;
			} else {
				v108 = v104;
				break 'b11;
			}
		}
		'b14: {
			v109 = splat(if v108 { u32::MAX } else { 0 });
			v110 = and_r(v9, v109);
			v111 = any(&v110);
			if v111 {
				v113 = (((v85 as u64)) as *const u64).read_unaligned();
				v114 = (v113.leading_zeros() as u64);
				(((v98 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v114 as u32))));
				v118 = (v26 as u64);
				v119 = (((v98 as u64)) as *const u32).read_unaligned();
				(((v95 as u64)) as *mut u64).write_unaligned(v118.wrapping_mul(((v119 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
				(((v100 as u64)) as *mut i64).write_unaligned(v92);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b17: {
			v129 = (cx.fp as u64 + 3232);
			v130 = (v29 as u64);
			v131 = (v27 as u64);
			v133 = (v130.wrapping_sub(v131).leading_zeros() as u64);
			(((v129 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v133 as u32))));
			v137 = (cx.fp as u64 + 3264);
			v138 = (v26 as u64);
			v139 = (((v129 as u64)) as *const u32).read_unaligned();
			(((v137 as u64)) as *mut u64).write_unaligned(v138.wrapping_mul(((v139 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v146 = (cx.fp as u64 + 3236);
			v147 = (v138.leading_zeros() as u64);
			(((v146 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v147 as u32))));
			v151 = (cx.fp as u64 + 3272);
			v152 = (v35 > a1);
			if v152 {
				v154 = v96.checked_div(4u64).unwrap_or(0);
				v164 = v154;
				break 'b17;
			} else {
				v156 = (v35 as u64);
				v157 = (((v129 as u64)) as *const u32).read_unaligned();
				v162 = v156.wrapping_mul(((v157 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v164 = v162;
				break 'b17;
			}
		}
		'b20: {
			(((v151 as u64)) as *mut u64).write_unaligned(v164);
			v166 = (cx.fp as u64 + 3280);
			if v152 {
				v168 = v96.checked_div(4u64).unwrap_or(0);
				v178 = v168;
				break 'b20;
			} else {
				v170 = (v35 as u64);
				v171 = (((v146 as u64)) as *const u32).read_unaligned();
				v176 = v170.wrapping_mul(((v171 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v178 = v176;
				break 'b20;
			}
		}
		'b23: {
			(((v166 as u64)) as *mut u64).write_unaligned(v178);
			v182 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v183 = (cx.fp as u64 + 3240);
			v186 = ((((v37 as u64)).wrapping_sub(v131)).leading_zeros() as u64);
			(((v183 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v186 as u32))));
			v190 = (cx.fp as u64 + 3244);
			v191 = (v39.leading_zeros() as u64);
			(((v190 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v191 as u32)))));
			v196 = (cx.fp as u64 + 3288);
			(((v196 as u64)) as *mut u64).write_unaligned(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v200 = (cx.fp as u64 + 3296);
			v201 = (v182 as u64);
			v202 = (((v183 as u64)) as *const u32).read_unaligned();
			v207 = v201.wrapping_mul(((v202 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v208 = (((v190 as u64)) as *const u32).read_unaligned();
			(((v200 as u64)) as *mut u64).write_unaligned(v207.wrapping_add(v201.wrapping_mul(((v208 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v216 = (((v137 as u64)) as *const u64).read_unaligned();
			v217 = (((v151 as u64)) as *const u64).read_unaligned();
			v218 = (((v166 as u64)) as *const u64).read_unaligned();
			if ((v217.wrapping_add(v218) < v216)) {
				v222 = (((v151 as u64)) as *const u64).read_unaligned();
				v223 = (((v166 as u64)) as *const u64).read_unaligned();
				v224 = v222.wrapping_add(v223);
				v227 = v224;
				break 'b23;
			} else {
				v227 = v216;
				break 'b23;
			}
		}
		v228 = (((v95 as u64)) as *const u64).read_unaligned();
		v230 = splat(if ((v228 < v227)) { u32::MAX } else { 0 });
		v231 = and_r(v9, v230);
		v232 = bic_r(v9, v230);
		v233 = (((base_on(&v231, (v95 as u64)) as u64)) as *const u64).read_unaligned();
		v234 = if any(&v232) { v227 } else { v233 };
		v235 = (((v196 as u64)) as *const u64).read_unaligned();
		v236 = (((v200 as u64)) as *const u64).read_unaligned();
		v239 = splat(if ((v235.wrapping_add(v236) < v234)) { u32::MAX } else { 0 });
		v240 = and_r(v9, v239);
		v241 = bic_r(v9, v239);
		v242 = (((base_on(&v240, (v196 as u64)) as u64)) as *const u64).read_unaligned();
		v243 = (((base_on(&v240, (v200 as u64)) as u64)) as *const u64).read_unaligned();
		v245 = if any(&v241) { v234 } else { v242.wrapping_add(v243) };
		v246 = (cx.fp as u64 + 3312);
		(((v246 as u64)) as *mut u64).write_unaligned(v245);
		v248 = (cx.fp as u64 + 15360);
		{ let f = [(v40 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v248 as u64) as *mut u8, 248); }
		return ;
	}
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf1c6e5163794ccf(cx: Cx) {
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
	ifd24b68a66f1b07f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf3982b0a86ffb31(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = (l64(a3)[first(&v3)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v27.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v37 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v38 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, splat(v37 as u32));
					v40 = lda_u32(add64(v38, splat64(320u64 as u64)), v3);
					v41 = add_r(splat(320u32 as u32), v40);
					v43 = lda_u32(add64(v38, splat64(616u64 as u64)), v3);
					v45 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, v43).0[r], vdupq_n_s32(-2))));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = cgt_r(v48, splat(0u32 as u32));
			v51 = and_r(v3, v50);
			v52 = bsl_r(v51, v48, splat(0u32 as u32));
			v34 = v52;
			break 'b5;
		} else {
			v32 = i536bd470a8eff99b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2, v19, a4, a5);
			v34 = splat(v32 as u32);
			break 'b5;
		}
	}
	return v34;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf3c0080ef912844(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v57: R<1>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v57 = bsl_r(v52, add_r(v27, splat(1u32 as u32)), v27);
								(v26, v27, v28, v29) = (v52, v57, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = i0acb5e998608b257(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

