//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdee9a24f20e7951(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v159: u32;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v197: u32;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v208: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v193: R<1>;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v214: u32;
	let mut v219: u64;
	let mut v220: bool;
	let mut v229: u64;
	let mut v230: bool;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v265: u64;
	let mut v266: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v295: u32;
	let mut v299: R<1>;
	let mut v301: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v310: bool;
	let mut v327: R<1>;
	let mut v312: u32;
	let mut v316: R<1>;
	let mut v318: R<2>;
	let mut v323: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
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
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146) = (v125, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v147 = any(&v143);
						if v147 {
							v153 = clt_r(v144, splat(v136 as u32));
							v154 = and_r(v143, v153);
							v155 = any(&v154);
							if v155 {
								'b23: {
									v159 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v144), splat(3u32 as u32))));
									v166 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v154, v163), 1);
									v169 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
									v170 = and_r(v154, v169);
									v171 = bic_r(v154, v170);
									v172 = bic_r(v171, v124);
									v173 = any(&v172);
									if v173 {
										v176 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, v131, v134, v144, v140);
										v177 = v176;
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v177);
										v180 = and_r(v166, splat(268435455u32 as u32));
										v182 = bsl_r(v178, add_r(v145, v180), v145);
										v184 = bsl_r(v179, add_r(v146, v180), v146);
										(v187, v188) = (v182, v184);
										break 'b23;
									} else {
										(v187, v188) = (v145, v146);
										break 'b23;
									}
								}
								v189 = bic_r(v154, v124);
								v190 = any(&v189);
								if v190 {
									v193 = bsl_r(v189, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146) = (v189, v193, v187, v188);
									continue 'l13;
								} else {
									(v149, v150) = (v188, v187);
									break 'b18;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b18;
							}
						} else {
							(v149, v150) = (v146, v145);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v197 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v197 != 0u32)) {
								v208 = 0u32;
								break 'b28;
							} else {
								v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v203);
								v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v208 = v206;
								break 'b28;
							}
						}
						v209 = v76.wrapping_add(28u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v210);
						v213 = (((v211.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v214 = 4u32.wrapping_mul(v139);
						v219 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v214 as u32), add_r(splat(v208 as u32), v149))), R([vdupq_n_u32(0); 1])))[first(&v125) & 7] as u64);
						v220 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v219);
						if ((!v220)) {
							return ;
						} else {
							if v126 {
								v229 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v214 as u32), add_r(splat(v213 as u32), v150))), R([vdupq_n_u32(0); 1])))[first(&v125) & 7] as u64);
								v230 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v229);
								if ((!v230)) {
									return ;
								} else {
									if v126 {
										v237 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v238 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v237);
										i8022ca29781da97b(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v238, v136, v140, 5u32);
										v241 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										v243 = (((v209 as u64)) as *const u32).read_unaligned();
										v244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v243);
										v246 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										(v250, v251, v252, v253) = (v125, splat(0u32 as u32), splat(v213 as u32), splat(v208 as u32));
										'l37: loop {
											'b42: {
												v254 = any(&v250);
												if v254 {
													v260 = clt_r(v251, splat(v136 as u32));
													v261 = and_r(v250, v260);
													v262 = any(&v261);
													if v262 {
														'b49: {
															v265 = v134.wrapping_add(324u64);
															v266 = (((v265 as u64)) as *const u32).read_unaligned();
															v270 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v266 as u32), v251), splat(3u32 as u32))));
															v273 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v261, v270), 1);
															v276 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v273.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
															v277 = and_r(v261, v276);
															v278 = bic_r(v261, v277);
															v279 = bic_r(v278, v124);
															v280 = any(&v279);
															if v280 {
																'b50: {
																	v283 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v279, v131, v134, v251, v140);
																	v284 = v283;
																	v285 = and_r(v279, v284);
																	v286 = bic_r(v279, v284);
																	v287 = any(&v285);
																	if v287 {
																		v295 = (((v265 as u64)) as *const u32).read_unaligned();
																		v299 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v295 as u32), v251), splat(3u32 as u32))));
																		v301 = add64(splat64(v134 as u64), cat_w(v299, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v299); stj_u32(v285, orr_r(splat(1342177280u32 as u32), v252), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v306 = bsl_r(v285, add_r(v252, and_r(v273, splat(268435455u32 as u32))), v252);
																		v309 = v306;
																		break 'b50;
																	} else {
																		v309 = v252;
																		break 'b50;
																	}
																}
																v310 = any(&v286);
																if v310 {
																	v312 = (((v265 as u64)) as *const u32).read_unaligned();
																	v316 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v312 as u32), v251), splat(3u32 as u32))));
																	v318 = add64(splat64(v134 as u64), cat_w(v316, R([vdupq_n_u32(0); 1])));
																	{ let i = words1(v316); stj_u32(v286, orr_r(splat(1342177280u32 as u32), v253), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v323 = bsl_r(v286, add_r(v253, and_r(v273, splat(268435455u32 as u32))), v253);
																	(v290, v291) = (v309, v323);
																	break 'b49;
																} else {
																	(v290, v291) = (v309, v253);
																	break 'b49;
																}
															} else {
																(v290, v291) = (v252, v253);
																break 'b49;
															}
														}
														v292 = bic_r(v261, v124);
														v293 = any(&v292);
														if v293 {
															v327 = bsl_r(v292, add_r(v251, splat(1u32 as u32)), v251);
															(v250, v251, v252, v253) = (v292, v327, v290, v291);
															continue 'l37;
														} else {
															(v256, v257) = (v291, v290);
															break 'b42;
														}
													} else {
														(v256, v257) = (v253, v252);
														break 'b42;
													}
												} else {
													(v256, v257) = (v253, v252);
													break 'b42;
												}
											}
											if v126 {
												(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v125)] as u32));
												(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v257)[last(&v125)] as u32));
												(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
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

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdfba6a95dd40709(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v90: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v118: R<2>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v134: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v163: R<1>;
	let mut v148: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v206: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v24 = (((a2 & 63u32)) as u64);
		v26 = add64(shr64(v22, (v24 as u32) % 64), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v27)));
		v35 = sub64(v22, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v24 as u32) % 64));
		v36 = add_r(splat(a2 as u32), v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<1, 2>(shrv64(v35, and_r(lo::<1, 2>(cat_w(v39, R([vdupq_n_u32(0); 1]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<1, 2>(v35)), v52);
		v57 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = i09983e0c485200f1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(splat(a1 as u32), and_r((lo::<1, 2>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v83 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, splat(a1 as u32), splat(a2 as u32), a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				if ((((((v82 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v94 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
						v95 = bsl_r(v67, v94, splat(0u32 as u32));
						v97 = bsl_w(v67, cat_w(v95, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v101 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v67, splat(v101 as u32), splat(0u32 as u32));
						v106 = cne_r(and_r(ceq_r(v102, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v107 = and_r(v67, v106);
						v108 = bic_r(v67, v106);
						v109 = bsl_w(v107, v97, splat64(0u64 as u64));
						v110 = any(&v108);
						if v110 {
							'b17: {
								v124 = cne_r(and_r(ceq_r(v102, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v125 = and_r(v108, v124);
								v126 = bic_r(v108, v124);
								v129 = bsl_w(v125, sx64(v95), splat64(0u64 as u64));
								v130 = any(&v126);
								if v130 {
									'b19: {
										v140 = bsl_r(v126, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v143 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v140), 1);
										v144 = bsl_r(v126, v143, splat(0u32 as u32));
										if v130 {
											(v150, v151, v152, v153, v154) = (v126, splat(0u32 as u32), v144, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v158 = cne_r(and_r(clt_r(v151, v152), splat(1)), splat((0i64 as i32) as u32));
													v159 = and_r(v150, v158);
													v160 = bic_r(v150, v158);
													v161 = any(&v159);
													if v161 {
														v169 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(sub_r(v152, v151).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v172 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v175 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v159, v172), 1);
														v177 = and_r(cle_r(v175, a3), splat(1));
														v178 = add_r(v169, splat(1u32 as u32));
														v180 = cne_r(v177, splat((0i64 as i32) as u32));
														v181 = bic_r(v159, v180);
														v182 = bsl_r(v181, v151, v178);
														v183 = bsl_r(v181, v169, v152);
														v184 = bsl_r(v159, v182, v151);
														v185 = bsl_r(v159, v183, v152);
														(v188, v189) = (v184, v185);
														break 'b24;
													} else {
														(v188, v189) = (v151, v152);
														break 'b24;
													}
												}
												v190 = bsl_r(v160, v188, v153);
												v191 = orr_r(v154, v160);
												v192 = bic_r(v150, v191);
												v193 = any(&v192);
												if v193 {
													(v150, v151, v152, v153, v154) = (v192, v188, v189, v190, v191);
													continue 'l18;
												} else {
													v163 = v190;
													break 'b19;
												}
											}
										} else {
											v163 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v130 {
										v199 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v202 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v199), 1);
										v206 = bsl_w(v126, orr_r(shl64(cat_w(v202, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v97), v129);
										v147 = v206;
										break 'b17;
									} else {
										v147 = v129;
										break 'b17;
									}
								} else {
									v147 = v129;
									break 'b17;
								}
							}
							v148 = bsl_w(v108, v147, v109);
							v133 = v148;
							break 'b14;
						} else {
							v133 = v109;
							break 'b14;
						}
					}
					v134 = bsl_w(v67, v133, splat64(0u64 as u64));
					v117 = v134;
					break 'b11;
				} else {
					v114 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
					v115 = bsl_w(v67, v114, splat64(0u64 as u64));
					v117 = v115;
					break 'b11;
				}
			}
			v118 = bsl_w(v67, v117, v77);
			v90 = v118;
			break 'b8;
		} else {
			v90 = v77;
			break 'b8;
		}
	}
	return v90;
}

/// `wv_xv`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe197d5b6465e5ab(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: i64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v23 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v25 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v28 = lda_u32(add64(v25, cat_w(v23, R([vdupq_n_u32(0); 1]))), v0);
				v30 = ceq_r(v28, splat(1u32 as u32));
				v31 = and_r(v0, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v31);
					v41 = lda_u32(add64(a0, splat64(264u64 as u64)), v31);
					v43 = lda_u32(add64(a0, splat64(268u64 as u64)), v31);
					v45 = lda_u32(add64(a0, splat64(272u64 as u64)), v31);
					v46 = i50fdd7964f2d31d1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v31, a0, a2);
					v47 = i549ad5b78dae6ff1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v31, a0, v39, v41, v43, v45, v46);
					(v50, v51) = (v31, v47);
					break 'b6;
				} else {
					(v50, v51) = (v4, splat64(v13 as u64));
					break 'b6;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = any(&v52);
			if v53 {
				v55 = i4c4d327c2db276e9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, a0, v23);
				v56 = bsl_w(v52, v55, v51);
				v36 = v56;
				break 'b5;
			} else {
				v36 = v51;
				break 'b5;
			}
		} else {
			v34 = i31c6baed265d46bb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe38a09a36533d55(cx: Cx) {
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
	ic8af542add0d981f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_sj`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe3becf3ef84e25b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v12 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
				v13 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v12, a1);
				v14 = fla((cx.fp as u64).wrapping_add(14080), 80);
				if v9 {
					if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
					v21 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				} else {
					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v5, v13);
					v25 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				}
			}
			v28 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v14, a1, splat(3u32 as u32));
			v18 = v28;
			break 'b5;
		} else {
			v16 = i5c15224620eab1ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `po_admitted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe70d329719ee9e5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: i64;
	let mut v25: i64;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: i64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v54: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v113: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	'b3: {
		v4 = k;
		v18 = 0i32;
		v20 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v26 = (v20 == 4294967295u32);
		if v26 {
			v32 = splat(if v26 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v29 = iae4f096561092ae0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v4, a0, a1, a2);
			v30 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = v30;
			break 'b3;
		}
	}
	'b7: {
		v33 = v32;
		v34 = and_r(v4, v33);
		v35 = bic_r(v4, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i8bf9c355de881c98(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, a1, a2);
			v40 = (((v21.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v41 = (v40 as i64);
			v43 = (((v21.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v44 = (v43 as i64);
			v45 = fla((cx.fp as u64).wrapping_add(10240), 368);
			v46 = (cx.fp as u64).wrapping_add(22016);
			i522264eed8f62185(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, v20, 0u32, v23, 1u32, v25);
			v48 = (cx.fp as u64).wrapping_add(66560);
			core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(10240), iota(0), 368), [(v46 as u64); 8], &v35, 368);
			v51 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v45);
			(v56, v57, v58, v59) = (v35, v51, v34, splat(if true { u32::MAX } else { 0 }));
			'l6: loop {
				'b12: {
					v60 = any(&v56);
					if v60 {
						v68 = cne_r(v57, splat(4294967295u32 as u32));
						v69 = and_r(v56, v68);
						v70 = any(&v69);
						if v70 {
							'b17: {
								v73 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, a0, v20, v57);
								v74 = fla((cx.fp as u64).wrapping_add(42240), 80);
								ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, a0, v73);
								v76 = fla((cx.fp as u64).wrapping_add(54272), 80);
								cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v69, 80);
								v78 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, v74, v57, splat(2u32 as u32));
								v80 = ne64(v78, v38);
								v81 = and_r(v69, v80);
								v82 = bic_r(v69, v81);
								v83 = bic_r(v82, v58);
								v84 = any(&v83);
								if v84 {
									'b18: {
										v87 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v20, v57);
										ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v87);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v83, 80);
										v90 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, v74, v57, splat(3u32 as u32));
										v91 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v20, v57);
										ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v91);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v83, 80);
										v94 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, v74, v57, splat(4u32 as u32));
										v95 = eq64(v90, splat64(v41 as u64));
										v96 = eq64(v90, splat64(v44 as u64));
										v97 = v96;
										v98 = and_r(v83, v97);
										v99 = bic_r(v83, v97);
										v100 = any(&v98);
										if v100 {
											v108 = i466536bfe648f5c5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v98, a0, a1, v94, a3);
											v109 = and_r(v108, splat(1));
											v112 = v109;
											break 'b18;
										} else {
											v112 = splat(v18 as u32);
											break 'b18;
										}
									}
									'b23: {
										v113 = any(&v99);
										if v113 {
											v115 = i84cfe969179c0a26(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v99, a0, a1, a2, a3, true, v95, v94);
											v117 = bsl_r(v99, and_r(v115, splat(1)), v112);
											v120 = v117;
											break 'b23;
										} else {
											v120 = v112;
											break 'b23;
										}
									}
									v121 = cne_r(v120, R([vdupq_n_u32(0); 1]));
									v122 = i84cfe969179c0a26(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v83, a0, a1, a2, a3, false, v95, v94);
									v124 = orr_r(v122, and_r(v96, v121));
									v127 = and_r(ceq_r(v121, R([vdupq_n_u32(0); 1])), v124);
									v128 = and_r(v83, v127);
									v129 = bsl_r(v128, splat(if false { u32::MAX } else { 0 }), v59);
									v130 = orr_r(v58, v128);
									(v103, v104) = (v130, v129);
									break 'b17;
								} else {
									(v103, v104) = (v58, v59);
									break 'b17;
								}
							}
							v105 = bic_r(v69, v103);
							v106 = any(&v105);
							if v106 {
								v132 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v105, v45);
								v133 = bsl_r(v105, v132, v57);
								(v56, v57, v58, v59) = (v105, v133, v103, v104);
								continue 'l6;
							} else {
								(v62, v63) = (v103, v104);
								break 'b12;
							}
						} else {
							(v62, v63) = (v58, v59);
							break 'b12;
						}
					} else {
						(v62, v63) = (v58, v59);
						break 'b12;
					}
				}
				v64 = bic_r(v35, v62);
				v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v63);
				v54 = v65;
				break 'b7;
			}
		} else {
			v54 = splat(if true { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v54;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe71d17e586ad6d1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v12: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v16 = (l64(a0)[first(&v0) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v12 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla((cx.fp as u64).wrapping_add(10240), 48);
					cpy(at((cx.fp as u64).wrapping_add(10240), iota(0), 48), l64(v54), &v51, 48);
					v57 = fla((cx.fp as u64).wrapping_add(10272), 48);
					v58 = ld_u32(((cx.fp as u64).wrapping_add(10272)) as *const u8, iota(0), 48);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla((cx.fp as u64).wrapping_add(10276), 48);
					v63 = ld_u32(((cx.fp as u64).wrapping_add(10276)) as *const u8, iota(0), 48);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = ifb87148c53538764(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = i2a5fa910c4476db1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe816dd96e5f5beb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v44: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v131: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v202: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v317: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v319: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v334: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v266: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v36 = lda_u32(add64(a0, splat64(236u64 as u64)), v3);
	(v38, v39, v40, v41) = (v3, v36, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = add64(a0, splat64(224u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(232u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 1]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v52);
						v81 = lda_u32(add64(a0, splat64(240u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v86);
							v110 = i130c58d96358b99c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i86b13bf9bc8b6f9b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v113, a0, v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						v131 = bsl_r(v119, v72, v39);
						(v38, v39, v40, v41) = (v119, v131, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v134 = idf3b741c277da1b4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v47, a0, v44, 26u32);
				v135 = bsl_r(v47, v134, splat(4294967295u32 as u32));
				v138 = v135;
				break 'b14;
			} else {
				v138 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v140 = ceq_r(v138, splat(4294967295u32 as u32));
			v141 = and_r(v3, v140);
			v142 = any(&v141);
			if v142 {
				sta_u32(a3, v141, a2);
				(v147, v148) = (v141, 14u32);
				break 'b19;
			} else {
				(v147, v148) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v149 = bic_r(v3, v147);
			v150 = any(&v149);
			if v150 {
				v152 = fla((cx.fp as u64).wrapping_add(1536), 8);
				v153 = i7f907c716512d991(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v149, a0, v138, v152, a3);
				v155 = cne_r(v153, splat(4294967295u32 as u32));
				v156 = and_r(v149, v155);
				v157 = bsl_r(v156, v153, splat(v148 as u32));
				v158 = orr_r(v147, v156);
				v159 = bic_r(v149, v158);
				v160 = any(&v159);
				if v160 {
					v165 = add64(a0, splat64(8u64 as u64));
					v166 = lda_u64(v165, v159);
					v167 = add64(a0, splat64(32u64 as u64));
					v168 = lda_u64(v165, v159);
					v169 = ibcf05bb87e44a26c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v159, v166, v167, v168, a2);
					(v172, v173, v174, v175, v176, v177, v178) = (v159, v169, v158, v157, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v179 = any(&v172);
							if v179 {
								v190 = cne_r(v173, splat(4294967295u32 as u32));
								v191 = and_r(v172, v190);
								v192 = any(&v191);
								if v192 {
									'b35: {
										v195 = i4187725448b34043(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v191, a0, v173);
										v196 = ceq_r(v195, R([vdupq_n_u32(0); 1]));
										v197 = v196;
										v198 = bic_r(v191, v197);
										v199 = any(&v198);
										if v199 {
											v202 = i86b13bf9bc8b6f9b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v198, a0, v173);
											v207 = bsl_r(v198, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v202, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v196);
											v210 = v207;
											break 'b35;
										} else {
											v210 = v196;
											break 'b35;
										}
									}
									'b43: {
										v211 = v210;
										v212 = and_r(v191, v211);
										v213 = bic_r(v191, v212);
										v214 = bic_r(v213, v174);
										v215 = any(&v214);
										if v215 {
											'b46: {
												v217 = i86b13bf9bc8b6f9b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v214, a0, v173);
												v220 = cne_r(and_r(v217, splat(65535u32 as u32)), splat(41u32 as u32));
												v221 = and_r(v214, v220);
												v222 = any(&v221);
												if v222 {
													sta_u32(a3, v221, a2);
													v234 = bsl_r(v221, splat(15u32 as u32), v175);
													v235 = orr_r(v174, v221);
													(v238, v239) = (v235, v234);
													break 'b46;
												} else {
													(v238, v239) = (v174, v175);
													break 'b46;
												}
											}
											v240 = bic_r(v214, v212);
											v241 = bic_r(v240, v238);
											v242 = any(&v241);
											if v242 {
												'b59: {
													v245 = ceq_r(v176, splat(0u32 as u32));
													v246 = and_r(v241, v245);
													v247 = any(&v246);
													if v247 {
														v250 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v246, a0, v173);
														v251 = bsl_w(v246, v250, v177);
														v254 = v251;
														break 'b59;
													} else {
														v254 = v177;
														break 'b59;
													}
												}
												'b65: {
													v256 = ceq_r(v176, splat(1u32 as u32));
													v257 = and_r(v241, v256);
													v258 = any(&v257);
													if v258 {
														v260 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v257, a0, v173);
														v261 = bsl_w(v257, v260, v178);
														v264 = v261;
														break 'b65;
													} else {
														v264 = v178;
														break 'b65;
													}
												}
												v266 = bsl_r(v241, add_r(v176, splat(1u32 as u32)), v176);
												(v225, v226, v227, v228, v229) = (v238, v239, v266, v254, v264);
												break 'b43;
											} else {
												(v225, v226, v227, v228, v229) = (v238, v239, v176, v177, v178);
												break 'b43;
											}
										} else {
											(v225, v226, v227, v228, v229) = (v174, v175, v176, v177, v178);
											break 'b43;
										}
									}
									v230 = bic_r(v191, v225);
									v231 = any(&v230);
									if v231 {
										v268 = ia480d9246104daf6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v230, a0, a2, v173);
										v269 = bsl_r(v230, v268, v173);
										(v172, v173, v174, v175, v176, v177, v178) = (v230, v269, v225, v226, v227, v228, v229);
										continue 'l25;
									} else {
										(v181, v182, v183, v184, v185) = (v225, v229, v227, v226, v228);
										break 'b30;
									}
								} else {
									(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
									break 'b30;
								}
							} else {
								(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
								break 'b30;
							}
						}
						v186 = bic_r(v159, v181);
						v187 = any(&v186);
						if v187 {
							'b40: {
								v272 = add64(a0, splat64(208u64 as u64));
								v273 = lda_u64(v272, v186);
								v274 = eq64(v182, v273);
								v275 = v274;
								v276 = and_r(v186, v275);
								v277 = lda_u64(v272, v276);
								v279 = and_r(v274, ne64(v277, splat64((0i64 as i64) as u64)));
								v281 = and_r(v279, ceq_r(v183, splat(3u32 as u32)));
								v282 = add64(a0, splat64(216u64 as u64));
								v283 = lda_u64(v282, v186);
								v284 = eq64(v182, v283);
								v285 = v284;
								v286 = and_r(v186, v285);
								v287 = lda_u64(v282, v286);
								v289 = and_r(v284, ne64(v287, splat64((0i64 as i64) as u64)));
								v290 = clt_r(v183, splat(3u32 as u32));
								v294 = orr_r(v290, ceq_r(orr_r(v281, v289), R([vdupq_n_u32(0); 1])));
								v295 = and_r(v186, v294);
								v296 = any(&v295);
								if v296 {
									sta_u32(a3, v295, a2);
									v300 = bsl_r(v295, splat(15u32 as u32), v184);
									v301 = orr_r(v181, v295);
									(v304, v305) = (v301, v300);
									break 'b40;
								} else {
									(v304, v305) = (v181, v184);
									break 'b40;
								}
							}
							v306 = bic_r(v186, v304);
							v307 = any(&v306);
							if v307 {
								v309 = lda_u64(v165, v306);
								v310 = lda_u64(v165, v306);
								v311 = ibcf05bb87e44a26c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v306, v309, v167, v310, a2);
								(v314, v315, v316) = (v306, v311, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v317 = any(&v314);
										if v317 {
											v322 = cne_r(v315, splat(4294967295u32 as u32));
											v323 = and_r(v314, v322);
											v324 = any(&v323);
											if v324 {
												'b64: {
													v327 = i4187725448b34043(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v323, a0, v315);
													v328 = ceq_r(v327, R([vdupq_n_u32(0); 1]));
													v329 = v328;
													v330 = bic_r(v323, v329);
													v331 = any(&v330);
													if v331 {
														v334 = i86b13bf9bc8b6f9b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v330, a0, v315);
														v339 = bsl_r(v330, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v334, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v328);
														v342 = v339;
														break 'b64;
													} else {
														v342 = v328;
														break 'b64;
													}
												}
												'b70: {
													v343 = v342;
													v344 = and_r(v323, v343);
													v345 = bic_r(v323, v344);
													v346 = bic_r(v345, v304);
													v347 = any(&v346);
													if v347 {
														'b71: {
															v350 = cge_r(v316, splat(2u32 as u32));
															v351 = and_r(v346, v350);
															v352 = any(&v351);
															if v352 {
																v360 = lda_u64(add64(a0, splat64(168u64 as u64)), v351);
																v361 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
																v362 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, a0, v315);
																ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, a1, 8u32, v360, v361, v185, v182, v362, cat_w(a2, R([vdupq_n_u32(0); 1])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v368 = bsl_r(v346, add_r(v316, splat(1u32 as u32)), v316);
														v355 = v368;
														break 'b70;
													} else {
														v355 = v316;
														break 'b70;
													}
												}
												v356 = bic_r(v323, v304);
												v357 = any(&v356);
												if v357 {
													v370 = ia480d9246104daf6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v356, a0, a2, v315);
													v371 = bsl_r(v356, v370, v315);
													(v314, v315, v316) = (v356, v371, v355);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v319 = bsl_r(v306, splat(4294967295u32 as u32), v305);
									v163 = v319;
									break 'b24;
								}
							} else {
								v163 = v305;
								break 'b24;
							}
						} else {
							v163 = v184;
							break 'b24;
						}
					}
				} else {
					v163 = v157;
					break 'b24;
				}
			} else {
				v163 = splat(v148 as u32);
				break 'b24;
			}
		}
		return v163;
	}
}

