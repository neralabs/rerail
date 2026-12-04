//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937223c965c33dce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v46: u32;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v205: bool;
	let mut v288: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v235: bool;
	let mut v323: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	v16 = k;
	v46 = 0u32;
	v60 = (l64(a3)[first(&v16)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v16, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 39936);
		{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v16)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v16)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v16, v74);
		v76 = bic_r(v16, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(8u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				'b12: {
					v141 = lda_u32(add64(v89, splat64(0u64 as u64)), v137);
					v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v137, v66, v141);
					v144 = lda_u32(add64(v89, splat64(12u64 as u64)), v137);
					v145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v137, v66, v144);
					v147 = lda_u32(add64(v89, splat64(8u64 as u64)), v137);
					v148 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v137, v66, v147);
					v150 = lda_u32(add64(v95, splat64(8u64 as u64)), v137);
					v151 = add64(v148, splat64(324u64 as u64));
					v152 = lda_u32(v151, v137);
					v153 = lda_u32(v151, v137);
					v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v153, v108), splat(0u32 as u32))));
					v159 = ceq_r(v150, splat(0u32 as u32));
					v160 = and_r(v137, v159);
					v161 = bic_r(v137, v159);
					v162 = any(&v160);
					if v162 {
						v166 = lda_u32(add64(v142, splat64(500u64 as u64)), v160);
						v167 = bsl_r(v160, { let w0 = words1(v108); let w1 = words1(v166); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v169 = lda_u32(add64(v142, splat64(504u64 as u64)), v160);
						v174 = lda_u32(add64(v142, cat_w(add_r(v169, mul_r(splat(4u32 as u32), v167)), R([vdupq_n_u32(0); 1]))), v160);
						v176 = bsl_r(v160, bsl_r(v160, { let w0 = words1(v108); let w1 = words1(v166); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(0u32 as u32));
						(v179, v180) = (v174, v176);
						break 'b12;
					} else {
						(v179, v180) = (splat(v46 as u32), splat(0u32 as u32));
						break 'b12;
					}
				}
				'b17: {
					v181 = any(&v161);
					if v181 {
						'b18: {
							v184 = ceq_r(v150, splat(1u32 as u32));
							v185 = and_r(v161, v184);
							v186 = bic_r(v161, v184);
							v187 = any(&v185);
							if v187 {
								v195 = lda_u32(add64(v142, splat64(516u64 as u64)), v185);
								v200 = lda_u32(add64(v142, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v185);
								v201 = bsl_r(v185, v200, v179);
								v204 = v201;
								break 'b18;
							} else {
								v204 = v179;
								break 'b18;
							}
						}
						v205 = any(&v186);
						if v205 {
							'b29: {
								v208 = ceq_r(v150, splat(2u32 as u32));
								v209 = and_r(v186, v208);
								v210 = bic_r(v186, v208);
								v211 = any(&v209);
								if v211 {
									v215 = lda_u32(add64(v145, splat64(352u64 as u64)), v209);
									v217 = ceq_r(v215, splat(1u32 as u32));
									v218 = and_r(v209, v217);
									v219 = bic_r(v209, v217);
									v221 = lda_u32(add64(v142, splat64(536u64 as u64)), v218);
									v223 = add_r(bsl_r(v219, splat(0u32 as u32), v221), v108);
									v225 = lda_u32(add64(v142, splat64(524u64 as u64)), v209);
									v230 = lda_u32(add64(v142, cat_w(add_r(v225, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1]))), v209);
									v231 = bsl_r(v209, v230, v204);
									v234 = v231;
									break 'b29;
								} else {
									v234 = v204;
									break 'b29;
								}
							}
							v235 = any(&v210);
							if v235 {
								'b38: {
									v238 = lda_u32(add64(v142, splat64(528u64 as u64)), v210);
									v239 = bsl_r(v210, { let w0 = words1(v108); let w1 = words1(v238); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v241 = lda_u32(add64(v142, splat64(532u64 as u64)), v210);
									v246 = lda_u32(add64(v142, cat_w(add_r(v241, mul_r(splat(4u32 as u32), v239)), R([vdupq_n_u32(0); 1]))), v210);
									v247 = bsl_r(v210, v246, v234);
									v249 = lda_u32(add64(v145, splat64(352u64 as u64)), v210);
									v251 = cne_r(v249, splat(0u32 as u32));
									v252 = and_r(v210, v251);
									v253 = bic_r(v210, v251);
									v254 = any(&v252);
									if v254 {
										v258 = lda_u32(add64(v89, splat64(20u64 as u64)), v252);
										v259 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v252, v66, v258);
										v265 = lda_u32(add64(v259, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v252, { let w0 = words1(v108); let w1 = words1(v238); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])))), R([vdupq_n_u32(0); 1]))), v252);
										v268 = v265;
										break 'b38;
									} else {
										v268 = splat(v46 as u32);
										break 'b38;
									}
								}
								'b41: {
									v269 = any(&v253);
									if v269 {
										v272 = bsl_r(v253, bsl_r(v253, { let w0 = words1(v108); let w1 = words1(v238); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v268);
										v275 = v272;
										break 'b41;
									} else {
										v275 = v268;
										break 'b41;
									}
								}
								v276 = bsl_r(v210, v275, v180);
								v283 = lda_u32(add64(v145, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v276), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v210);
								v284 = bsl_r(v210, v283, splat(0u32 as u32));
								(v190, v191, v192) = (v247, v276, v284);
								break 'b17;
							} else {
								(v190, v191, v192) = (v234, v180, splat(0u32 as u32));
								break 'b17;
							}
						} else {
							(v190, v191, v192) = (v204, v180, splat(0u32 as u32));
							break 'b17;
						}
					} else {
						(v190, v191, v192) = (v179, v180, splat(0u32 as u32));
						break 'b17;
					}
				}
				(v286, v287) = (v137, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v288 = any(&v286);
						if v288 {
							v308 = clt_r(v287, v152);
							v309 = and_r(v286, v308);
							v310 = any(&v309);
							if v310 {
								sta_u32(add64(v148, cat_w(add_r(v157, mul_r(splat(4u32 as u32), v287)), R([vdupq_n_u32(0); 1]))), v309, splat(0u32 as u32));
								v318 = bic_r(v309, v136);
								v319 = any(&v318);
								if v319 {
									v323 = bsl_r(v318, add_r(v287, splat(1u32 as u32)), v287);
									(v286, v287) = (v318, v323);
									continue 'l19;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						} else {
							break 'b28;
						}
					}
					sta_u32(add64(v148, cat_w(add_r(v157, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v137, v190);
					sta_u32(add64(v148, cat_w(add_r(v157, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v137, v191);
					sta_u32(add64(v148, cat_w(add_r(v157, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v137, splat(1u32 as u32));
					v303 = cgt_r(v152, splat(4u32 as u32));
					v304 = and_r(v137, v303);
					v305 = any(&v304);
					if v305 {
						sta_u32(add64(v148, cat_w(add_r(v157, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v304, v192);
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
		id924ce0f53bb6e80(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v16, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ord_a0`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i938172af81e7d368(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v52: R<2>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(v24, cat_w(v17, R([vdupq_n_u32(0); 1])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v52 = bsl_w(v43, mul64(v24, splat64(16u64 as u64)), v24);
								(v23, v24, v25) = (v43, v52, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(120u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(132u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = iee33512e725af3c0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93a5858f25351d99(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u64;
	let mut v24: bool;
	let mut v45: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v40: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v56: bool;
	let mut v53: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v82: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v69: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v74: u64;
	let mut v78: u64;
	let mut v76: u64;
	let mut v79: u64;
	'b3: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v15 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v17 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v15 {
			v26 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v24 = (v17 < 32u32);
				if v24 {
					v45 = v17;
					break 'b6;
				} else {
					v45 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v45)) {
				(v28, v29, v30, v31, v32, v33) = (1u32, v7, v7, 0u64, v7, v9);
				'l9: loop {
					'b12: {
						v34 = (v19 as u64);
						v35 = (v28 as u64);
						v40 = if any(&v4) { v34.wrapping_mul(v35).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64) } else { v29 };
						if ((v40 >= v21)) {
							(v50, v51, v52) = (v30, v31, v32);
							break 'b12;
						} else {
							v56 = any(&v4);
							if v56 {
								'b21: {
									v60 = v21.wrapping_sub(v40).wrapping_sub(1u64).wrapping_mul(64u64);
									v62 = v60.checked_div(((v17 as u64))).unwrap_or(0);
									v63 = 1u64.wrapping_shl(v35 as u32);
									if ((v63 < v62)) {
										v67 = if any(&v4) { v63 } else { v30 };
										v71 = v67;
										break 'b21;
									} else {
										v69 = if any(&v4) { v62 } else { v30 };
										v71 = v69;
										break 'b21;
									}
								}
								'b27: {
									if ((v71 > v31)) {
										v74 = if any(&v4) { v71 } else { v32 };
										v78 = v74;
										break 'b27;
									} else {
										v76 = if any(&v4) { v31 } else { v32 };
										v78 = v76;
										break 'b27;
									}
								}
								v79 = if any(&v4) { v78 } else { v31 };
								(v50, v51, v52) = (v71, v79, v78);
								break 'b12;
							} else {
								(v50, v51, v52) = (v30, v31, v32);
								break 'b12;
							}
						}
					}
					v53 = any(&v4);
					if v53 {
						v82 = if any(&v4) { v28.wrapping_add(1u32) } else { v28 };
						if v53 {
							'b26: {
								if v24 {
									v87 = if any(&v4) { v17 } else { v33 };
									v91 = v87;
									break 'b26;
								} else {
									v89 = if any(&v4) { 32u32 } else { v33 };
									v91 = v89;
									break 'b26;
								}
							}
							if ((v82 < v91)) {
								(v28, v29, v30, v31, v32, v33) = (v82, v40, v50, v51, v52, v91);
								continue 'l9;
							} else {
								v26 = v51;
								break 'b3;
							}
						} else {
							v26 = v51;
							break 'b3;
						}
					} else {
						v26 = v51;
						break 'b3;
					}
				}
			} else {
				v26 = 0u64;
				break 'b3;
			}
		}
	}
	return v26;
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93e654400e83ef09(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	v2 = k;
	v8 = add_r(a1, splat(24u32 as u32));
	v11 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v8), 1);
	v13 = v11;
	v15 = and_r(v8, splat(((18446744073709551608u64 as u32)) as u32));
	v17 = add_r(v15, mul_r(v13, splat(8u32 as u32)));
	v18 = a2.wrapping_mul(776u32);
	v19 = add_r(v17, splat(v18 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	return v22;
}

/// `merge_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93ec56ec27b80053(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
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
				v124 = lda_u32(add64(v72, splat64(4u64 as u64)), v120);
				v125 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v49, v124);
				v126 = add64(v78, splat64(8u64 as u64));
				v127 = (l64(v125)[first(&v120)] as u64);
				v128 = (l64(v126)[first(&v120)] as u64);
				ibc866401c427deab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v127, v128, 1u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i766ffbee94df7b21(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93fb0329cfb821a7(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v7 = (cx.fp as u64 + 2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64 + 2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64 + 2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64 + 2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = if3fbb86de4713342(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(8u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9403676859ec8fe0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i940d09e877ffad04(cx: Cx) {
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
	iaab51c78a49caa79(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i941fa72279ceb4f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v167 = i052676ee3467dd86(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i695a08adbd592be5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9438cd249a42e9c5(cx: Cx) {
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
	ia974d9b0fd4941c9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94bec2a01c7f7a1d(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 768, 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla(cx.fp as u64 + 1024, 4);
						v35 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = idbf3679b0d5939f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c409c485fda500(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i0773272d0a0a229f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c6d4f9acf8f49a(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	v3 = k;
	v9 = (cx.fp as u64 + 5888);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v9 as u64) as *mut u8, 176); }
	v11 = (cx.fp as u64 + 6192);
	(((v11 as u64)) as *mut u32).write_unaligned(a1);
	v13 = (cx.fp as u64 + 6196);
	(((v13 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v15 = (cx.fp as u64 + 6200);
	(((v15 as u64)) as *mut u32).write_unaligned(a1);
	v17 = (cx.fp as u64 + 6188);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64 + 6204);
	(((v19 as u64)) as *mut u32).write_unaligned(2u32);
	v21 = (cx.fp as u64 + 6208);
	(((v21 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v23 = (cx.fp as u64 + 6212);
	(((v23 as u64)) as *mut u32).write_unaligned(0u32);
	v25 = (cx.fp as u64 + 6216);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v27 = (cx.fp as u64 + 6220);
	(((v27 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64 + 6224);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64 + 6232);
	(((v31 as u64)) as *mut u64).write_unaligned(0u64);
	v33 = (cx.fp as u64 + 6064);
	(((v33 as u64)) as *mut u64).write_unaligned(0u64);
	v35 = (cx.fp as u64 + 6184);
	(((v35 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = (cx.fp as u64 + 6152);
	(((v37 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v39 = (cx.fp as u64 + 6160);
	(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v41 = (cx.fp as u64 + 6168);
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	v43 = (cx.fp as u64 + 6176);
	(((v43 as u64)) as *mut u64).write_unaligned(0u64);
	v45 = (cx.fp as u64 + 17408);
	{ let f = [(v9 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v45 as u64) as *mut u8, 352); }
	return ;
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95107f1d74a14b09(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v63: bool;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v459: R<1>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v239: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v315: u32;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v339: u32;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v391: R<2>;
	let mut v389: bool;
	let mut v396: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v414: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v437: R<1>;
	v19 = k;
	v49 = R([vdupq_n_u32(0); 1]);
	v50 = 0u32;
	v63 = false;
	v72 = (l64(a3)[first(&v19)] as u64);
	v74 = eq64(a3, splat64(v72 as u64));
	v75 = bic_r(v19, v74);
	v76 = any(&v75);
	if v76 {
		v78 = (cx.fp as u64 + 7936);
		v79 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v81 = (cx.fp as u64 + 40960);
		{ let f = [(v81 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v79 as u64) as *mut u8, 176); }
		{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v78 as u64) as *mut u8, 176); }
		v84 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
		v86 = ceq_r(v84, splat(4294967295u32 as u32));
		v87 = and_r(v19, v86);
		v88 = bic_r(v19, v87);
		v89 = any(&v88);
		if v89 {
			'b7: {
				v93 = (words1(v84)[first(&v88)] as u32);
				v94 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v88, a5, a3, v93);
				v96 = lda_u32(add64(a3, splat64(12u64 as u64)), v88);
				v101 = bsl_w(v88, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v84, v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = lda_u32(add64(a3, splat64(16u64 as u64)), v88);
				v107 = bsl_w(v88, add64(splat64(a2 as u64), cat_w(mul_r(v84, v103), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v113 = mul64(cat_w(mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v115 = bsl_w(v88, add64(splat64(a4 as u64), v113), splat64(a4 as u64));
				v117 = bsl_w(v88, add64(splat64(a5 as u64), v113), splat64(a5 as u64));
				v120 = add_r(mul_r(sub_r(splat(a27 as u32), v94), splat(8u32 as u32)), a28);
				v121 = lda_u32(a3, v88);
				v126 = lda_u32(add64(v115, mul64(cat_w(add_r(splat(0u32 as u32), v121), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v88);
				v127 = cge_r(v120, v126);
				v128 = v127;
				v129 = bic_r(v88, v128);
				v130 = any(&v129);
				if v130 {
					v134 = lda_u32(add64(v117, splat64(360u64 as u64)), v129);
					v135 = cne_r(v134, splat(0u32 as u32));
					v136 = v135;
					v137 = bic_r(v129, v136);
					v139 = lda_u32(add64(v117, splat64(364u64 as u64)), v137);
					v142 = bsl_r(v129, orr_r(v135, cne_r(v139, splat(0u32 as u32))), v127);
					v145 = v142;
					break 'b7;
				} else {
					v145 = v127;
					break 'b7;
				}
			}
			v146 = v145;
			v147 = and_r(v88, v146);
			v148 = orr_r(v87, v147);
			v149 = bic_r(v88, v148);
			v150 = any(&v149);
			if v150 {
				'b14: {
					v153 = lda_u32(add64(v107, splat64(4u64 as u64)), v149);
					v154 = lda_u32(v107, v149);
					v155 = ceq_r(v154, splat(4u32 as u32));
					v156 = ceq_r(v154, splat(3u32 as u32));
					v158 = orr_r(v155, v156);
					v159 = and_r(v149, v158);
					v160 = any(&v159);
					if v160 {
						v164 = lda_u32(add64(v101, splat64(4u64 as u64)), v159);
						v165 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v159, v78, v164);
						v167 = lda_u32(add64(v165, splat64(320u64 as u64)), v159);
						v170 = cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v167)), R([vdupq_n_u32(0); 1]));
						v171 = (l64(v117)[first(&v159)] as u64);
						v172 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v159, v171, 10u32, v170);
						v174 = ceq_r(v172, R([vdupq_n_u32(0); 1]));
						v175 = and_r(v159, v174);
						v176 = bic_r(v159, v175);
						v177 = bic_r(v176, v148);
						v178 = any(&v177);
						if v178 {
							v187 = lda_u32(add64(v101, splat64(40u64 as u64)), v177);
							v188 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v177, v78, v187);
							sta_u32(add64(v188, splat64(320u64 as u64)), v177, splat(0u32 as u32));
							v191 = v156;
							v192 = and_r(v177, v191);
							v193 = orr_r(v175, v192);
							v181 = v193;
							break 'b14;
						} else {
							v181 = v175;
							break 'b14;
						}
					} else {
						v181 = v49;
						break 'b14;
					}
				}
				'b19: {
					v182 = bic_r(v149, v181);
					v183 = bic_r(v182, v148);
					v184 = any(&v183);
					if v184 {
						v197 = lda_u32(add64(v101, splat64(0u64 as u64)), v183);
						v198 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v183, v78, v197);
						v200 = lda_u32(add64(v101, splat64(4u64 as u64)), v183);
						v201 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v183, v78, v200);
						v202 = add64(v201, splat64(352u64 as u64));
						v203 = lda_u32(v202, v183);
						v204 = ceq_r(v203, splat(0u32 as u32));
						v205 = v204;
						v206 = bic_r(v183, v205);
						v207 = add64(v201, splat64(356u64 as u64));
						v208 = lda_u32(v207, v206);
						v211 = orr_r(v204, cne_r(v208, splat(0u32 as u32)));
						v212 = and_r(v183, v211);
						v213 = orr_r(v181, v212);
						v214 = bic_r(v183, v213);
						v215 = bic_r(v214, v148);
						v216 = any(&v215);
						if v216 {
							'b24: {
								v220 = add64(v201, splat64(324u64 as u64));
								v221 = lda_u32(v220, v215);
								v223 = cne_r(v221, splat(0u32 as u32));
								v224 = and_r(v215, v223);
								v225 = any(&v224);
								if v225 {
									sta_u32(v207, v224, splat(1u32 as u32));
									v229 = orr_r(v213, v224);
									v232 = v229;
									break 'b24;
								} else {
									v232 = v213;
									break 'b24;
								}
							}
							v233 = bic_r(v215, v232);
							v234 = bic_r(v233, v148);
							v235 = any(&v234);
							if v235 {
								'b32: {
									if v235 {
										(v239, v240, v241, v242, v243, v244, v245, v246) = (0u32, splat(if v63 { u32::MAX } else { 0 }), splat(if v63 { u32::MAX } else { 0 }), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l31: loop {
											'b39: {
												v248 = add_r(mul_r(v153, splat(8u32 as u32)), splat(v239 as u32));
												v250 = lda_u32(add64(v198, splat64(324u64 as u64)), v234);
												v256 = lda_u32(add64(v198, cat_w(add_r(add_r(v250, mul_r(splat(128u32 as u32), v248)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v234);
												v258 = bsl_r(v234, cne_r(v256, splat(0u32 as u32)), v240);
												v260 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
												v261 = and_r(v234, v260);
												v262 = bic_r(v234, v261);
												v263 = bic_r(v262, v148);
												v264 = any(&v263);
												if v264 {
													'b42: {
														v275 = lda_u32(add64(v101, splat64((((2u32.wrapping_add(v239) as u64)).wrapping_mul(4u64)) as u64)), v263);
														v276 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v263, v78, v275);
														v278 = lda_u32(add64(v276, splat64(328u64 as u64)), v263);
														v280 = bsl_r(v263, ceq_r(v278, splat(810440018u32 as u32)), v241);
														v281 = v280;
														v282 = and_r(v263, v281);
														v283 = bic_r(v263, v281);
														v284 = any(&v282);
														if v284 {
															v295 = lda_u32(add64(v276, splat64(336u64 as u64)), v282);
															v297 = lda_u32(add64(v276, splat64(332u64 as u64)), v282);
															v299 = clt_r(v295, v297);
															v300 = and_r(v282, v299);
															v301 = bic_r(v282, v299);
															v303 = bsl_r(v301, v297, bsl_r(v300, v295, v242));
															v304 = bsl_r(v282, v303, v243);
															(v307, v308) = (v304, v303);
															break 'b42;
														} else {
															(v307, v308) = (v243, v242);
															break 'b42;
														}
													}
													v309 = bsl_r(v283, splat(0u32 as u32), v307);
													v311 = lda_u32(add64(v276, splat64(340u64 as u64)), v282);
													v313 = bsl_r(v283, splat(0u32 as u32), bsl_r(v282, v311, v244));
													v315 = 384u32.wrapping_add(8u32.wrapping_mul(v239));
													v318 = add64(v201, splat64(((v315.wrapping_add(4u32) as u64)) as u64));
													v319 = lda_u32(v318, v263);
													v321 = cgt_r(v313, splat(0u32 as u32));
													v322 = and_r(v263, v321);
													v323 = bsl_r(v322, splat(if true { u32::MAX } else { 0 }), v245);
													v325 = cgt_r(v309, v319);
													v326 = and_r(v263, v325);
													v327 = bsl_r(v326, splat(if true { u32::MAX } else { 0 }), v246);
													v329 = ceq_r(v154, splat(2u32 as u32));
													v330 = and_r(v263, v329);
													v331 = any(&v330);
													if v331 {
														sta_u32(add64(v201, splat64(((v315 as u64)) as u64)), v330, v319);
														sta_u32(v318, v330, v309);
														(v287, v288, v289, v290, v291, v292) = (v280, v308, v309, v313, v323, v327);
														break 'b39;
													} else {
														(v287, v288, v289, v290, v291, v292) = (v280, v308, v309, v313, v323, v327);
														break 'b39;
													}
												} else {
													(v287, v288, v289, v290, v291, v292) = (v241, v242, v243, v244, v245, v246);
													break 'b39;
												}
											}
											if v235 {
												v339 = v239.wrapping_add(1u32);
												if v235 {
													if ((v339 < 8u32)) {
														(v239, v240, v241, v242, v243, v244, v245, v246) = (v339, v258, v287, v288, v289, v290, v291, v292);
														continue 'l31;
													} else {
														(v266, v267) = (v291, v292);
														break 'b32;
													}
												} else {
													(v266, v267) = (v291, v292);
													break 'b32;
												}
											} else {
												(v266, v267) = (v291, v292);
												break 'b32;
											}
										}
									} else {
										(v266, v267) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										break 'b32;
									}
								}
								if v235 {
									v348 = ceq_r(v154, splat(2u32 as u32));
									v349 = and_r(v234, v348);
									v350 = orr_r(v232, v349);
									v351 = bic_r(v234, v350);
									v352 = bic_r(v351, v148);
									v353 = any(&v352);
									if v353 {
										'b51: {
											v356 = v266;
											v357 = and_r(v352, v356);
											v358 = any(&v357);
											if v358 {
												sta_u32(v207, v357, splat(2u32 as u32));
												v362 = orr_r(v350, v357);
												v365 = v362;
												break 'b51;
											} else {
												v365 = v350;
												break 'b51;
											}
										}
										v366 = bic_r(v352, v365);
										v367 = bic_r(v366, v148);
										v368 = any(&v367);
										if v368 {
											'b60: {
												v370 = add64(v201, splat64(364u64 as u64));
												v371 = lda_u32(v370, v367);
												v373 = ceq_r(v371, splat(1u32 as u32));
												v374 = and_r(v367, v373);
												v375 = bic_r(v367, v373);
												v376 = any(&v374);
												if v376 {
													'b61: {
														v379 = add64(v201, splat64(372u64 as u64));
														v380 = lda_u32(v379, v374);
														sta_u32(v379, v374, splat(0u32 as u32));
														v383 = cne_r(v380, splat(0u32 as u32));
														v384 = and_r(v374, v383);
														v385 = bic_r(v374, v383);
														v386 = any(&v384);
														if v386 {
															v391 = add64(v201, splat64(368u64 as u64));
															sta_u32(v391, v384, sub_r(splat(4294967295u32 as u32), v380));
															break 'b61;
														} else {
															break 'b61;
														}
													}
													v396 = any(&v385);
													if v396 {
														sta_u32(v370, v385, splat(2u32 as u32));
														break 'b60;
													} else {
														break 'b60;
													}
												} else {
													break 'b60;
												}
											}
											'b68: {
												v389 = any(&v375);
												if v389 {
													sta_u32(v370, v375, splat(0u32 as u32));
													v403 = ceq_r(v267, R([vdupq_n_u32(0); 1]));
													v404 = and_r(v375, v403);
													v405 = any(&v404);
													if v405 {
														sta_u32(v207, v404, splat(1u32 as u32));
														v414 = orr_r(v365, v404);
														v408 = v414;
														break 'b68;
													} else {
														v408 = v365;
														break 'b68;
													}
												} else {
													v408 = v365;
													break 'b68;
												}
											}
											v409 = bic_r(v367, v408);
											v410 = bic_r(v409, v148);
											v411 = any(&v410);
											if v411 {
												'b73: {
													v417 = lda_u32(v202, v410);
													v419 = cge_r(v417, splat(1024u32 as u32));
													v420 = and_r(v410, v419);
													v421 = any(&v420);
													if v421 {
														sta_u32(v207, v420, splat(1u32 as u32));
														{ let a = l64(v220); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v420); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
														v426 = add64(v117, splat64(360u64 as u64));
														sta_u32(v426, v420, splat(((2147483648u32 | 6u32)) as u32));
														v429 = orr_r(v408, v420);
														v432 = v429;
														break 'b73;
													} else {
														v432 = v408;
														break 'b73;
													}
												}
												v433 = bic_r(v410, v432);
												v434 = bic_r(v433, v148);
												v435 = any(&v434);
												if v435 {
													v437 = lda_u32(v202, v434);
													sta_u32(v202, v434, add_r(v437, splat(1u32 as u32)));
													break 'b19;
												} else {
													break 'b19;
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v150 {
					v443 = lda_u32(add64(v101, splat64(4u64 as u64)), v149);
					v444 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v149, v78, v443);
					v446 = lda_u32(add64(v107, splat64(8u64 as u64)), v149);
					v448 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v446));
					v449 = add_r(v448, splat(4u32 as u32));
					v451 = lda_u32(add64(v117, splat64(44u64 as u64)), v149);
					v453 = cle_r(v449, v451);
					v454 = and_r(v149, v453);
					v455 = any(&v454);
					if v455 {
						v459 = lda_u32(add64(v101, splat64(44u64 as u64)), v454);
						v460 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v454, v78, v459);
						v462 = add64(v460, cat_w(v448, R([vdupq_n_u32(0); 1])));
						v464 = lda_u32(add64(v444, splat64(352u64 as u64)), v454);
						v465 = cne_r(v464, splat(0u32 as u32));
						v466 = v465;
						v467 = and_r(v454, v466);
						v469 = lda_u32(add64(v444, splat64(356u64 as u64)), v467);
						v472 = and_r(v465, ceq_r(v469, splat(0u32 as u32)));
						v473 = bic_r(v454, v472);
						sta_u32(v462, v454, bsl_r(v473, splat(0u32 as u32), splat(1u32 as u32)));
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
		i43447799a4473866(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v19, a0, a1, a2, v72, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `sort_items`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i952ec26eb6b3f2c2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = i116016eac934e015(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i953080c4aecfd07f(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v31 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v11, a1, a2, false);
					v35 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v61 = (((v40 as u64)) as *const u32).read_unaligned();
				v62 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v61 as u32));
				v63 = fla(cx.fp as u64 + 25088, 104);
				v65 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v66 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v65 as u32));
				v67 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v69 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v71 = lda_u32(add64(v69, splat64(4u64 as u64)), v2);
				v72 = fla(cx.fp as u64 + 28416, 104);
				v73 = (l64(v66)[first(&v2)] as u64);
				v75 = eq64(v66, splat64(v73 as u64));
				v76 = bic_r(v2, v75);
				v77 = (l64(v22)[first(&v2)] as u64);
				v79 = eq64(v22, splat64(v77 as u64));
				v80 = bic_r(v2, v79);
				v81 = orr_r(v76, v80);
				v82 = any(&v81);
				if v82 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v66, v22, v71);
					v85 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v73, v77, v71);
					v89 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v94 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v96 = lda_u32(add64(v94, splat64(8u64 as u64)), v2);
			v98 = cne_r(v96, splat(0u32 as u32));
			v99 = bic_r(v2, v98);
			v100 = fla(cx.fp as u64 + 25188, 104);
			v101 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v102 = fla(cx.fp as u64 + 25176, 104);
			v103 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v105 = bsl_r(v99, mul_r(v101, v103), splat(0u32 as u32));
			v28 = v105;
			break 'b5;
		} else {
			v26 = icf5a769297031014(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

