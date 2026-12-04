//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf1def09089416a1(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v36: R<1>;
	let mut v50: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v75: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v80: bool;
	let mut v135: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v124: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v176: bool;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v120: R<1>;
	let mut v170: R<1>;
	let mut v187: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v178: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v236: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v229: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v249: R<2>;
	let mut v267: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v290: R<1>;
	v4 = k;
	v8 = 0u32;
	v20 = fla(cx.fp as u64 + 6912, 216);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v22 = add64(a0, splat64(184u64 as u64));
	v23 = lda_u64(v22, v4);
	v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v4);
	v26 = lda_u64(v22, v4);
	v28 = lda_u32(add64(v26, splat64(24u64 as u64)), v4);
	(v30, v31, v32, v33) = (v4, splat(0u32 as u32), splat(v8 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v30);
			if v34 {
				v45 = clt_r(v31, v28);
				v46 = and_r(v30, v45);
				v47 = any(&v46);
				if v47 {
					'b12: {
						v50 = lda_u64(v22, v46);
						v55 = lda_u32(add64(v50, cat_w(add_r(splat(64u32 as u32), mul_r(v31, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v46);
						v56 = bsl_r(v46, v55, v32);
						v58 = cne_r(v56, splat(8u32 as u32));
						v59 = and_r(v46, v58);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v64 = lda_u64(v22, v60);
							v65 = add64(v20, splat64(56u64 as u64));
							v66 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
							v69 = add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
							v70 = (words1(v31)[first(&v60)] as u32);
							v71 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v60, v64, v70, v69);
							v72 = ceq_r(v71, v25);
							(v77, v78, v79) = (v60, splat(0u32 as u32), v72);
							'l11: loop {
								'b24: {
									v80 = any(&v77);
									if v80 {
										v102 = and_r(clt_r(v78, v71), v79);
										v103 = and_r(v77, v102);
										v104 = any(&v103);
										if v104 {
											v107 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
											v110 = add64(v65, mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v114 = lda_u32(add64(v110, mul64(cat_w(v78, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v103);
											v116 = bsl_r(v103, ceq_r(v114, v78), v79);
											if v104 {
												v120 = bsl_r(v103, add_r(v78, splat(1u32 as u32)), v78);
												(v77, v78, v79) = (v103, v120, v116);
												continue 'l11;
											} else {
												v82 = v116;
												break 'b24;
											}
										} else {
											v82 = v79;
											break 'b24;
										}
									} else {
										v82 = v79;
										break 'b24;
									}
								}
								v84 = bsl_r(v60, orr_r(v33, v82), v33);
								v85 = add64(v20, splat64(36u64 as u64));
								v86 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v85, mul64(cat_w(v86, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, splat(8u32 as u32));
								v91 = add64(v20, splat64(16u64 as u64));
								v92 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v60, add_r(v92, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v91, mul64(cat_w(v92, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, v71);
								v75 = v84;
								break 'b12;
							}
						} else {
							v75 = v33;
							break 'b12;
						}
					}
					if v47 {
						v124 = bsl_r(v46, add_r(v31, splat(1u32 as u32)), v31);
						(v30, v31, v32, v33) = (v46, v124, v56, v75);
						continue 'l1;
					} else {
						v36 = v75;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		'b14: {
			v37 = cle_r(v25, splat(8u32 as u32));
			v40 = and_r(v37, ceq_r(v36, R([vdupq_n_u32(0); 1])));
			v41 = and_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				(v133, v134) = (v41, splat(0u32 as u32));
				'l13: loop {
					'b27: {
						v135 = any(&v133);
						if v135 {
							v153 = clt_r(v134, v25);
							v154 = and_r(v133, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add64(v20, splat64(56u64 as u64));
								v159 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v162 = add64(v158, mul64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v162, mul64(cat_w(v134, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v154, v134);
								if v155 {
									v170 = bsl_r(v154, add_r(v134, splat(1u32 as u32)), v134);
									(v133, v134) = (v154, v170);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v137 = add64(v20, splat64(36u64 as u64));
					v138 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
					sta_u32(add64(v137, mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, splat(8u32 as u32));
					v143 = add64(v20, splat64(16u64 as u64));
					v144 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v41, add_r(v144, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v143, mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, v25);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v129 = fla(cx.fp as u64 + 6916, 216);
		v130 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u32(v4, v130, |j| (((cx.fp as u64 + 6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v173, v174, v175) = (v4, splat(0u32 as u32), splat(v8 as u32));
		'l21: loop {
			'b36: {
				v176 = any(&v173);
				if v176 {
					v182 = clt_r(v174, v28);
					v183 = and_r(v173, v182);
					v184 = any(&v183);
					if v184 {
						'b40: {
							v187 = lda_u64(v22, v183);
							v192 = lda_u32(add64(v187, cat_w(add_r(splat(64u32 as u32), mul_r(v174, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v183);
							v193 = bsl_r(v183, v192, v175);
							v196 = ceq_r(and_r(v193, splat(1u32 as u32)), splat(0u32 as u32));
							v197 = and_r(v183, v196);
							v198 = bic_r(v183, v197);
							v199 = any(&v198);
							if v199 {
								v202 = add64(v20, splat64(36u64 as u64));
								v203 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v202, mul64(cat_w(v203, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v198, v193);
								v208 = add64(v20, splat64(16u64 as u64));
								v209 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v212 = add64(v208, mul64(cat_w(v209, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v213 = lda_u64(v22, v198);
								v214 = add64(v20, splat64(56u64 as u64));
								v215 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v218 = add64(v214, mul64(cat_w(v215, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								v219 = (words1(v174)[first(&v198)] as u32);
								v220 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v198, v213, v219, v218);
								sta_u32(v212, v198, v220);
								v222 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v198, add_r(v222, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v184 {
							v229 = bsl_r(v183, add_r(v174, splat(1u32 as u32)), v174);
							(v173, v174, v175) = (v183, v229, v193);
							continue 'l21;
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
			v178 = fla(cx.fp as u64 + 6924, 216);
			{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v232, v233, v234, v235) = (v4, splat(0u32 as u32), splat(v8 as u32), splat(v8 as u32));
			'l39: loop {
				'b47: {
					v236 = any(&v232);
					if v236 {
						v253 = clt_r(v233, v28);
						v254 = and_r(v232, v253);
						v255 = any(&v254);
						if v255 {
							'b50: {
								v258 = lda_u64(v22, v254);
								v260 = lda_u32(add64(v258, splat64(12u64 as u64)), v254);
								v261 = cne_r(v260, splat(0u32 as u32));
								v262 = v261;
								v263 = and_r(v254, v262);
								v264 = any(&v263);
								if v264 {
									v267 = lda_u64(v22, v263);
									v272 = lda_u32(add64(v267, cat_w(add_r(splat(64u32 as u32), mul_r(v233, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v263);
									v273 = bsl_r(v263, v272, v234);
									v275 = bsl_r(v263, ceq_r(v273, splat(32u32 as u32)), v261);
									(v278, v279) = (v275, v273);
									break 'b50;
								} else {
									(v278, v279) = (v261, v234);
									break 'b50;
								}
							}
							v280 = v278;
							v281 = and_r(v254, v280);
							v282 = bic_r(v254, v280);
							v284 = bsl_r(v282, splat(0u32 as u32), bsl_r(v281, splat(1u32 as u32), v235));
							v285 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v254, add_r(v285, v284), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v255 {
								v290 = bsl_r(v254, add_r(v233, splat(1u32 as u32)), v233);
								(v232, v233, v234, v235) = (v254, v290, v279, v284);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v238 = fla(cx.fp as u64 + 6920, 216);
				v239 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
				v240 = lda_u64(v22, v4);
				v242 = lda_u32(add64(v240, splat64(12u64 as u64)), v4);
				v244 = ceq_r(v242, splat(3u32 as u32));
				v245 = bic_r(v4, v244);
				{ let i = words1(iota(0)); stj_u32(v4, add_r(v239, bsl_r(v245, splat(0u32 as u32), v25)), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v249 = fla(cx.fp as u64 + 15872, 216);
				cpy(at((cx.fp as u64 + 15872), iota(0), 216), at((cx.fp as u64 + 6912), iota(0), 216), &v4, 216);
				return ;
			}
		}
	}
}

/// `sk_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf716be3ee4e4983(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64) -> R<1> {
	let mut v8: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v20: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v82: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v122: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v160: bool;
	let mut v169: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v220: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v235: bool;
	let mut v227: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v203: R<2>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v444: u64;
	let mut v449: R<1>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v240: R<1>;
	let mut v242: R<2>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v303: bool;
	let mut v295: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v279: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v348: R<2>;
	let mut v372: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v405: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<2>;
	let mut v410: R<2>;
	'b5: {
		v8 = k;
		v14 = 0u32;
		v15 = 0u64;
		v20 = 0i64;
		v27 = fla(cx.fp as u64 + 1024, 24);
		{ let i = words1(iota(0)); stj_u64(v8, splat64(a0 as u64), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 1032, 24);
		{ let i = words1(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 1036, 24);
		{ let i = words1(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64 + 1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v33 = fla(cx.fp as u64 + 1040, 24);
		{ let i = words1(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v35 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v27);
		v38 = cne_r(v35, splat(1u32 as u32));
		v39 = and_r(v8, v38);
		v40 = bic_r(v8, v39);
		v41 = any(&v40);
		if v41 {
			'b7: {
				v43 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
				v44 = v43;
				v45 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
				if v41 {
					(v50, v51, v52, v53, v54, v55) = (splat64(v15 as u64), splat64(v15 as u64), splat64(0u64 as u64), splat(v14 as u32), splat(0u32 as u32), 0u32);
					'l6: loop {
						v56 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
						v57 = v56;
						v59 = cgt_r(v57, splat(40u32 as u32));
						v60 = and_r(v40, v59);
						v61 = bic_r(v40, v59);
						v62 = bsl_w(v60, splat64(0u64 as u64), v50);
						v66 = bsl_w(v61, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v57), R([vdupq_n_u32(0); 1]))), splat(63))), v62);
						v67 = bsl_w(v40, v66, v51);
						v68 = add64(v52, v67);
						v70 = ceq_r(v57, splat(0u32 as u32));
						v71 = and_r(v40, v70);
						v72 = bic_r(v40, v70);
						v74 = bsl_r(v72, splat(0u32 as u32), bsl_r(v71, splat(1u32 as u32), v53));
						v75 = add_r(v54, v74);
						if v41 {
							v82 = v55.wrapping_add(1u32);
							if v41 {
								if ((v82 < 256u32)) {
									(v50, v51, v52, v53, v54, v55) = (v66, v67, v68, v74, v75, v82);
									continue 'l6;
								} else {
									(v77, v78) = (v68, v75);
									break 'b7;
								}
							} else {
								(v77, v78) = (v68, v75);
								break 'b7;
							}
						} else {
							(v77, v78) = (v68, v75);
							break 'b7;
						}
					}
				} else {
					(v77, v78) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v41 {
					(v90, v91, v92, v93, v94) = (splat64(v20 as u64), splat64(v20 as u64), splat64(0u64 as u64), splat64(v15 as u64), 0u32);
					'l14: loop {
						v95 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
						v97 = shr64(v95, (1u64 as u32) % 64);
						v102 = bsl_w(v40, eor_r(v97, sub64(R([vdupq_n_u32(0); 2]), and_r(v95, splat64(1u64 as u64)))), v90);
						v104 = sx64((lo::<1, 2>(v102)));
						v106 = lt64s(v104, splat64((0i64 as i64) as u64));
						v107 = and_r(v40, v106);
						v108 = bic_r(v40, v106);
						v111 = bsl_w(v108, v104, bsl_w(v107, sub64(R([vdupq_n_u32(0); 2]), v104), v91));
						v112 = v111;
						v114 = add64(v92, mul64(v112, v112));
						v116 = lt64(v114, v92);
						v117 = and_r(v40, v116);
						v118 = bic_r(v40, v116);
						v120 = bsl_w(v118, v114, bsl_w(v117, splat64(18446744073709551615u64 as u64), v93));
						if v41 {
							v134 = v94.wrapping_add(1u32);
							if v41 {
								if ((v134 < 256u32)) {
									(v90, v91, v92, v93, v94) = (v102, v111, v120, v120, v134);
									continue 'l14;
								} else {
									v122 = v120;
									break 'b15;
								}
							} else {
								v122 = v120;
								break 'b15;
							}
						} else {
							v122 = v120;
							break 'b15;
						}
					}
				} else {
					v122 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v123 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
			v124 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v126 = ceq_r(v124, R([vdupq_n_u32(0); 1]));
			v127 = and_r(v40, v126);
			v128 = orr_r(v39, v127);
			v129 = bic_r(v40, v128);
			v130 = any(&v129);
			if v130 {
				'b30: {
					v143 = ceq_r(v44, splat(0u32 as u32));
					v144 = and_r(v129, v143);
					v145 = bic_r(v129, v143);
					v146 = any(&v144);
					if v146 {
						v150 = lt64(splat64(64u64 as u64), v123);
						v151 = and_r(v144, v150);
						v152 = orr_r(v128, v151);
						v153 = bic_r(v144, v152);
						v154 = any(&v153);
						if v154 {
							(v164, v165, v166, v167, v168) = (v153, splat64(0u64 as u64), splat(v14 as u32), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v169 = any(&v164);
								if v169 {
									v171 = lt64(v165, v123);
									v172 = v171;
									v173 = and_r(v164, v172);
									v174 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
									v176 = and_r(v171, v174);
									v177 = and_r(v164, v176);
									v178 = any(&v177);
									if v178 {
										v181 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v177, v27);
										v182 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v177, v27);
										v185 = lt64s(splat64((0i64 as i64) as u64), v182);
										v186 = and_r(v177, v185);
										v187 = bic_r(v177, v185);
										v189 = bsl_r(v187, splat(0u32 as u32), bsl_r(v186, splat(1u32 as u32), v166));
										v190 = cat_w(v189, R([vdupq_n_u32(0); 1]));
										v194 = bsl_w(v177, add64(v167, v190), v167);
										v197 = bsl_w(v177, add64(v168, mul64(v182, v182)), v168);
										v198 = bic_r(v177, v152);
										v199 = any(&v198);
										if v199 {
											v203 = bsl_w(v198, add64(v165, splat64(1u64 as u64)), v165);
											(v164, v165, v166, v167, v168) = (v198, v203, v189, v194, v197);
											continue 'l31;
										} else {
											(v157, v158, v159) = (v152, v197, v194);
											break 'b30;
										}
									} else {
										(v157, v158, v159) = (v152, v168, v167);
										break 'b30;
									}
								} else {
									(v157, v158, v159) = (v152, v168, v167);
									break 'b30;
								}
							}
						} else {
							(v157, v158, v159) = (v152, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v157, v158, v159) = (v128, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v160 = any(&v145);
					if v160 {
						'b42: {
							v207 = ceq_r(v44, splat(1u32 as u32));
							v208 = and_r(v145, v207);
							v209 = bic_r(v145, v207);
							v210 = any(&v208);
							if v210 {
								v220 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v208, v27);
								(v229, v230, v231, v232, v233, v234) = (v208, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v157, v158);
								'l41: loop {
									'b55: {
										v235 = any(&v229);
										if v235 {
											v244 = lt64(v230, v123);
											v245 = v244;
											v246 = and_r(v229, v245);
											v247 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v249 = and_r(v244, v247);
											v250 = and_r(v229, v249);
											v251 = any(&v250);
											if v251 {
												'b62: {
													v254 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v250, v27);
													v256 = bsl_w(v250, add64(v231, v254), v231);
													v257 = lt64(splat64(0u64 as u64), v230);
													v259 = and_r(v257, eq64(v254, splat64(0u64 as u64)));
													v262 = orr_r(v259, ge64(v256, splat64(4096u64 as u64)));
													v263 = and_r(v250, v262);
													v264 = bsl_r(v263, splat(if false { u32::MAX } else { 0 }), v232);
													v265 = orr_r(v233, v263);
													v266 = bic_r(v250, v265);
													v267 = any(&v266);
													if v267 {
														v270 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v266, v27);
														v273 = bsl_w(v266, add64(v234, mul64(v270, v270)), v234);
														v276 = v273;
														break 'b62;
													} else {
														v276 = v234;
														break 'b62;
													}
												}
												if v267 {
													v279 = bsl_w(v266, add64(v230, splat64(1u64 as u64)), v230);
													(v229, v230, v231, v232, v233, v234) = (v266, v279, v256, v264, v265, v276);
													continue 'l41;
												} else {
													(v237, v238, v239) = (v265, v264, v276);
													break 'b55;
												}
											} else {
												(v237, v238, v239) = (v233, v232, v234);
												break 'b55;
											}
										} else {
											(v237, v238, v239) = (v233, v232, v234);
											break 'b55;
										}
									}
									v240 = bic_r(v208, v237);
									v242 = bsl_w(v240, v123, v159);
									(v223, v224, v225, v226) = (v238, v237, v242, v239);
									break 'b42;
								}
							} else {
								(v223, v224, v225, v226) = (splat(if false { u32::MAX } else { 0 }), v157, v159, v158);
								break 'b42;
							}
						}
						v227 = any(&v209);
						if v227 {
							'b61: {
								v283 = ceq_r(v44, splat(2u32 as u32));
								v284 = and_r(v209, v283);
								v285 = bic_r(v209, v283);
								v286 = any(&v284);
								if v286 {
									(v297, v298, v299, v300, v301, v302) = (v284, splat64(0u64 as u64), v223, v224, v225, v226);
									'l60: loop {
										'b71: {
											v303 = any(&v297);
											if v303 {
												v316 = lt64(v298, v123);
												v317 = v316;
												v318 = and_r(v297, v317);
												v319 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v321 = and_r(v316, v319);
												v322 = and_r(v297, v321);
												v323 = any(&v322);
												if v323 {
													v326 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v322, v27);
													v327 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v322, v27);
													v329 = ge64(v326, splat64(4294967296u64 as u64));
													v330 = and_r(v322, v329);
													v331 = bsl_r(v330, splat(if false { u32::MAX } else { 0 }), v299);
													v332 = orr_r(v300, v330);
													v333 = bic_r(v322, v332);
													v335 = lt64(splat64(0u64 as u64), v327);
													v336 = and_r(v333, v335);
													v340 = bsl_w(v336, add64(v301, splat64(1u64 as u64)), v301);
													v343 = bsl_w(v336, add64(v302, mul64(v327, v327)), v302);
													v344 = any(&v333);
													if v344 {
														v348 = bsl_w(v333, add64(v298, splat64(1u64 as u64)), v298);
														(v297, v298, v299, v300, v301, v302) = (v333, v348, v331, v332, v340, v343);
														continue 'l60;
													} else {
														(v305, v306, v307, v308) = (v332, v331, v340, v343);
														break 'b71;
													}
												} else {
													(v305, v306, v307, v308) = (v300, v299, v301, v302);
													break 'b71;
												}
											} else {
												(v305, v306, v307, v308) = (v300, v299, v301, v302);
												break 'b71;
											}
										}
										v309 = bic_r(v284, v305);
										v311 = lt64(splat64(1024u64 as u64), v123);
										v312 = and_r(v309, v311);
										v313 = bsl_r(v312, splat(if false { u32::MAX } else { 0 }), v306);
										v314 = orr_r(v305, v312);
										(v291, v292, v293, v294) = (v313, v314, v307, v308);
										break 'b61;
									}
								} else {
									(v291, v292, v293, v294) = (v223, v224, v225, v226);
									break 'b61;
								}
							}
							v295 = any(&v285);
							if v295 {
								'b77: {
									v352 = ceq_r(v44, splat(3u32 as u32));
									v353 = and_r(v285, v352);
									v354 = bic_r(v285, v352);
									v355 = any(&v353);
									if v355 {
										(v367, v368, v369, v370, v371) = (v353, splat64(0u64 as u64), splat64(0u64 as u64), v291, v292);
										'l76: loop {
											'b82: {
												v372 = any(&v367);
												if v372 {
													v379 = lt64(v368, v123);
													v380 = v379;
													v381 = and_r(v367, v380);
													v382 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v384 = and_r(v379, v382);
													v385 = and_r(v367, v384);
													v386 = any(&v385);
													if v386 {
														'b87: {
															v389 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v385, v27);
															v391 = bsl_w(v385, add64(v369, v389), v369);
															v392 = lt64(splat64(0u64 as u64), v368);
															v394 = and_r(v392, eq64(v389, splat64(0u64 as u64)));
															v397 = orr_r(v394, ge64(v391, splat64(8192u64 as u64)));
															v398 = and_r(v385, v397);
															v399 = bsl_r(v398, splat(if false { u32::MAX } else { 0 }), v370);
															v400 = orr_r(v371, v398);
															v401 = bic_r(v385, v400);
															v402 = any(&v401);
															if v402 {
																v405 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v401, v27);
																break 'b87;
															} else {
																break 'b87;
															}
														}
														if v402 {
															v410 = bsl_w(v401, add64(v368, splat64(1u64 as u64)), v368);
															(v367, v368, v369, v370, v371) = (v401, v410, v391, v399, v400);
															continue 'l76;
														} else {
															(v374, v375) = (v400, v399);
															break 'b82;
														}
													} else {
														(v374, v375) = (v371, v370);
														break 'b82;
													}
												} else {
													(v374, v375) = (v371, v370);
													break 'b82;
												}
											}
											v376 = bic_r(v353, v374);
											v377 = any(&v376);
											if v377 {
												v413 = i36df1c0ebde9b4ca(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v376, v77, v78, v45);
												v415 = bsl_w(v376, v413, v293);
												v416 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v376, v45, v45);
												v418 = lt64(v122, v45);
												v419 = bic_r(v376, v418);
												v421 = lt64(v416, v122);
												v422 = bic_r(v419, v421);
												v425 = bsl_w(v376, bsl_w(v419, bsl_w(v422, v122, v416), v45), v294);
												(v360, v361, v362, v363) = (v375, v374, v415, v425);
												break 'b77;
											} else {
												(v360, v361, v362, v363) = (v375, v374, v293, v294);
												break 'b77;
											}
										}
									} else {
										(v360, v361, v362, v363) = (v291, v292, v293, v294);
										break 'b77;
									}
								}
								v364 = bsl_r(v354, splat(if false { u32::MAX } else { 0 }), v360);
								v365 = orr_r(v361, v354);
								(v213, v214, v215, v216) = (v365, v364, v362, v363);
								break 'b38;
							} else {
								(v213, v214, v215, v216) = (v292, v291, v293, v294);
								break 'b38;
							}
						} else {
							(v213, v214, v215, v216) = (v224, v223, v225, v226);
							break 'b38;
						}
					} else {
						(v213, v214, v215, v216) = (v157, splat(if false { u32::MAX } else { 0 }), v159, v158);
						break 'b38;
					}
				}
				v217 = bic_r(v129, v213);
				v218 = any(&v217);
				if v218 {
					v428 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v429 = ceq_r(v428, R([vdupq_n_u32(0); 1]));
					v430 = v429;
					v431 = bic_r(v217, v430);
					v432 = ld_u32(((cx.fp as u64 + 1032)) as *const u8, iota(0), 24);
					v435 = orr_r(v429, cne_r(v432, a2));
					v436 = and_r(v217, v435);
					v437 = bsl_r(v436, splat(if false { u32::MAX } else { 0 }), v214);
					v438 = orr_r(v213, v436);
					v439 = bic_r(v217, v438);
					v440 = any(&v439);
					if v440 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v45)[last(&v439)] as u64));
						v444 = a3.wrapping_add(8u64);
						(((v444 as u64)) as *mut u64).write_unaligned((l64(v215)[last(&v439)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v216)[last(&v439)] as u64));
						v449 = bsl_r(v439, splat(if true { u32::MAX } else { 0 }), v437);
						v48 = v449;
						break 'b5;
					} else {
						v48 = v437;
						break 'b5;
					}
				} else {
					v48 = v214;
					break 'b5;
				}
			} else {
				v48 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf88c45686046b83(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: R<2>;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v41: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: bool;
	let mut v46: R<1>;
	let mut v50: bool;
	let mut v116: bool;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v108: u32;
	let mut v64: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v66: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v136: bool;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v104: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v174: u32;
	let mut v175: u32;
	let mut v171: R<1>;
	let mut v180: u32;
	let mut v181: u32;
	let mut v225: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v229: u32;
	let mut v230: u32;
	let mut v231: u32;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v239: u32;
	let mut v217: u32;
	let mut v233: u32;
	let mut v234: bool;
	let mut v279: u32;
	let mut v250: u32;
	let mut v251: u32;
	let mut v253: bool;
	let mut v256: bool;
	let mut v257: u32;
	let mut v282: R<2>;
	let mut v259: u32;
	let mut v263: u32;
	let mut v261: u32;
	let mut v264: R<1>;
	let mut v269: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = fla(cx.fp as u64 + 6912, 216);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31, v32) = (0u32, v8, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v37 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					v38 = if any(&v4) { v37 } else { v31 };
					if ((v38 != 8u32)) {
						v46 = v32;
						break 'b9;
					} else {
						v50 = any(&v4);
						if v50 {
							v52 = add64(v22, splat64(56u64 as u64));
							v53 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
							v57 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, splat64(v21 as u64), v30, add64(v52, mul64(cat_w(v53, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
							v58 = ceq_r(v57, splat(v25 as u32));
							(v61, v62, v63) = (v4, splat(0u32 as u32), v58);
							'l16: loop {
								'b28: {
									v64 = any(&v61);
									if v64 {
										v86 = and_r(clt_r(v62, v57), v63);
										v87 = and_r(v61, v86);
										v88 = any(&v87);
										if v88 {
											v91 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
											v94 = add64(v52, mul64(cat_w(v91, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v98 = lda_u32(add64(v94, mul64(cat_w(v62, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v87);
											v100 = bsl_r(v87, ceq_r(v98, v62), v63);
											if v88 {
												v104 = bsl_r(v87, add_r(v62, splat(1u32 as u32)), v62);
												(v61, v62, v63) = (v87, v104, v100);
												continue 'l16;
											} else {
												v66 = v100;
												break 'b28;
											}
										} else {
											v66 = v63;
											break 'b28;
										}
									} else {
										v66 = v63;
										break 'b28;
									}
								}
								v68 = bsl_r(v4, orr_r(v32, v66), v32);
								v69 = add64(v22, splat64(36u64 as u64));
								v70 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v69, mul64(cat_w(v70, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, splat(8u32 as u32));
								v75 = add64(v22, splat64(16u64 as u64));
								v76 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v4, add_r(v76, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v75, mul64(cat_w(v76, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, v57);
								v46 = v68;
								break 'b9;
							}
						} else {
							v46 = v32;
							break 'b9;
						}
					}
				}
				v47 = any(&v4);
				if v47 {
					v108 = if any(&v4) { v30.wrapping_add(1u32) } else { v30 };
					if v47 {
						if ((v108 < v27)) {
							(v30, v31, v32) = (v108, v38, v46);
							continue 'l3;
						} else {
							v41 = v46;
							break 'b4;
						}
					} else {
						v41 = v46;
						break 'b4;
					}
				} else {
					v41 = v46;
					break 'b4;
				}
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	v42 = any(&v4);
	if v42 {
		'b17: {
			v116 = (v25 <= 8u32);
			if v116 {
				v120 = bsl_r(v4, ceq_r(v41, R([vdupq_n_u32(0); 1])), splat(if v116 { u32::MAX } else { 0 }));
				v123 = v120;
				break 'b17;
			} else {
				v123 = splat(if v116 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b30: {
			v124 = v123;
			v125 = and_r(v4, v124);
			v126 = any(&v125);
			if v126 {
				(v134, v135) = (v125, splat(0u32 as u32));
				'l29: loop {
					'b39: {
						v136 = any(&v134);
						if v136 {
							v154 = clt_r(v135, splat(v25 as u32));
							v155 = and_r(v134, v154);
							v156 = any(&v155);
							if v156 {
								v159 = add64(v22, splat64(56u64 as u64));
								v160 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v163 = add64(v159, mul64(cat_w(v160, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v163, mul64(cat_w(v135, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v155, v135);
								if v156 {
									v171 = bsl_r(v155, add_r(v135, splat(1u32 as u32)), v135);
									(v134, v135) = (v155, v171);
									continue 'l29;
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						} else {
							break 'b39;
						}
					}
					v138 = add64(v22, splat64(36u64 as u64));
					v139 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
					sta_u32(add64(v138, mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v125, splat(8u32 as u32));
					v144 = add64(v22, splat64(16u64 as u64));
					v145 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v125, add_r(v145, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v144, mul64(cat_w(v145, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v125, splat(v25 as u32));
					break 'b30;
				}
			} else {
				break 'b30;
			}
		}
		'b42: {
			v130 = fla(cx.fp as u64 + 6916, 216);
			v131 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
			{ let i = words1(iota(0)); stj_u32(v4, v131, |j| (((cx.fp as u64 + 6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			if v42 {
				if v28 {
					(v174, v175) = (0u32, v8);
					'l45: loop {
						'b52: {
							v180 = (((v21.wrapping_add(((64u32.wrapping_add(v174.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v181 = if any(&v4) { v180 } else { v175 };
							if ((((v181 & 1u32)) == 0u32)) {
								break 'b52;
							} else {
								if v42 {
									v193 = add64(v22, splat64(36u64 as u64));
									v194 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
									sta_u32(add64(v193, mul64(cat_w(v194, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, splat(v181 as u32));
									v199 = add64(v22, splat64(16u64 as u64));
									v200 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
									v203 = add64(v199, mul64(cat_w(v200, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v204 = add64(v22, splat64(56u64 as u64));
									v205 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
									v209 = i1049c0cb73743ca5(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, splat64(v21 as u64), v174, add64(v204, mul64(cat_w(v205, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
									sta_u32(v203, v4, v209);
									v211 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
									{ let i = words1(iota(0)); stj_u32(v4, add_r(v211, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
									break 'b52;
								} else {
									break 'b52;
								}
							}
						}
						if v42 {
							v217 = if any(&v4) { v174.wrapping_add(1u32) } else { v174 };
							if v42 {
								if ((v217 < v27)) {
									(v174, v175) = (v217, v181);
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v42 {
			'b57: {
				v225 = fla(cx.fp as u64 + 6924, 216);
				{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				if v42 {
					if v28 {
						(v229, v230, v231) = (0u32, v8, v8);
						'l60: loop {
							'b70: {
								v233 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v234 = (v233 != 0u32);
								if v234 {
									v250 = (((v21.wrapping_add(((64u32.wrapping_add(v229.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v251 = if any(&v4) { v250 } else { v230 };
									v253 = if any(&v4) { ((v251 == 32u32)) } else { v234 };
									(v256, v257) = (v253, v251);
									break 'b70;
								} else {
									(v256, v257) = (v234, v230);
									break 'b70;
								}
							}
							'b73: {
								if v256 {
									v259 = if any(&v4) { 1u32 } else { v231 };
									v263 = v259;
									break 'b73;
								} else {
									v261 = if any(&v4) { 0u32 } else { v231 };
									v263 = v261;
									break 'b73;
								}
							}
							v264 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v4, add_r(v264, splat(v263 as u32)), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v42 {
								v269 = if any(&v4) { v229.wrapping_add(1u32) } else { v229 };
								if v42 {
									if ((v269 < v27)) {
										(v229, v230, v231) = (v269, v257, v263);
										continue 'l60;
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
				} else {
					break 'b57;
				}
			}
			'b67: {
				v236 = fla(cx.fp as u64 + 6920, 216);
				v237 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
				v239 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v239 == 3u32)) {
					v279 = v25;
					break 'b67;
				} else {
					v279 = 0u32;
					break 'b67;
				}
			}
			{ let i = words1(iota(0)); stj_u32(v4, add_r(v237, splat(v279 as u32)), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v282 = fla(cx.fp as u64 + 15872, 216);
			cpy(at((cx.fp as u64 + 15872), iota(0), 216), at((cx.fp as u64 + 6912), iota(0), 216), &v4, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf8f75c62a4db939(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: i64) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	v1 = k;
	v9 = (cx.fp as u64 + 6912);
	v10 = (cx.fp as u64 + 18688);
	i5f2da8883094a88b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64 + 60416);
	{ let f = [(v12 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v10 as u64) as *mut u8, 368); }
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v9 as u64) as *mut u8, 368); }
	v15 = (cx.fp as u64 + 7216);
	(((v15 as u64)) as *mut u32).write_unaligned(2u32);
	v17 = (cx.fp as u64 + 7192);
	v18 = (a2 as u64);
	(((v17 as u64)) as *mut u64).write_unaligned(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))));
	v23 = (cx.fp as u64 + 7176);
	(((v23 as u64)) as *mut i64).write_unaligned(a3);
	v25 = (cx.fp as u64 + 7184);
	(((v25 as u64)) as *mut i64).write_unaligned(a5);
	v27 = (cx.fp as u64 + 30720);
	{ let f = [(v9 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v27 as u64) as *mut u8, 368); }
	return ;
}

/// `po_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfa02f9be4e3df1b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = ib94d2d4cbda3e331(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, a2);
	v16 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 2u32);
	v17 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 3u32);
	v18 = if957c93a4c839add(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, v16, v17);
	return v18;
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfc789af53c40e7f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u32;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v268: u64;
	let mut v269: bool;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v248: R<1>;
	let mut v251: u32;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v260: u32;
	v19 = k;
	v63 = (l64(a3)[first(&v19)] as u64);
	v65 = eq64(a3, splat64(v63 as u64));
	v66 = bic_r(v19, v65);
	v67 = any(&v66);
	if v67 {
		v69 = (cx.fp as u64 + 7936);
		v70 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v72 = (cx.fp as u64 + 39424);
		{ let f = [(v72 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v70 as u64) as *mut u8, 176); }
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v69 as u64) as *mut u8, 176); }
		v75 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v19, a5, a3, a27);
		v77 = ceq_r(v75, splat(4294967295u32 as u32));
		v78 = and_r(v19, v77);
		v79 = bic_r(v19, v78);
		v80 = any(&v79);
		if v80 {
			'b7: {
				v84 = (words1(v75)[first(&v79)] as u32);
				v85 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v79, a5, a3, v84);
				v87 = lda_u32(add64(a3, splat64(12u64 as u64)), v79);
				v92 = bsl_w(v79, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v75, v87), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v79);
				v98 = bsl_w(v79, add64(splat64(a2 as u64), cat_w(mul_r(v75, v94), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v104 = mul64(cat_w(mul_r(v75, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v106 = bsl_w(v79, add64(splat64(a4 as u64), v104), splat64(a4 as u64));
				v108 = bsl_w(v79, add64(splat64(a5 as u64), v104), splat64(a5 as u64));
				v111 = add_r(mul_r(sub_r(splat(a27 as u32), v85), splat(8u32 as u32)), a28);
				v112 = lda_u32(a3, v79);
				v117 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(0u32 as u32), v112), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v79);
				v118 = cge_r(v111, v117);
				v119 = v118;
				v120 = bic_r(v79, v119);
				v121 = any(&v120);
				if v121 {
					v125 = lda_u32(add64(v108, splat64(360u64 as u64)), v120);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = bic_r(v120, v127);
					v130 = lda_u32(add64(v108, splat64(364u64 as u64)), v128);
					v133 = bsl_r(v120, orr_r(v126, cne_r(v130, splat(0u32 as u32))), v118);
					v136 = v133;
					break 'b7;
				} else {
					v136 = v118;
					break 'b7;
				}
			}
			v137 = v136;
			v138 = and_r(v79, v137);
			v139 = orr_r(v78, v138);
			v140 = bic_r(v79, v139);
			v141 = any(&v140);
			if v141 {
				'b13: {
					v144 = lda_u32(add64(v92, splat64(12u64 as u64)), v140);
					v145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v144);
					v147 = lda_u32(add64(v98, splat64(4u64 as u64)), v140);
					v149 = cne_r(v147, splat(0u32 as u32));
					v150 = and_r(v140, v149);
					v151 = any(&v150);
					if v151 {
						sta_u32(add64(v145, splat64(320u64 as u64)), v150, splat(0u32 as u32));
						sta_u32(add64(v145, splat64(324u64 as u64)), v150, splat(0u32 as u32));
						sta_u64(add64(v145, splat64(328u64 as u64)), v150, splat64(0u64 as u64));
						sta_u64(add64(v145, splat64(336u64 as u64)), v150, splat64(0u64 as u64));
						sta_u64(add64(v145, splat64(344u64 as u64)), v150, splat64(0u64 as u64));
						sta_u64(add64(v145, splat64(376u64 as u64)), v150, splat64(0u64 as u64));
						v166 = add64(v145, splat64(352u64 as u64));
						v168 = lda_u32(add64(v98, splat64(12u64 as u64)), v150);
						v170 = cne_r(v168, splat(0u32 as u32));
						v171 = bic_r(v150, v170);
						sta_u32(v166, v150, bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32)));
						sta_u32(add64(v145, splat64(356u64 as u64)), v150, splat(0u32 as u32));
						sta_u32(add64(v145, splat64(360u64 as u64)), v150, splat(0u32 as u32));
						v178 = add64(v145, splat64(364u64 as u64));
						v180 = lda_u32(add64(v98, splat64(8u64 as u64)), v150);
						v182 = ceq_r(v180, splat(1u32 as u32));
						v183 = bic_r(v150, v182);
						sta_u32(v178, v150, bsl_r(v183, splat(1u32 as u32), splat(0u32 as u32)));
						sta_u32(add64(v145, splat64(368u64 as u64)), v150, splat(0u32 as u32));
						sta_u32(add64(v145, splat64(372u64 as u64)), v150, splat(0u32 as u32));
						(v225, v226) = (v150, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v227 = any(&v225);
								if v227 {
									v233 = clt_r(v226, splat(16u32 as u32));
									v234 = and_r(v225, v233);
									v235 = any(&v234);
									if v235 {
										sta_u32(add64(v145, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v226)), R([vdupq_n_u32(0); 1]))), v234, splat(0u32 as u32));
										v243 = bic_r(v234, v139);
										v244 = any(&v243);
										if v244 {
											v248 = bsl_r(v243, add_r(v226, splat(1u32 as u32)), v226);
											(v225, v226) = (v243, v248);
											continue 'l12;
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
							v229 = bic_r(v150, v139);
							v230 = any(&v229);
							if v230 {
								v251 = 0u32;
								'l29: loop {
									sta_u32(add64(v145, splat64(((448u32.wrapping_add(4u32.wrapping_mul(v251)) as u64)) as u64)), v229, splat(0u32 as u32));
									if v230 {
										v260 = v251.wrapping_add(1u32);
										if v230 {
											if ((v260 < 8u32)) {
												v251 = v260;
												continue 'l29;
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
					} else {
						break 'b13;
					}
				}
				v193 = lda_u32(add64(v92, splat64(0u64 as u64)), v140);
				v194 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v193);
				v196 = lda_u32(add64(v98, splat64(8u64 as u64)), v140);
				v198 = lda_u32(add64(v92, splat64(4u64 as u64)), v140);
				v199 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v198);
				v201 = lda_u32(add64(v92, splat64(20u64 as u64)), v140);
				v202 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v201);
				v203 = (l64(v194)[first(&v140)] as u64);
				v204 = (l64(v199)[first(&v140)] as u64);
				v205 = (l64(v145)[first(&v140)] as u64);
				v206 = (l64(v202)[first(&v140)] as u64);
				v207 = (words1(v196)[first(&v140)] as u32);
				v208 = i56b29e63f2600dab(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v203, v204, v205, v206, v207);
				v210 = lda_u32(add64(v194, splat64(496u64 as u64)), v140);
				v211 = add_r(splat(4u32 as u32), v210);
				v215 = cat_w(add_r(splat(384u32 as u32), mul_r(mul_r(splat(4u32 as u32), v211), splat(v208 as u32))), R([vdupq_n_u32(0); 1]));
				v216 = (l64(v108)[first(&v140)] as u64);
				v217 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v216, 2u32, v215);
				v219 = ceq_r(v217, R([vdupq_n_u32(0); 1]));
				v220 = and_r(v140, v219);
				v221 = orr_r(v139, v220);
				v222 = bic_r(v140, v221);
				v223 = any(&v222);
				if v223 {
					v268 = (l64(v108)[first(&v222)] as u64);
					v269 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v268, 4u32, 384u64);
					if ((!v269)) {
						return ;
					} else {
						if v223 {
							v276 = lda_u32(add64(v92, splat64(8u64 as u64)), v222);
							v277 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v69, v276);
							v279 = lda_u32(add64(v92, splat64(16u64 as u64)), v222);
							v280 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v69, v279);
							sta_u32(add64(v277, splat64(320u64 as u64)), v222, splat(v208 as u32));
							sta_u32(add64(v277, splat64(324u64 as u64)), v222, v211);
							sta_u32(add64(v280, splat64(320u64 as u64)), v222, splat(0u32 as u32));
							sta_u32(add64(v280, splat64(324u64 as u64)), v222, v211);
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
	} else {
		i8890422aa9dc5f10(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v19, a0, a1, a2, v63, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id003b536ab6149f8(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v23: R<1>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = i482841f689e32da5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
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
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i1e1d6904d7f2777f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id012129b556a3d4e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id025f8ac594ad467(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
		i47c0cba83daa7c0d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0a0979a90ef3934(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i76b3a5fab0d84d22(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i750166aa705ecc8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0b888041a918134(cx: Cx) {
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
	ied37d7d1af030e58(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_search`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0f07def7f025c27(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v19: bool;
	let mut v29: u64;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v64: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v145: bool;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v128: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v228: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v582: R<1>;
	let mut v587: R<2>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v261: bool;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v263: R<1>;
	let mut v579: R<1>;
	let mut v602: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v604: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v308: bool;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v310: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v632: bool;
	let mut v302: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v634: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v344: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v666: R<2>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v382: bool;
	let mut v671: R<1>;
	let mut v673: R<1>;
	let mut v676: u32;
	let mut v677: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v370: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v678: u64;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v686: R<1>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v691: R<1>;
	let mut v695: R<2>;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v704: u32;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v575: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: u64;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: u64;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v471: R<2>;
	let mut v475: R<2>;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v503: R<2>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v553: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v568: R<2>;
	'b4: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = false;
		v29 = 0u64;
		v33 = (l64(a0)[first(&v6)] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v6, v35);
		v37 = (l64(a1)[first(&v6)] as u64);
		v39 = eq64(a1, splat64(v37 as u64));
		v40 = bic_r(v6, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(a3)[first(&v6)] as u64);
		v44 = eq64(a3, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a5)[first(&v6)] as u64);
		v49 = eq64(a5, splat64(v47 as u64));
		v50 = bic_r(v6, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			(v59, v60, v61, v62, v63) = (v6, splat(0u32 as u32), v13, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v64 = any(&v59);
					if v64 {
						v73 = lda_u32(add64(a1, splat64(52u64 as u64)), v59);
						v75 = clt_r(v60, v73);
						v76 = and_r(v59, v75);
						v77 = any(&v76);
						if v77 {
							'b14: {
								v83 = ne64(and_r(shrv64(a2, and_r(lo::<1, 2>(cat_w(v60, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v84 = v83;
								v85 = bic_r(v76, v84);
								v86 = any(&v85);
								if v86 {
									v89 = i2653057454e44419(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v85, a0, a1, v60);
									v91 = bsl_r(v85, ceq_r(v89, R([vdupq_n_u32(0); 1])), v83);
									v94 = v91;
									break 'b14;
								} else {
									v94 = v83;
									break 'b14;
								}
							}
							'b22: {
								v95 = v94;
								v96 = and_r(v76, v95);
								v97 = bic_r(v76, v96);
								v98 = bic_r(v97, v61);
								v99 = any(&v98);
								if v99 {
									v102 = ceq_r(v62, splat(12u32 as u32));
									v103 = and_r(v98, v102);
									v104 = bsl_r(v103, splat(if false { u32::MAX } else { 0 }), v63);
									v105 = orr_r(v61, v103);
									v106 = bic_r(v98, v96);
									v107 = bic_r(v106, v105);
									v108 = any(&v107);
									if v108 {
										v120 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v62), R([vdupq_n_u32(0); 1])));
										sta_u8(v120, v107, and_r(v60, splat(0xff)));
										v124 = bsl_r(v107, add_r(v62, splat(1u32 as u32)), v62);
										(v111, v112, v113) = (v105, v124, v104);
										break 'b22;
									} else {
										(v111, v112, v113) = (v105, v62, v104);
										break 'b22;
									}
								} else {
									(v111, v112, v113) = (v61, v62, v63);
									break 'b22;
								}
							}
							v114 = bic_r(v76, v111);
							v115 = any(&v114);
							if v115 {
								v128 = bsl_r(v114, add_r(v60, splat(1u32 as u32)), v60);
								(v59, v60, v61, v62, v63) = (v114, v128, v111, v112, v113);
								continue 'l3;
							} else {
								(v66, v67, v68) = (v111, v112, v113);
								break 'b9;
							}
						} else {
							(v66, v67, v68) = (v61, v62, v63);
							break 'b9;
						}
					} else {
						(v66, v67, v68) = (v61, v62, v63);
						break 'b9;
					}
				}
				v69 = bic_r(v6, v66);
				v70 = any(&v69);
				if v70 {
					v132 = clt_r(v67, splat(2u32 as u32));
					v133 = and_r(v69, v132);
					v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v68);
					v135 = orr_r(v66, v133);
					v136 = bic_r(v69, v135);
					v137 = any(&v136);
					if v137 {
						v140 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v67.0[r], vdupq_n_u32(31))))));
						(v143, v144) = (v136, splat(0u32 as u32));
						'l19: loop {
							'b29: {
								v145 = any(&v143);
								if v145 {
									v163 = clt_r(v144, v140);
									v164 = and_r(v143, v163);
									v165 = any(&v164);
									if v165 {
										sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v144)), R([vdupq_n_u32(0); 1]))), v164, splat64(18446744073709551615u64 as u64));
										v173 = bic_r(v164, v135);
										v174 = any(&v173);
										if v174 {
											v178 = bsl_r(v173, add_r(v144, splat(1u32 as u32)), v144);
											(v143, v144) = (v173, v178);
											continue 'l19;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v147 = fla(cx.fp as u64 + 10496, 8);
							{ let i = words1(iota(0)); stj_u64(v136, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v149 = fla(cx.fp as u64 + 10752, 8);
							{ let i = words1(iota(0)); stj_u64(v136, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v151 = fla(cx.fp as u64 + 11008, 8);
							{ let i = words1(iota(0)); stj_u64(v136, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v153 = i42fbbf5e14a2a682(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v136, a0, a1, v147, v149, v151);
							v155 = ceq_r(v153, R([vdupq_n_u32(0); 1]));
							v156 = and_r(v136, v155);
							v157 = bsl_r(v156, splat(if false { u32::MAX } else { 0 }), v134);
							v158 = orr_r(v135, v156);
							v159 = bic_r(v136, v158);
							v160 = any(&v159);
							if v160 {
								v181 = ld64n((cx.fp as u64 + 10496) as u64);
								v182 = ib7b20f6475d83591(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v159, a3, a4, v67, v181);
								v184 = add_r(a4, mul_r(splat(24u32 as u32), v182));
								v186 = add64(a3, cat_w(v184, R([vdupq_n_u32(0); 1])));
								v187 = ld64n((cx.fp as u64 + 10752) as u64);
								sta_u64(v186, v159, v187);
								v191 = add64(a3, cat_w(add_r(v184, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v192 = ld64n((cx.fp as u64 + 11008) as u64);
								sta_u64(v191, v159, v192);
								v196 = add64(a3, cat_w(add_r(v184, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v197 = ld64n((cx.fp as u64 + 10496) as u64);
								sta_u64(v196, v159, v197);
								v199 = add_r(a4, splat(98304u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v182)), R([vdupq_n_u32(0); 1]))), v159, splat(4294967295u32 as u32));
								(v207, v208, v209, v210, v211, v212, v213) = (v159, v182, v158, v157, splat64(v29 as u64), splat64(v29 as u64), splat64(v29 as u64));
								'l34: loop {
									'b39: {
										v214 = any(&v207);
										if v214 {
											v222 = clt_r(v208, v140);
											v223 = and_r(v207, v222);
											v224 = any(&v223);
											if v224 {
												'b45: {
													v228 = add_r(a4, mul_r(splat(24u32 as u32), v208));
													v231 = lda_u64(add64(a3, cat_w(v228, R([vdupq_n_u32(0); 1]))), v223);
													v233 = eq64(v231, splat64(18446744073709551615u64 as u64));
													v234 = and_r(v223, v233);
													v235 = bic_r(v223, v234);
													v236 = bic_r(v235, v209);
													v237 = any(&v236);
													if v237 {
														v243 = lda_u64(add64(a3, cat_w(add_r(v228, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
														v247 = lda_u64(add64(a3, cat_w(add_r(v228, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
														(v258, v259, v260) = (v236, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l44: loop {
															'b55: {
																v261 = any(&v258);
																if v261 {
																	v266 = clt_r(v259, v67);
																	v267 = and_r(v258, v266);
																	v268 = any(&v267);
																	if v268 {
																		'b64: {
																			v275 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v259), R([vdupq_n_u32(0); 1]))), v267);
																			v276 = v275;
																			v279 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v259.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v284 = and_r(v279, eq64(and_r(shrv64(v247, and_r(lo::<1, 2>(cat_w(v275, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v285 = v284;
																			v286 = and_r(v267, v285);
																			v287 = any(&v286);
																			if v287 {
																				v290 = i86b4ec9735b8d4fd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v286, a0, a1, v276, v247);
																				v291 = bsl_r(v286, v290, v284);
																				v294 = v291;
																				break 'b64;
																			} else {
																				v294 = v284;
																				break 'b64;
																			}
																		}
																		v295 = v294;
																		v296 = and_r(v267, v295);
																		v297 = bsl_r(v296, splat(if true { u32::MAX } else { 0 }), v260);
																		v298 = bic_r(v267, v209);
																		v299 = any(&v298);
																		if v299 {
																			v302 = bsl_r(v298, add_r(v259, splat(1u32 as u32)), v259);
																			(v258, v259, v260) = (v298, v302, v297);
																			continue 'l44;
																		} else {
																			v263 = v297;
																			break 'b55;
																		}
																	} else {
																		v263 = v260;
																		break 'b55;
																	}
																} else {
																	v263 = v260;
																	break 'b55;
																}
															}
															(v305, v306, v307) = (v236, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
															'l60: loop {
																'b74: {
																	v308 = any(&v305);
																	if v308 {
																		v313 = clt_r(v306, v67);
																		v314 = and_r(v305, v313);
																		v315 = any(&v314);
																		if v315 {
																			'b86: {
																				v322 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v306), R([vdupq_n_u32(0); 1]))), v314);
																				v323 = v322;
																				v326 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v306.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v332 = orr_r(v326, ne64(and_r(shrv64(v247, and_r(lo::<1, 2>(cat_w(v322, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v333 = and_r(v314, v332);
																				v334 = bic_r(v314, v333);
																				v335 = bic_r(v334, v209);
																				v336 = any(&v335);
																				if v336 {
																					'b92: {
																						v339 = v263;
																						v340 = and_r(v335, v339);
																						v341 = any(&v340);
																						if v341 {
																							v348 = i86b4ec9735b8d4fd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v340, a0, a1, v323, v247);
																							v350 = bsl_r(v340, ceq_r(v348, R([vdupq_n_u32(0); 1])), v263);
																							v353 = v350;
																							break 'b92;
																						} else {
																							v353 = v263;
																							break 'b92;
																						}
																					}
																					v354 = v353;
																					v355 = and_r(v335, v354);
																					v356 = orr_r(v333, v355);
																					v357 = bic_r(v335, v356);
																					v358 = bic_r(v357, v209);
																					v359 = any(&v358);
																					if v359 {
																						v361 = fla(cx.fp as u64 + 13824, 4);
																						v362 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v358, a0, a1, v323, v247, v361);
																						v364 = cne_r(v362, splat(0u32 as u32));
																						v365 = and_r(v358, v364);
																						v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v307);
																						v344 = v366;
																						break 'b86;
																					} else {
																						v344 = v307;
																						break 'b86;
																					}
																				} else {
																					v344 = v307;
																					break 'b86;
																				}
																			}
																			v345 = bic_r(v314, v209);
																			v346 = any(&v345);
																			if v346 {
																				v370 = bsl_r(v345, add_r(v306, splat(1u32 as u32)), v306);
																				(v305, v306, v307) = (v345, v370, v344);
																				continue 'l60;
																			} else {
																				v310 = v344;
																				break 'b74;
																			}
																		} else {
																			v310 = v307;
																			break 'b74;
																		}
																	} else {
																		v310 = v307;
																		break 'b74;
																	}
																}
																if v237 {
																	(v375, v376, v377, v378, v379, v380, v381) = (v236, splat(0u32 as u32), v209, v210, v211, v212, v213);
																	'l87: loop {
																		v382 = any(&v375);
																		if v382 {
																			v385 = clt_r(v376, v67);
																			v386 = and_r(v375, v385);
																			v387 = any(&v386);
																			if v387 {
																				'b110: {
																					v394 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v376), R([vdupq_n_u32(0); 1]))), v386);
																					v395 = v394;
																					v398 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v376.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v399 = cat_w(v394, R([vdupq_n_u32(0); 1]));
																					v404 = orr_r(v398, ne64(and_r(shrv64(v247, and_r(lo::<1, 2>(v399), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v405 = and_r(v386, v404);
																					v406 = bic_r(v386, v405);
																					v407 = bic_r(v406, v377);
																					v408 = any(&v407);
																					if v408 {
																						'b113: {
																							v411 = v263;
																							v412 = and_r(v407, v411);
																							v413 = any(&v412);
																							if v413 {
																								v424 = i86b4ec9735b8d4fd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v412, a0, a1, v395, v247);
																								v426 = bsl_r(v412, ceq_r(v424, R([vdupq_n_u32(0); 1])), v263);
																								v429 = v426;
																								break 'b113;
																							} else {
																								v429 = v263;
																								break 'b113;
																							}
																						}
																						v430 = v429;
																						v431 = and_r(v407, v430);
																						v432 = orr_r(v405, v431);
																						v433 = bic_r(v407, v432);
																						v434 = bic_r(v433, v377);
																						v435 = any(&v434);
																						if v435 {
																							'b124: {
																								v437 = v310;
																								v438 = and_r(v434, v437);
																								v439 = any(&v438);
																								if v439 {
																									v442 = fla(cx.fp as u64 + 13824, 4);
																									v443 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v438, a0, a1, v395, v247, v442);
																									v445 = bsl_r(v438, ceq_r(v443, splat(0u32 as u32)), v310);
																									v448 = v445;
																									break 'b124;
																								} else {
																									v448 = v310;
																									break 'b124;
																								}
																							}
																							v449 = v448;
																							v450 = and_r(v434, v449);
																							v451 = orr_r(v432, v450);
																							v452 = bic_r(v434, v451);
																							v453 = bic_r(v452, v377);
																							v454 = any(&v453);
																							if v454 {
																								'b129: {
																									v456 = fla(cx.fp as u64 + 14080, 48);
																									v457 = fla(cx.fp as u64 + 15616, 48);
																									v458 = (l64(a0)[first(&v453)] as u64);
																									v460 = eq64(a0, splat64(v458 as u64));
																									v461 = bic_r(v453, v460);
																									v462 = (l64(a1)[first(&v453)] as u64);
																									v464 = eq64(a1, splat64(v462 as u64));
																									v465 = bic_r(v453, v464);
																									v466 = orr_r(v461, v465);
																									v467 = any(&v466);
																									if v467 {
																										ib5b84f2559bea712(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v453, a0, a1, v395, v247);
																										v471 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v453, 48);
																										break 'b129;
																									} else {
																										i4283fb677769c8db(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v453, v458, v462, v395, v247);
																										v475 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v453, 48);
																										break 'b129;
																									}
																								}
																								cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v453, 48);
																								v479 = fla(cx.fp as u64 + 14124, 48);
																								v480 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																								v482 = ceq_r(v480, splat(0u32 as u32));
																								v483 = and_r(v453, v482);
																								v484 = bsl_r(v483, splat(if false { u32::MAX } else { 0 }), v378);
																								v485 = orr_r(v377, v483);
																								v486 = bic_r(v453, v451);
																								v487 = bic_r(v486, v485);
																								v488 = any(&v487);
																								if v488 {
																									'b134: {
																										v490 = fla(cx.fp as u64 + 17152, 8);
																										v491 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v487, v456, v231, v243);
																										{ let i = words1(iota(0)); stj_u64(v487, v491, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																										v493 = fla(cx.fp as u64 + 17408, 8);
																										v494 = fla(cx.fp as u64 + 14088, 48);
																										v495 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																										v496 = ge64(splat64(4294967295u64 as u64), v243);
																										v499 = and_r(v496, ge64(splat64(4294967295u64 as u64), v495));
																										v500 = and_r(v487, v499);
																										v503 = bsl_w(v500, shr64(mul64(v243, v495), (16u64 as u32) % 64), v379);
																										v504 = bic_r(v487, v451);
																										v505 = bic_r(v504, v500);
																										v506 = any(&v505);
																										if v506 {
																											v510 = ge64(v243, v495);
																											v511 = and_r(v505, v510);
																											v512 = bic_r(v505, v510);
																											v514 = bsl_w(v512, v495, bsl_w(v511, v243, v380));
																											v516 = bsl_w(v512, v243, bsl_w(v511, v495, v381));
																											v518 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v505, shr64(v514, (16u64 as u32) % 64), v516);
																											v519 = bsl_w(v505, v518, v503);
																											(v522, v523, v524) = (v519, v514, v516);
																											break 'b134;
																										} else {
																											(v522, v523, v524) = (v503, v380, v381);
																											break 'b134;
																										}
																									}
																									{ let i = words1(iota(0)); stj_u64(v487, v522, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v526 = fla(cx.fp as u64 + 17664, 8);
																									{ let i = words1(iota(0)); stj_u64(v487, orr_r(v247, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v399), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v530 = i42fbbf5e14a2a682(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v487, a0, a1, v526, v490, v493);
																									v532 = ceq_r(v530, R([vdupq_n_u32(0); 1]));
																									v533 = and_r(v487, v532);
																									v534 = bsl_r(v533, splat(if false { u32::MAX } else { 0 }), v484);
																									v535 = orr_r(v485, v533);
																									v536 = bic_r(v504, v535);
																									v537 = any(&v536);
																									if v537 {
																										v539 = ld64n((cx.fp as u64 + 17664) as u64);
																										v540 = ib7b20f6475d83591(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v536, a3, a4, v67, v539);
																										v542 = add_r(a4, mul_r(splat(24u32 as u32), v540));
																										v543 = ld64n((cx.fp as u64 + 17152) as u64);
																										v545 = add64(a3, cat_w(v542, R([vdupq_n_u32(0); 1])));
																										v546 = lda_u64(v545, v536);
																										v548 = lt64(v543, v546);
																										v549 = and_r(v536, v548);
																										v550 = any(&v549);
																										if v550 {
																											v553 = ld64n((cx.fp as u64 + 17152) as u64);
																											sta_u64(v545, v549, v553);
																											v557 = add64(a3, cat_w(add_r(v542, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																											v558 = ld64n((cx.fp as u64 + 17408) as u64);
																											sta_u64(v557, v549, v558);
																											v562 = add64(a3, cat_w(add_r(v542, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																											v563 = ld64n((cx.fp as u64 + 17664) as u64);
																											sta_u64(v562, v549, v563);
																											v568 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v540)), R([vdupq_n_u32(0); 1])));
																											sta_u32(v568, v549, orr_r(v208, R(core::array::from_fn(|r| vshlq_u32(v376.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																											(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																											break 'b110;
																										} else {
																											(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																											break 'b110;
																										}
																									} else {
																										(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																										break 'b110;
																									}
																								} else {
																									(v416, v417, v418, v419, v420) = (v485, v484, v379, v380, v381);
																									break 'b110;
																								}
																							} else {
																								(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																								break 'b110;
																							}
																						} else {
																							(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																							break 'b110;
																						}
																					} else {
																						(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																						break 'b110;
																					}
																				}
																				v421 = bic_r(v386, v416);
																				v422 = any(&v421);
																				if v422 {
																					v575 = bsl_r(v421, add_r(v376, splat(1u32 as u32)), v376);
																					(v375, v376, v377, v378, v379, v380, v381) = (v421, v575, v416, v417, v418, v419, v420);
																					continue 'l87;
																				} else {
																					(v250, v251, v252, v253, v254) = (v416, v417, v418, v419, v420);
																					break 'b45;
																				}
																			} else {
																				(v250, v251, v252, v253, v254) = (v377, v378, v379, v380, v381);
																				break 'b45;
																			}
																		} else {
																			(v250, v251, v252, v253, v254) = (v377, v378, v379, v380, v381);
																			break 'b45;
																		}
																	}
																} else {
																	(v250, v251, v252, v253, v254) = (v209, v210, v211, v212, v213);
																	break 'b45;
																}
															}
														}
													} else {
														(v250, v251, v252, v253, v254) = (v209, v210, v211, v212, v213);
														break 'b45;
													}
												}
												v255 = bic_r(v223, v250);
												v256 = any(&v255);
												if v256 {
													v579 = bsl_r(v255, add_r(v208, splat(1u32 as u32)), v208);
													(v207, v208, v209, v210, v211, v212, v213) = (v255, v579, v250, v251, v252, v253, v254);
													continue 'l34;
												} else {
													(v216, v217) = (v250, v251);
													break 'b39;
												}
											} else {
												(v216, v217) = (v209, v210);
												break 'b39;
											}
										} else {
											(v216, v217) = (v209, v210);
											break 'b39;
										}
									}
									v218 = bic_r(v159, v216);
									v219 = any(&v218);
									if v219 {
										v582 = sub_r(v140, splat(1u32 as u32));
										v587 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v582)), R([vdupq_n_u32(0); 1]))), v218);
										v589 = eq64(v587, splat64(18446744073709551615u64 as u64));
										v590 = and_r(v218, v589);
										v591 = bsl_r(v590, splat(if false { u32::MAX } else { 0 }), v217);
										v592 = orr_r(v216, v590);
										v593 = bic_r(v218, v592);
										v594 = any(&v593);
										if v594 {
											(v599, v600, v601) = (v593, v582, splat(0u32 as u32));
											'l52: loop {
												'b63: {
													v602 = any(&v599);
													if v602 {
														v609 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v600)), R([vdupq_n_u32(0); 1])));
														v610 = lda_u32(v609, v599);
														v612 = cne_r(v610, splat(4294967295u32 as u32));
														v613 = and_r(v599, v612);
														v614 = any(&v613);
														if v614 {
															v618 = bsl_r(v613, add_r(v601, splat(1u32 as u32)), v601);
															v619 = bic_r(v613, v592);
															v620 = any(&v619);
															if v620 {
																v623 = lda_u32(v609, v619);
																v625 = bsl_r(v619, and_r(v623, splat(65535u32 as u32)), v600);
																(v599, v600, v601) = (v619, v625, v618);
																continue 'l52;
															} else {
																v604 = v618;
																break 'b63;
															}
														} else {
															v604 = v601;
															break 'b63;
														}
													} else {
														v604 = v601;
														break 'b63;
													}
												}
												(v628, v629, v630, v631) = (v593, v582, v604, splat64(0u64 as u64));
												'l69: loop {
													'b83: {
														v632 = any(&v628);
														if v632 {
															v639 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v629)), R([vdupq_n_u32(0); 1])));
															v640 = lda_u32(v639, v628);
															v642 = cne_r(v640, splat(4294967295u32 as u32));
															v643 = and_r(v628, v642);
															v644 = any(&v643);
															if v644 {
																v647 = add_r(a4, splat(114688u32 as u32));
																v648 = lda_u32(v639, v643);
																v653 = lda_u8(add64(a3, cat_w(add_r(v647, R(core::array::from_fn(|r| vshlq_u32(v648.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v643);
																v655 = bsl_r(v643, sub_r(v630, splat(1u32 as u32)), v630);
																v657 = lda_u32(add64(a1, splat64(56u64 as u64)), v643);
																sta_u8(add64(a5, cat_w(add_r(add_r(v657, splat(24u32 as u32)), v655), R([vdupq_n_u32(0); 1]))), v643, v653);
																v666 = bsl_w(v643, orr_r(v631, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v653, R([vdupq_n_u32(0); 1]))), splat(63)))), v631);
																v667 = bic_r(v643, v592);
																v668 = any(&v667);
																if v668 {
																	v671 = lda_u32(v639, v667);
																	v673 = bsl_r(v667, and_r(v671, splat(65535u32 as u32)), v629);
																	(v628, v629, v630, v631) = (v667, v673, v655, v666);
																	continue 'l69;
																} else {
																	v634 = v666;
																	break 'b83;
																}
															} else {
																v634 = v631;
																break 'b83;
															}
														} else {
															v634 = v631;
															break 'b83;
														}
													}
													'b98: {
														if v594 {
															(v676, v677) = (0u32, v604);
															'l97: loop {
																'b107: {
																	v678 = (v676 as u64);
																	v682 = eq64(and_r(shr64(v634, (v678 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v683 = and_r(v593, v682);
																	v684 = any(&v683);
																	if v684 {
																		v691 = lda_u32(add64(a1, splat64(56u64 as u64)), v683);
																		v695 = add64(a5, cat_w(add_r(add_r(v691, splat(24u32 as u32)), v677), R([vdupq_n_u32(0); 1])));
																		sta_u8(v695, v683, splat(((v676 as u8)) as u32));
																		v699 = bsl_r(v683, add_r(v677, splat(1u32 as u32)), v677);
																		v702 = v699;
																		break 'b107;
																	} else {
																		v702 = v677;
																		break 'b107;
																	}
																}
																if v594 {
																	v704 = v676.wrapping_add(1u32);
																	if v594 {
																		if ((v704 < 64u32)) {
																			(v676, v677) = (v704, v702);
																			continue 'l97;
																		} else {
																			break 'b98;
																		}
																	} else {
																		break 'b98;
																	}
																} else {
																	break 'b98;
																}
															}
														} else {
															break 'b98;
														}
													}
													v686 = bsl_r(v593, splat(if true { u32::MAX } else { 0 }), v591);
													v57 = v686;
													break 'b4;
												}
											}
										} else {
											v57 = v591;
											break 'b4;
										}
									} else {
										v57 = v217;
										break 'b4;
									}
								}
							} else {
								v57 = v157;
								break 'b4;
							}
						}
					} else {
						v57 = v134;
						break 'b4;
					}
				} else {
					v57 = v68;
					break 'b4;
				}
			}
		} else {
			v55 = id81820ca2ff4ad20(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v33, v37, a2, v42, a4, v47);
			v57 = v55;
			break 'b4;
		}
	}
	return v57;
}