/// `enc_resid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibea618a69efb74bd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	v1 = k;
	v8 = fla((cx.fp as u64).wrapping_add(1024), 16);
	v9 = fla((cx.fp as u64).wrapping_add(5376), 16);
	{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(5376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v12 = fla((cx.fp as u64).wrapping_add(5384), 16);
	{ let i = words1(iota(0)); stj_u64(v1, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(5384)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6144), 16);
	cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(5376), &v1, 16);
	v17 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(1536), &v1, 16);
	v20 = fla((cx.fp as u64).wrapping_add(2048), 16);
	v21 = fla((cx.fp as u64).wrapping_add(2560), 16);
	i1a111d37fadb92e9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a2, a3);
	v23 = fla((cx.fp as u64).wrapping_add(6656), 16);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	cpyb((cx.fp as u64).wrapping_add(2048), (cx.fp as u64).wrapping_add(2560), &v1, 16);
	v26 = fla((cx.fp as u64).wrapping_add(3072), 16);
	v27 = ld_u64(((cx.fp as u64).wrapping_add(1024)) as *const u8, iota(0), 16);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(2048)) as *const u8, iota(0), 16);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v27, v28), |j| (((cx.fp as u64).wrapping_add(3072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(3080), 16);
	v32 = fla((cx.fp as u64).wrapping_add(1032), 16);
	v33 = ld_u64(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 16);
	v34 = v33;
	v35 = fla((cx.fp as u64).wrapping_add(2056), 16);
	v36 = ld_u64(((cx.fp as u64).wrapping_add(2056)) as *const u8, iota(0), 16);
	v38 = add64(v34, v36);
	v39 = ld_u64(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 16);
	v40 = ld_u64(((cx.fp as u64).wrapping_add(1024)) as *const u8, iota(0), 16);
	v42 = lt64(v39, v40);
	v43 = bic_r(v1, v42);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v38, cat_w(bsl_r(v43, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64).wrapping_add(3080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v1, a0, |j| (((cx.fp as u64).wrapping_add(5376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v1, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(5384)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(5376), &v1, 16);
	v54 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v56 = fla((cx.fp as u64).wrapping_add(5120), 16);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v1, 16);
	v58 = fla((cx.fp as u64).wrapping_add(5632), 16);
	cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(3072), &v1, 16);
	v60 = ld_u64(((cx.fp as u64).wrapping_add(5120)) as *const u8, iota(0), 16);
	v61 = ld_u64(((cx.fp as u64).wrapping_add(5632)) as *const u8, iota(0), 16);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v60, v61), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(6152), 16);
	v65 = fla((cx.fp as u64).wrapping_add(5128), 16);
	v66 = ld_u64(((cx.fp as u64).wrapping_add(5128)) as *const u8, iota(0), 16);
	v67 = v66;
	v68 = fla((cx.fp as u64).wrapping_add(5640), 16);
	v69 = ld_u64(((cx.fp as u64).wrapping_add(5640)) as *const u8, iota(0), 16);
	v71 = sub64(v67, v69);
	v72 = ld_u64(((cx.fp as u64).wrapping_add(5120)) as *const u8, iota(0), 16);
	v73 = ld_u64(((cx.fp as u64).wrapping_add(5632)) as *const u8, iota(0), 16);
	v75 = lt64(v72, v73);
	v76 = bic_r(v1, v75);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v71, cat_w(bsl_r(v76, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v82 = fla((cx.fp as u64).wrapping_add(6656), 16);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v84 = fla((cx.fp as u64).wrapping_add(3584), 16);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v86 = fla((cx.fp as u64).wrapping_add(4608), 16);
	cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibeda3e8ee9fcada5(cx: Cx) {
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
	i86def984d8617ca7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf02c389886f9e19(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v49: R<2>;
	let mut v56: bool;
	let mut v51: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v58: R<2>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v81: R<1>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a1)[first(&v2) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b7: {
				v26 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v30 = lda_u32(add64(a1, cat_w(add_r(v26, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v31 = add_r(v26, splat(8u32 as u32));
				v35 = lda_u8(add64(a1, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v37 = ie6a3059b97ea9a05(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v35);
				v39 = cgt_r(v30, splat(1u32 as u32));
				v40 = and_r(v2, v39);
				v41 = any(&v40);
				if v41 {
					(v53, v54, v55) = (v40, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
					'l6: loop {
						'b12: {
							v56 = any(&v53);
							if v56 {
								v64 = clt_r(v54, v30);
								v65 = and_r(v53, v64);
								v66 = any(&v65);
								if v66 {
									v72 = lda_u8(add64(a1, cat_w(add_r(v31, v54), R([vdupq_n_u32(0); 1]))), v65);
									v74 = ie6a3059b97ea9a05(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, a0, a3, v72);
									v76 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, 0u64, 0u32, v55, v74);
									v77 = bsl_w(v65, v76, v55);
									if v66 {
										v81 = bsl_r(v65, add_r(v54, splat(1u32 as u32)), v54);
										(v53, v54, v55) = (v65, v81, v77);
										continue 'l6;
									} else {
										v58 = v77;
										break 'b12;
									}
								} else {
									v58 = v55;
									break 'b12;
								}
							} else {
								v58 = v55;
								break 'b12;
							}
						}
						v59 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v40, 0u64, 0u32, v58, 24301u64);
						v61 = bsl_w(v40, v59, v37);
						v49 = v61;
						break 'b7;
					}
				} else {
					v49 = v37;
					break 'b7;
				}
			}
			v51 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v49);
			v45 = v51;
			break 'b5;
		} else {
			v43 = icc470a029ab507da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, v18, a2, a3);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf069cf423b89c08(cx: Cx) {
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
	i4e243e3b923d7ff8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf1386fd0f2e818b(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf2b324ed7ef20c0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v28: R<2>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v248: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v228: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v157: R<2>;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: R<1>;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i25053082972f322e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v17 = i17adb471b51d29a2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, splat(0u32 as u32), a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(v31, v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((cx.fp as u64).wrapping_add(11264), 4);
								{ let i = words1(iota(0)); stj_u32(v45, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v51 = fla((cx.fp as u64).wrapping_add(11520), 4);
								{ let i = words1(iota(0)); stj_u32(v45, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v53 = fla((cx.fp as u64).wrapping_add(11776), 4);
								{ let i = words1(iota(0)); stj_u32(v45, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v55 = ceq_r(v31, a2);
								v60 = orr_r(v55, ne64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v31, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = iccb7e73558c2d76f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v62, a0, a1, v31);
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 1])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = i17adb471b51d29a2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v73, a0, a1, v31);
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = i3bbd8d299e18cb98(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v82, a0, a1, v31, v49, v51);
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = i38adbae0c4e623f9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v94, a0, a1, v31, v25, v53);
									v98 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11776)) as *const u32).add(8 * r))));
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, splat(0u32 as u32), splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(v117, v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((cx.fp as u64).wrapping_add(12544), 8);
															{ let i = words1(iota(0)); stj_u64(v132, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v138 = (words1(v117)[first(&v132) & 7] as u32);
															v139 = i147aace18cb7e4c9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v132, a0, a1, a2, v138, v136);
															v140 = ceq_r(v139, splat(1u32 as u32));
															v141 = v140;
															v142 = and_r(v132, v141);
															v143 = any(&v142);
															if v143 {
																v146 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v147 = i2932edf381143f08(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v142, a0, a1, v146, a3);
																v149 = bsl_r(v142, ceq_r(v147, R([vdupq_n_u32(0); 1])), v140);
																v152 = v149;
																break 'b41;
															} else {
																v152 = v140;
																break 'b41;
															}
														}
														'b48: {
															v153 = v152;
															v154 = and_r(v132, v153);
															v155 = any(&v154);
															if v155 {
																v157 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v158 = (words1(v31)[first(&v154) & 7] as u32);
																v159 = ib256a5c3df58b266(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v154, a0, a1, v158, v157);
																v161 = bsl_r(v154, ceq_r(v159, R([vdupq_n_u32(0); 1])), v152);
																v164 = v161;
																break 'b48;
															} else {
																v164 = v152;
																break 'b48;
															}
														}
														v165 = v164;
														v166 = and_r(v132, v165);
														v167 = bsl_r(v166, splat(1u32 as u32), v118);
														v168 = bic_r(v132, v19);
														v169 = any(&v168);
														if v169 {
															v172 = bsl_r(v168, add_r(v117, splat(1u32 as u32)), v117);
															(v116, v117, v118) = (v168, v172, v167);
															continue 'l29;
														} else {
															v121 = v167;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v175 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(8 * r))));
												v177 = cne_r(v175, splat(4294967295u32 as u32));
												v178 = and_r(v127, v177);
												v179 = bic_r(v127, v177);
												v180 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(8 * r))));
												v181 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(8 * r))));
												v182 = bsl_r(v179, v181, v180);
												v184 = ceq_r(v182, splat(4294967295u32 as u32));
												v185 = and_r(v127, v184);
												v186 = orr_r(v125, v185);
												v187 = bic_r(v127, v186);
												v188 = bic_r(v187, v19);
												v189 = any(&v188);
												if v189 {
													v192 = i38adbae0c4e623f9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v188, a0, a1, v31, a3, v53);
													v194 = ceq_r(v192, splat(0u32 as u32));
													v195 = and_r(v188, v194);
													v196 = orr_r(v186, v195);
													v197 = bic_r(v188, v196);
													v198 = bic_r(v197, v19);
													v199 = any(&v198);
													if v199 {
														v202 = fla((cx.fp as u64).wrapping_add(12800), 4);
														{ let i = words1(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v204 = fla((cx.fp as u64).wrapping_add(13056), 4);
														{ let i = words1(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v206 = fla((cx.fp as u64).wrapping_add(13312), 8);
														{ let i = words1(iota(0)); stj_u64(v198, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v208 = i25053082972f322e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, a1, v31);
														v209 = i788e80214e2cf040(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, v208, v192, v202);
														v210 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(8 * r))));
														v211 = i4f277323745028e0(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, v182, v209, v210, v206);
														v212 = i806b134e737e7cad(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, v182, splat64(0u64 as u64), splat(0u32 as u32));
														v213 = i1a09423222c3cd01(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, a1, v31, v182, v192, v212, v204);
														v215 = lt64(v213, v32);
														v216 = and_r(v198, v215);
														v217 = bsl_w(v216, v213, v32);
														v218 = add64(v33, v211);
														v220 = lt64(v218, v33);
														v221 = bic_r(v198, v220);
														v223 = bsl_w(v198, bsl_w(v221, v218, splat64(18446744073709551615u64 as u64)), v33);
														v224 = bsl_r(v198, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v217, v223, v224);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v228 = bsl_r(v111, add_r(v31, splat(1u32 as u32)), v31);
								(v30, v31, v32, v33, v34) = (v111, v228, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v232 = cne_r(v37, splat(0u32 as u32));
						v233 = and_r(v20, v232);
						v234 = bic_r(v20, v232);
						v235 = any(&v233);
						if v235 {
							v238 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v233, v39, 65536u64);
							v239 = add64(v38, v238);
							v241 = lt64(v239, v38);
							v242 = bic_r(v233, v241);
							v243 = bsl_w(v242, v239, splat64(18446744073709551615u64 as u64));
							v246 = v243;
							break 'b19;
						} else {
							v246 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v248 = bsl_w(v20, bsl_w(v234, splat64(18446744073709551615u64 as u64), v246), splat64(18446744073709551615u64 as u64));
					v28 = v248;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf3dd90ee1ebe014(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v162: u32;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v203: u32;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v214: u32;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v199: R<1>;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v225: u64;
	let mut v226: bool;
	let mut v235: u64;
	let mut v236: bool;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v271: u64;
	let mut v272: u32;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v344: u64;
	let mut v345: R<2>;
	let mut v346: u64;
	let mut v301: u32;
	let mut v305: R<1>;
	let mut v307: R<2>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v316: bool;
	let mut v333: R<1>;
	let mut v318: u32;
	let mut v322: R<1>;
	let mut v324: R<2>;
	let mut v329: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148) = (v126, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v144);
						if v149 {
							v156 = clt_r(v145, splat(v137 as u32));
							v157 = and_r(v144, v156);
							v158 = any(&v157);
							if v158 {
								'b23: {
									v162 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v145), splat(3u32 as u32))));
									v169 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v157, v166), 1);
									v172 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v173 = and_r(v157, v172);
									v174 = bic_r(v157, v173);
									v175 = bic_r(v174, v125);
									v176 = any(&v175);
									if v176 {
										v179 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v132, v135, v145, v141);
										v180 = v179;
										v181 = and_r(v175, v180);
										v182 = bic_r(v175, v180);
										v183 = and_r(v169, splat(268435455u32 as u32));
										v185 = bsl_r(v181, add_r(v146, v183), v146);
										v187 = bsl_r(v182, add_r(v147, v183), v147);
										v189 = bsl_r(v182, add_r(v148, splat(1u32 as u32)), v148);
										(v192, v193, v194) = (v185, v187, v189);
										break 'b23;
									} else {
										(v192, v193, v194) = (v146, v147, v148);
										break 'b23;
									}
								}
								v195 = bic_r(v157, v125);
								v196 = any(&v195);
								if v196 {
									v199 = bsl_r(v195, add_r(v145, splat(1u32 as u32)), v145);
									(v144, v145, v146, v147, v148) = (v195, v199, v192, v193, v194);
									continue 'l13;
								} else {
									(v151, v152, v153) = (v193, v192, v194);
									break 'b18;
								}
							} else {
								(v151, v152, v153) = (v147, v146, v148);
								break 'b18;
							}
						} else {
							(v151, v152, v153) = (v147, v146, v148);
							break 'b18;
						}
					}
					if v127 {
						'b28: {
							v203 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v203 != 0u32)) {
								v214 = 0u32;
								break 'b28;
							} else {
								v209 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v210 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v209);
								v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v214 = v212;
								break 'b28;
							}
						}
						v215 = v77.wrapping_add(28u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v216);
						v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v220 = 4u32.wrapping_mul(v140);
						v225 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v220 as u32), add_r(splat(v214 as u32), v151))), R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
						v226 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v225);
						if ((!v226)) {
							return ;
						} else {
							if v127 {
								v235 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v220 as u32), add_r(splat(v219 as u32), v152))), R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
								v236 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 7u32, v235);
								if ((!v236)) {
									return ;
								} else {
									if v127 {
										v243 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v243);
										i8022ca29781da97b(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v132, v135, v244, v137, v141, 2u32);
										v247 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v247);
										v249 = (((v215 as u64)) as *const u32).read_unaligned();
										v250 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v249);
										v252 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v253 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v252);
										(v256, v257, v258, v259) = (v126, splat(0u32 as u32), splat(v219 as u32), splat(v214 as u32));
										'l37: loop {
											'b42: {
												v260 = any(&v256);
												if v260 {
													v266 = clt_r(v257, splat(v137 as u32));
													v267 = and_r(v256, v266);
													v268 = any(&v267);
													if v268 {
														'b49: {
															v271 = v135.wrapping_add(324u64);
															v272 = (((v271 as u64)) as *const u32).read_unaligned();
															v276 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v272 as u32), v257), splat(3u32 as u32))));
															v279 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v267, v276), 1);
															v282 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v279.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
															v283 = and_r(v267, v282);
															v284 = bic_r(v267, v283);
															v285 = bic_r(v284, v125);
															v286 = any(&v285);
															if v286 {
																'b50: {
																	v289 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v285, v132, v135, v257, v141);
																	v290 = v289;
																	v291 = and_r(v285, v290);
																	v292 = bic_r(v285, v290);
																	v293 = any(&v291);
																	if v293 {
																		v301 = (((v271 as u64)) as *const u32).read_unaligned();
																		v305 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v301 as u32), v257), splat(3u32 as u32))));
																		v307 = add64(splat64(v135 as u64), cat_w(v305, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v305); stj_u32(v291, orr_r(splat(536870912u32 as u32), v258), |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v312 = bsl_r(v291, add_r(v258, and_r(v279, splat(268435455u32 as u32))), v258);
																		v315 = v312;
																		break 'b50;
																	} else {
																		v315 = v258;
																		break 'b50;
																	}
																}
																v316 = any(&v292);
																if v316 {
																	v318 = (((v271 as u64)) as *const u32).read_unaligned();
																	v322 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v318 as u32), v257), splat(3u32 as u32))));
																	v324 = add64(splat64(v135 as u64), cat_w(v322, R([vdupq_n_u32(0); 1])));
																	{ let i = words1(v322); stj_u32(v292, orr_r(splat(536870912u32 as u32), v259), |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v329 = bsl_r(v292, add_r(v259, and_r(v279, splat(268435455u32 as u32))), v259);
																	(v296, v297) = (v315, v329);
																	break 'b49;
																} else {
																	(v296, v297) = (v315, v259);
																	break 'b49;
																}
															} else {
																(v296, v297) = (v258, v259);
																break 'b49;
															}
														}
														v298 = bic_r(v267, v125);
														v299 = any(&v298);
														if v299 {
															v333 = bsl_r(v298, add_r(v257, splat(1u32 as u32)), v257);
															(v256, v257, v258, v259) = (v298, v333, v296, v297);
															continue 'l37;
														} else {
															(v262, v263) = (v297, v296);
															break 'b42;
														}
													} else {
														(v262, v263) = (v259, v258);
														break 'b42;
													}
												} else {
													(v262, v263) = (v259, v258);
													break 'b42;
												}
											}
											if v127 {
												(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v262)[last(&v126)] as u32));
												(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v263)[last(&v126)] as u32));
												(((v250.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												v344 = v253.wrapping_add(336u64);
												v345 = cat_w(v153, R([vdupq_n_u32(0); 1]));
												v346 = (((v344 as u64)) as *const u64).read_unaligned();
												(((v344 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v346 as u64), v345))[last(&v126)] as u64));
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

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf4dfd6669d5545f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfbca435a49c6f0c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfc5808997a74f0b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	'b4: {
		v3 = k;
		v11 = (l64(a0)[first(&v3) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i2d38d86eabdbad9d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v23, v24, v25) = (v3, splat(0u32 as u32), v17);
			'l3: loop {
				v26 = any(&v23);
				if v26 {
					v28 = clt_r(v24, a3);
					v31 = and_r(v28, cne_r(v25, splat(4294967295u32 as u32)));
					v32 = and_r(v23, v31);
					v33 = any(&v32);
					if v33 {
						v36 = i2a5208dcafdd21d0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, v25);
						v37 = ibe3becf3ef84e25b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, v25);
						v38 = i2d38d86eabdbad9d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, a1, a2, splat(if false { u32::MAX } else { 0 }), v36, v37);
						v39 = bsl_r(v32, v38, v25);
						if v33 {
							v43 = bsl_r(v32, add_r(v24, splat(1u32 as u32)), v24);
							(v23, v24, v25) = (v32, v43, v39);
							continue 'l3;
						} else {
							v21 = v39;
							break 'b4;
						}
					} else {
						v21 = v25;
						break 'b4;
					}
				} else {
					v21 = v25;
					break 'b4;
				}
			}
		} else {
			v19 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2, a3);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0073f23f0244035(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32(add64(a1, splat64((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v37 = add_r(v35, splat(8u32.wrapping_mul(a3) as u32));
			v38 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(0u32 as u32), 4u32);
			v39 = lo::<1, 2>(v38);
			v40 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(4u32 as u32), 4u32);
			v41 = lo::<1, 2>(v40);
			v43 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
			v44 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, v43, 4u32);
			v45 = lo::<1, 2>(v44);
			v47 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, add_r(v43, splat(4u32 as u32)), 4u32);
			v48 = lo::<1, 2>(v47);
			(v54, v55, v56) = (v1, v45, v48);
			'l3: loop {
				'b9: {
					v57 = any(&v54);
					if v57 {
						v65 = clt_r(v55, v56);
						v66 = and_r(v54, v65);
						v67 = any(&v66);
						if v67 {
							v71 = R(core::array::from_fn(|r| vshlq_u32(add_r(v55, v56).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
							v73 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v66, a0, v41, mul_r(splat(8u32 as u32), v71), 4u32);
							v76 = clt_r((lo::<1, 2>(v73)), a4);
							v77 = and_r(v66, v76);
							v78 = bic_r(v66, v76);
							v80 = bsl_r(v77, add_r(v71, splat(1u32 as u32)), v55);
							v81 = bsl_r(v78, v71, v56);
							(v54, v55, v56) = (v66, v80, v81);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v59 = clt_r(v55, v48);
					v60 = v59;
					v61 = and_r(v1, v60);
					v62 = any(&v61);
					if v62 {
						v85 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v61, a0, v41, mul_r(splat(8u32 as u32), v55), 4u32);
						v88 = bsl_r(v61, ceq_r((lo::<1, 2>(v85)), a4), v59);
						v91 = v88;
						break 'b12;
					} else {
						v91 = v59;
						break 'b12;
					}
				}
				'b15: {
					v92 = v91;
					v93 = and_r(v1, v92);
					v94 = any(&v93);
					if v94 {
						v98 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v93, a0, v41, add_r(mul_r(splat(8u32 as u32), v55), splat(4u32 as u32)), 4u32);
						v99 = lo::<1, 2>(v98);
						(v102, v103) = (v93, v99);
						break 'b15;
					} else {
						(v102, v103) = (v7, splat(v14 as u32));
						break 'b15;
					}
				}
				v104 = bic_r(v1, v102);
				v105 = bsl_r(v104, splat(0u32 as u32), v103);
				v52 = v105;
				break 'b4;
			}
		} else {
			v50 = iaf39589185a6e0ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v52 = v50;
			break 'b4;
		}
	}
	return v52;
}

