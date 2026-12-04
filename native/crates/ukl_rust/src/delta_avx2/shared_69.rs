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
pub(super) unsafe fn i9364956a46c08db6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v45: u32;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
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
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v204: bool;
	let mut v281: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v213: u64;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v228: bool;
	let mut v316: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	v15 = k;
	v45 = 0u32;
	v59 = (l64(a3)[first(&v15)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v15, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 39936);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v15, v73);
		v75 = bic_r(v15, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				'b12: {
					v140 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
					v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v65, v140);
					v143 = lda_u32(add64(v88, splat64(12u64 as u64)), v136);
					v144 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v65, v143);
					v146 = lda_u32(add64(v88, splat64(8u64 as u64)), v136);
					v147 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v65, v146);
					v149 = lda_u32(add64(v94, splat64(8u64 as u64)), v136);
					v150 = add64(v147, splat64(324u64 as u64));
					v151 = lda_u32(v150, v136);
					v152 = lda_u32(v150, v136);
					v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v152, v107), splat(0u32 as u32))));
					v158 = ceq_r(v149, splat(0u32 as u32));
					v159 = and_r(v136, v158);
					v160 = bic_r(v136, v158);
					v161 = any(&v159);
					if v161 {
						v165 = lda_u32(add64(v141, splat64(500u64 as u64)), v159);
						v166 = bsl_r(v159, { let w0 = words1(v107); let w1 = words1(v165); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v168 = lda_u32(add64(v141, splat64(504u64 as u64)), v159);
						v173 = lda_u32(add64(v141, cat_w(add_r(v168, mul_r(splat(4u32 as u32), v166)), R([vdupq_n_u32(0); 1]))), v159);
						v175 = bsl_r(v159, bsl_r(v159, { let w0 = words1(v107); let w1 = words1(v165); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(0u32 as u32));
						(v178, v179) = (v173, v175);
						break 'b12;
					} else {
						(v178, v179) = (splat(v45 as u32), splat(0u32 as u32));
						break 'b12;
					}
				}
				'b17: {
					v180 = any(&v160);
					if v180 {
						'b18: {
							v183 = ceq_r(v149, splat(1u32 as u32));
							v184 = and_r(v160, v183);
							v185 = bic_r(v160, v183);
							v186 = any(&v184);
							if v186 {
								v194 = lda_u32(add64(v141, splat64(516u64 as u64)), v184);
								v199 = lda_u32(add64(v141, cat_w(add_r(v194, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v184);
								v200 = bsl_r(v184, v199, v178);
								v203 = v200;
								break 'b18;
							} else {
								v203 = v178;
								break 'b18;
							}
						}
						v204 = any(&v185);
						if v204 {
							'b29: {
								v207 = ceq_r(v149, splat(2u32 as u32));
								v208 = and_r(v185, v207);
								v209 = bic_r(v185, v207);
								v210 = any(&v208);
								if v210 {
									v213 = (l64(v141)[first(&v208)] as u64);
									v214 = (l64(v144)[first(&v208)] as u64);
									v215 = i85cff4f838442132(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v208, v213, v214);
									v216 = add_r(splat(v215 as u32), v107);
									v218 = lda_u32(add64(v141, splat64(524u64 as u64)), v208);
									v223 = lda_u32(add64(v141, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v216)), R([vdupq_n_u32(0); 1]))), v208);
									v224 = bsl_r(v208, v223, v203);
									v227 = v224;
									break 'b29;
								} else {
									v227 = v203;
									break 'b29;
								}
							}
							v228 = any(&v209);
							if v228 {
								'b38: {
									v231 = lda_u32(add64(v141, splat64(528u64 as u64)), v209);
									v232 = bsl_r(v209, { let w0 = words1(v107); let w1 = words1(v231); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v234 = lda_u32(add64(v141, splat64(532u64 as u64)), v209);
									v239 = lda_u32(add64(v141, cat_w(add_r(v234, mul_r(splat(4u32 as u32), v232)), R([vdupq_n_u32(0); 1]))), v209);
									v240 = bsl_r(v209, v239, v227);
									v242 = lda_u32(add64(v144, splat64(352u64 as u64)), v209);
									v244 = cne_r(v242, splat(0u32 as u32));
									v245 = and_r(v209, v244);
									v246 = bic_r(v209, v244);
									v247 = any(&v245);
									if v247 {
										v251 = lda_u32(add64(v88, splat64(20u64 as u64)), v245);
										v252 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v245, v65, v251);
										v258 = lda_u32(add64(v252, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v245, { let w0 = words1(v107); let w1 = words1(v231); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])))), R([vdupq_n_u32(0); 1]))), v245);
										v261 = v258;
										break 'b38;
									} else {
										v261 = splat(v45 as u32);
										break 'b38;
									}
								}
								'b41: {
									v262 = any(&v246);
									if v262 {
										v265 = bsl_r(v246, bsl_r(v246, { let w0 = words1(v107); let w1 = words1(v231); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v261);
										v268 = v265;
										break 'b41;
									} else {
										v268 = v261;
										break 'b41;
									}
								}
								v269 = bsl_r(v209, v268, v179);
								v276 = lda_u32(add64(v144, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v269), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v209);
								v277 = bsl_r(v209, v276, splat(0u32 as u32));
								(v189, v190, v191) = (v240, v269, v277);
								break 'b17;
							} else {
								(v189, v190, v191) = (v227, v179, splat(0u32 as u32));
								break 'b17;
							}
						} else {
							(v189, v190, v191) = (v203, v179, splat(0u32 as u32));
							break 'b17;
						}
					} else {
						(v189, v190, v191) = (v178, v179, splat(0u32 as u32));
						break 'b17;
					}
				}
				(v279, v280) = (v136, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v281 = any(&v279);
						if v281 {
							v301 = clt_r(v280, v151);
							v302 = and_r(v279, v301);
							v303 = any(&v302);
							if v303 {
								sta_u32(add64(v147, cat_w(add_r(v156, mul_r(splat(4u32 as u32), v280)), R([vdupq_n_u32(0); 1]))), v302, splat(0u32 as u32));
								v311 = bic_r(v302, v135);
								v312 = any(&v311);
								if v312 {
									v316 = bsl_r(v311, add_r(v280, splat(1u32 as u32)), v280);
									(v279, v280) = (v311, v316);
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
					sta_u32(add64(v147, cat_w(add_r(v156, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v136, v189);
					sta_u32(add64(v147, cat_w(add_r(v156, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v136, v190);
					sta_u32(add64(v147, cat_w(add_r(v156, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v136, splat(1u32 as u32));
					v296 = cgt_r(v151, splat(4u32 as u32));
					v297 = and_r(v136, v296);
					v298 = any(&v297);
					if v298 {
						sta_u32(add64(v147, cat_w(add_r(v156, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v297, v191);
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
		i4d95dfcb6a6c1037(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v15, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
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

/// `probe_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93c5f9fc8bd39113(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v13: i32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	'b4: {
		v3 = k;
		v9 = 0u64;
		v13 = 0i32;
		v14 = (l64(a0)[first(&v3)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27, v28, v29) = (v3, a1, splat(v13 as u32), splat64(v9 as u64), splat64(0u64 as u64));
			'l3: loop {
				v30 = any(&v25);
				if v30 {
					v33 = cne_r(v26, splat(4294967295u32 as u32));
					v34 = and_r(v25, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = fla(cx.fp as u64 + 6912, 80);
							v39 = fla(cx.fp as u64 + 9472, 80);
							v40 = (l64(a0)[first(&v34)] as u64);
							v42 = eq64(a0, splat64(v40 as u64));
							v43 = bic_r(v34, v42);
							v44 = any(&v43);
							if v44 {
								ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v34, a0, v26);
								v48 = fla(cx.fp as u64 + 22016, 80);
								cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v34, 80);
								break 'b11;
							} else {
								i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v34, v40, v26);
								v52 = fla(cx.fp as u64 + 22016, 80);
								cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v34, 80);
								break 'b11;
							}
						}
						'b14: {
							cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v34, 80);
							v57 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
							v58 = fla(cx.fp as u64 + 6976, 80);
							v59 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v60 = v59;
							v61 = and_r(v34, v60);
							v62 = bic_r(v34, v60);
							v63 = cgt_r(a3, splat(0u32 as u32));
							v64 = v63;
							v65 = and_r(v61, v64);
							v66 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
							v71 = lda_u64(add64(v66, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v57)), R([vdupq_n_u32(0); 1]))), v65);
							v75 = bsl_r(v61, and_r(and_r(v63, ne64(v71, splat64(0u64 as u64))), splat(1)), v27);
							v76 = any(&v62);
							if v76 {
								v78 = ia774df52bffa46cf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v62, v38, a2, a3);
								v80 = bsl_r(v62, and_r(v78, splat(1)), v75);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v75;
								break 'b14;
							}
						}
						v85 = cne_r(v83, R([vdupq_n_u32(0); 1]));
						v86 = and_r(v34, v85);
						v87 = bic_r(v34, v85);
						v88 = bsl_w(v86, splat64(1u64 as u64), v28);
						v89 = fla(cx.fp as u64 + 6960, 80);
						v90 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 80);
						v91 = fla(cx.fp as u64 + 6956, 80);
						v92 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 80);
						v95 = bsl_w(v87, cat_w(sub_r(v90, v92), R([vdupq_n_u32(0); 1])), v88);
						v97 = bsl_w(v34, add64(v29, v95), v29);
						v98 = fla(cx.fp as u64 + 6964, 80);
						v99 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
						v100 = bsl_r(v34, v99, v26);
						(v25, v26, v27, v28, v29) = (v34, v100, v83, v95, v97);
						continue 'l3;
					} else {
						v23 = v29;
						break 'b4;
					}
				} else {
					v23 = v29;
					break 'b4;
				}
			}
		} else {
			v21 = i7a5621e91ff21dfd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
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

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9404bc44c2bf2504(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 368);
	v8 = fla(cx.fp as u64 + 18688, 368);
	ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v10 = fla(cx.fp as u64 + 60416, 368);
	cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v0, 368);
	v13 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v0, 368);
	return ;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i940e5e43dac845a3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v21 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v30 = a0.wrapping_add(248u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		if ((v21 > 1u32)) {
			v36 = v21;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		v37 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v39 = fla(cx.fp as u64 + 12544, 32);
		v40 = add_r(splat(v23 as u32), v37);
		v41 = fla(cx.fp as u64 + 13568, 32);
		i6f12e02ba72ec633(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v30, v40, 0u32, 0u32);
		v43 = fla(cx.fp as u64 + 22528, 32);
		cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 22528), iota(0), 32), &v1, 32);
		cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v1, 32);
		v46 = mul_r(splat(4u32 as u32), v37);
		v49 = add_r(splat(v25 as u32), mul_r(v46, splat(v27.wrapping_add(1u32) as u32)));
		v52 = add_r(splat(v29 as u32), mul_r(mul_r(splat(8u32 as u32), v37), splat(v27 as u32)));
		v54 = ceq_r(v38, splat(0u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = fla(cx.fp as u64 + 17408, 104);
			cpy(at((cx.fp as u64 + 17408), iota(0), 104), [(v30 as u64); 8], &v55, 104);
			v60 = fla(cx.fp as u64 + 17448, 104);
			v61 = ld_u32(((cx.fp as u64 + 17448)) as *const u8, iota(0), 104);
			v62 = fla(cx.fp as u64 + 17504, 104);
			v63 = ld_u32(((cx.fp as u64 + 17504)) as *const u8, iota(0), 104);
			v70 = add_r(add_r(v61, mul_r(add_r(mul_r(add_r(mul_r(v40, v63), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
			v73 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v55, v70), 1);
			v75 = add_r(v49, mul_r(splat(4u32 as u32), v73));
			{ let i = words1(v75); stj_u32(v55, splat(v27 as u32), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v81 = mul_r(v38, splat(128u32 as u32));
	v82 = add_r(v81, splat(128u32 as u32));
	v84 = clt_r(splat(v27 as u32), v82);
	v85 = bic_r(v1, v84);
	v86 = bsl_r(v85, v82, splat(v27 as u32));
	v88 = cge_r(v81, v86);
	v89 = and_r(v1, v88);
	v90 = bic_r(v1, v89);
	v91 = any(&v90);
	if v91 {
		'b11: {
			v93 = fla(cx.fp as u64 + 17408, 104);
			cpy(at((cx.fp as u64 + 17408), iota(0), 104), [(v30 as u64); 8], &v90, 104);
			v95 = fla(cx.fp as u64 + 17444, 104);
			v96 = ld_u32(((cx.fp as u64 + 17444)) as *const u8, iota(0), 104);
			v97 = fla(cx.fp as u64 + 17496, 104);
			v98 = ld_u32(((cx.fp as u64 + 17496)) as *const u8, iota(0), 104);
			v105 = add_r(add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(v40, v98), v38), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32));
			v108 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v90, v105), 1);
			v110 = cgt_r(v81, splat(0u32 as u32));
			v111 = and_r(v90, v110);
			v112 = bic_r(v90, v110);
			v113 = any(&v111);
			if v113 {
				v117 = i1a7f3c473eb17db6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v111, splat64(a0 as u64), v39, sub_r(v81, splat(1u32 as u32)));
				v120 = v117;
				break 'b11;
			} else {
				v120 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v121 = bsl_w(v112, splat64((0i64 as i64) as u64), v120);
		(v123, v124, v125, v126) = (v90, v81, v121, v108);
		'l12: loop {
			v127 = any(&v123);
			if v127 {
				v130 = clt_r(v124, v86);
				v131 = and_r(v123, v130);
				v132 = any(&v131);
				if v132 {
					'b19: {
						v135 = i1a7f3c473eb17db6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v131, splat64(a0 as u64), v39, v124);
						v136 = ceq_r(v124, splat(0u32 as u32));
						v139 = orr_r(v136, ne64(v135, v125));
						v140 = and_r(v131, v139);
						v141 = any(&v140);
						if v141 {
							v145 = add_r(v49, mul_r(splat(4u32 as u32), v126));
							{ let i = words1(v145); stj_u32(v140, v124, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v150 = add_r(v52, mul_r(splat(8u32 as u32), v126));
							{ let i = words1(v150); stj_u64(v140, v135, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v155 = bsl_r(v140, add_r(v126, splat(1u32 as u32)), v126);
							v158 = v155;
							break 'b19;
						} else {
							v158 = v126;
							break 'b19;
						}
					}
					v159 = bsl_w(v131, v135, v125);
					v160 = bic_r(v131, v89);
					v161 = any(&v160);
					if v161 {
						v164 = bsl_r(v160, add_r(v124, splat(1u32 as u32)), v124);
						(v123, v124, v125, v126) = (v160, v164, v159, v158);
						continue 'l12;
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
}

/// `ch_is_test`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i943f3b50583a35f8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v58: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v124: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v167: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v176: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v185: R<1>;
	let mut v192: R<1>;
	'b4: {
		v4 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v26 = (l64(a0)[first(&v4)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = (l64(a1)[first(&v4)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add64(a0, splat64(180u64 as u64));
			v38 = lda_u32(v37, v4);
			v39 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v4, a0, v38, a6, splat(2u32 as u32));
			v40 = lda_u32(v37, v4);
			v41 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v4, a0, v40, a6, splat(3u32 as u32));
			v42 = lda_u32(v37, v4);
			v43 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, v42, a6, splat(4u32 as u32));
			v44 = lda_u32(v37, v4);
			v45 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, v44, a6, splat(5u32 as u32));
			v46 = ie70246df11898074(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a4, a5, v39, v41);
			(v52, v53, v54, v55, v56, v57) = (v4, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v15, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v58 = any(&v52);
					if v58 {
						v68 = clt_r(v53, v46);
						v69 = and_r(v52, v68);
						v70 = any(&v69);
						if v70 {
							'b16: {
								v73 = iff7d81e9e793d626(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v69, a0, a4, a5, v39, v41, v53);
								v75 = ceq_r(v73, splat(4294967295u32 as u32));
								v76 = and_r(v69, v75);
								v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v54);
								v78 = orr_r(v55, v76);
								v79 = bic_r(v69, v78);
								v80 = any(&v79);
								if v80 {
									v83 = cat_w(v73, R([vdupq_n_u32(0); 1]));
									v84 = fla(cx.fp as u64 + 11520, 8);
									v85 = ic99e8c3df0729918(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v79, a0, a4, v83, v84);
									v87 = ceq_r(v85, splat(0u32 as u32));
									v88 = and_r(v79, v87);
									v89 = bsl_r(v88, splat(if false { u32::MAX } else { 0 }), v77);
									v90 = orr_r(v78, v88);
									v91 = bic_r(v79, v90);
									v92 = any(&v91);
									if v92 {
										'b25: {
											v102 = ceq_r(v85, splat(1u32 as u32));
											v103 = v102;
											v104 = and_r(v91, v103);
											v105 = any(&v104);
											if v105 {
												v108 = ld64n((cx.fp as u64 + 11520) as u64);
												v109 = i745ae8cff6b64abc(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v104, a1, a2, a3, v108);
												v111 = bsl_r(v104, ceq_r(v109, splat(4294967295u32 as u32)), v102);
												v114 = v111;
												break 'b25;
											} else {
												v114 = v102;
												break 'b25;
											}
										}
										v115 = v114;
										v116 = and_r(v91, v115);
										v117 = bsl_r(v116, splat(if true { u32::MAX } else { 0 }), v56);
										v119 = ceq_r(v85, splat(6u32 as u32));
										v120 = and_r(v91, v119);
										v121 = bsl_r(v120, splat(if true { u32::MAX } else { 0 }), v57);
										(v95, v96, v97, v98) = (v90, v89, v117, v121);
										break 'b16;
									} else {
										(v95, v96, v97, v98) = (v90, v89, v56, v57);
										break 'b16;
									}
								} else {
									(v95, v96, v97, v98) = (v78, v77, v56, v57);
									break 'b16;
								}
							}
							v99 = bic_r(v69, v95);
							v100 = any(&v99);
							if v100 {
								v124 = bsl_r(v99, add_r(v53, splat(1u32 as u32)), v53);
								(v52, v53, v54, v55, v56, v57) = (v99, v124, v96, v95, v97, v98);
								continue 'l3;
							} else {
								(v60, v61, v62, v63) = (v95, v97, v96, v98);
								break 'b9;
							}
						} else {
							(v60, v61, v62, v63) = (v55, v56, v54, v57);
							break 'b9;
						}
					} else {
						(v60, v61, v62, v63) = (v55, v56, v54, v57);
						break 'b9;
					}
				}
				v64 = bic_r(v4, v60);
				v65 = any(&v64);
				if v65 {
					v127 = v61;
					v128 = and_r(v64, v127);
					v129 = bsl_r(v128, splat(if false { u32::MAX } else { 0 }), v62);
					v130 = orr_r(v60, v128);
					v131 = bic_r(v64, v130);
					v132 = any(&v131);
					if v132 {
						v136 = lda_u32(add64(a1, splat64(424u64 as u64)), v131);
						v139 = eq64(v43, cat_w(v136, R([vdupq_n_u32(0); 1])));
						v140 = and_r(v131, v139);
						v142 = bsl_r(v140, ceq_r(v63, R([vdupq_n_u32(0); 1])), v129);
						v143 = orr_r(v130, v140);
						v144 = bic_r(v131, v143);
						v145 = any(&v144);
						if v145 {
							'b30: {
								v149 = lda_u32(add64(a1, splat64(420u64 as u64)), v144);
								v151 = eq64(v43, cat_w(v149, R([vdupq_n_u32(0); 1])));
								v152 = v151;
								v153 = bic_r(v144, v152);
								v154 = any(&v153);
								if v154 {
									'b33: {
										v157 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
										v158 = and_r(v63, v157);
										v160 = and_r(v158, ceq_r(a8, R([vdupq_n_u32(0); 1])));
										v161 = v160;
										v162 = bic_r(v153, v161);
										v163 = any(&v162);
										if v163 {
											'b36: {
												v169 = v157;
												v170 = and_r(v162, v169);
												v171 = any(&v170);
												if v171 {
													'b37: {
														v178 = eq64(v45, a9);
														v179 = v178;
														v180 = bic_r(v170, v179);
														v181 = any(&v180);
														if v181 {
															v187 = i4f508ce529c5b288(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v180, a0, v45);
															v188 = bsl_r(v180, v187, v178);
															v191 = v188;
															break 'b37;
														} else {
															v191 = v178;
															break 'b37;
														}
													}
													v192 = bsl_r(v170, v191, v157);
													v184 = v192;
													break 'b36;
												} else {
													v184 = v157;
													break 'b36;
												}
											}
											v185 = bsl_r(v162, v184, v160);
											v174 = v185;
											break 'b33;
										} else {
											v174 = v160;
											break 'b33;
										}
									}
									v176 = bsl_r(v153, ceq_r(v174, R([vdupq_n_u32(0); 1])), v151);
									v166 = v176;
									break 'b30;
								} else {
									v166 = v151;
									break 'b30;
								}
							}
							v167 = bsl_r(v144, v166, v142);
							v50 = v167;
							break 'b4;
						} else {
							v50 = v142;
							break 'b4;
						}
					} else {
						v50 = v129;
						break 'b4;
					}
				} else {
					v50 = v62;
					break 'b4;
				}
			}
		} else {
			v48 = i34f4bda37229e8b9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, v30, a2, a3, a4, a5, a6, a7, a8, a9);
			v50 = v48;
			break 'b4;
		}
	}
	return v50;
}

/// `merge_encsum`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94aaf8400d0ae15a(cx: Cx) {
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
	iabaafb98daf51da6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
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

/// `phase_gone`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c4e084f25ece3d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v2: R<1>;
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
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	v2 = k;
	v15 = (l64(a0)[first(&v2)] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v2, v17);
	v19 = (l64(a1)[first(&v2)] as u64);
	v21 = eq64(a1, splat64(v19 as u64));
	v22 = bic_r(v2, v21);
	v23 = orr_r(v18, v22);
	v24 = (l64(a2)[first(&v2)] as u64);
	v26 = eq64(a2, splat64(v24 as u64));
	v27 = bic_r(v2, v26);
	v28 = orr_r(v23, v27);
	v29 = any(&v28);
	if v29 {
		'b5: {
			v31 = lda_u64(a1, v2);
			v32 = lda_u64(a1, v2);
			v34 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
			v36 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
			v38 = lda_u32(add64(v32, splat64(28u64 as u64)), v2);
			v40 = cne_r(v38, splat(0u32 as u32));
			v41 = bic_r(v2, v40);
			v42 = bsl_r(v41, v34, v36);
			v47 = lda_u32(add64(v31, cat_w(add_r(v42, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
			v48 = fla(cx.fp as u64 + 9728, 24);
			v49 = lda_u64(a1, v2);
			v51 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
			v52 = mul_r(splat(4u32 as u32), v47);
			v56 = lda_u32(add64(v49, cat_w(add_r(v51, v52), R([vdupq_n_u32(0); 1]))), v2);
			v57 = fla(cx.fp as u64 + 10496, 24);
			v58 = any(&v22);
			if v58 {
				ifafab74a93c61f81(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, a1, v56);
				v63 = fla(cx.fp as u64 + 15360, 24);
				cpy(at((cx.fp as u64 + 10496), iota(0), 24), at((cx.fp as u64 + 15360), iota(0), 24), &v2, 24);
				break 'b5;
			} else {
				ic98096a45308656e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v19, v56);
				v67 = fla(cx.fp as u64 + 15360, 24);
				cpy(at((cx.fp as u64 + 10496), iota(0), 24), at((cx.fp as u64 + 15360), iota(0), 24), &v2, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 9728), iota(0), 24), at((cx.fp as u64 + 10496), iota(0), 24), &v2, 24);
		v71 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
		v72 = sub_r(a3, v71);
		v73 = fla(cx.fp as u64 + 9744, 24);
		v74 = ld_u32(((cx.fp as u64 + 9744)) as *const u8, iota(0), 24);
		v76 = cge_r(v72, v74);
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v77);
		v79 = any(&v78);
		if v79 {
			v81 = add64(a2, splat64(352u64 as u64));
			v82 = lda_u64(v81, v78);
			v83 = lo::<1, 2>(v82);
			v84 = fla(cx.fp as u64 + 9748, 24);
			v85 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
			v86 = add_r(v85, v72);
			v87 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
			v88 = i554658ea4bab4a98(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v78, a0, a1, v87);
			v89 = add_r(v83, splat(40u32 as u32));
			v91 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a2, v89, v86, 0u32, v88);
			v92 = lda_u64(v81, v78);
			v93 = lo::<1, 2>(v92);
			v94 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
			v95 = add_r(v94, v72);
			v96 = lda_u64(a1, v78);
			v98 = lda_u32(add64(a1, splat64(44u64 as u64)), v78);
			v102 = lda_u32(add64(v96, cat_w(add_r(v98, v52), R([vdupq_n_u32(0); 1]))), v78);
			v103 = add_r(v93, splat(40u32 as u32));
			v105 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a2, v103, v95, 1u32, cat_w(v102, R([vdupq_n_u32(0); 1])));
			return ;
		} else {
			return ;
		}
	} else {
		i27b8b11cf8fca169(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, v24, a3);
		return ;
	}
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

/// `k0_args`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i953773f9f1c7a0f4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v48: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: i64;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b4: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v17 = (l64(a0)[first(&v0)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = (l64(a1)[first(&v0)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v0)] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(8u64 as u64));
			v34 = lda_u64(v33, v0);
			v35 = add64(a0, splat64(32u64 as u64));
			v36 = lda_u64(v33, v0);
			v37 = if3649891c73247cb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
			(v43, v44, v45, v46, v47) = (v0, v37, v7, splat((0i64 as i32) as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v48 = any(&v43);
					if v48 {
						v56 = cne_r(v44, splat(4294967295u32 as u32));
						v57 = and_r(v43, v56);
						v58 = any(&v57);
						if v58 {
							'b12: {
								v61 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
								v63 = ceq_r(v61, R([vdupq_n_u32(0); 1]));
								v64 = and_r(v57, v63);
								v65 = bic_r(v57, v64);
								v66 = bic_r(v65, v45);
								v67 = any(&v66);
								if v67 {
									v71 = lda_u64(add64(a0, splat64(168u64 as u64)), v66);
									v72 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v73 = sx64(a3);
									v74 = ((-1i64 as i32) as i64);
									v76 = bsl_r(v66, add_r(v46, splat((1i64 as i32) as u32)), v46);
									v77 = sx64(v46);
									i591514659f4efd00(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, splat64(v74 as u64), v77, cat_w(v44, R([vdupq_n_u32(0); 1])));
									v80 = i1356f5654020b509(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
									v82 = cne_r(v80, splat(4294967295u32 as u32));
									v83 = and_r(v66, v82);
									v84 = bsl_r(v83, v80, v47);
									v85 = orr_r(v45, v83);
									(v88, v89, v90) = (v85, v76, v84);
									break 'b12;
								} else {
									(v88, v89, v90) = (v45, v46, v47);
									break 'b12;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = any(&v91);
							if v92 {
								v94 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
								v95 = bsl_r(v91, v94, v44);
								(v43, v44, v45, v46, v47) = (v91, v95, v88, v89, v90);
								continue 'l3;
							} else {
								(v50, v51) = (v88, v90);
								break 'b9;
							}
						} else {
							(v50, v51) = (v45, v47);
							break 'b9;
						}
					} else {
						(v50, v51) = (v45, v47);
						break 'b9;
					}
				}
				v52 = bic_r(v0, v50);
				v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
				v41 = v53;
				break 'b4;
			}
		} else {
			v39 = i9ee1b784e47de83d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9563a910f4643b70(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v41: u32;
	'b3: {
		v4 = k;
		v12 = (l64(a0)[first(&v4)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a3)[first(&v4)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v24 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v25 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v24 as u32));
			v26 = (((a2 as u64)) as *const u64).read_unaligned();
			v28 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, splat(((v26 as u32)) as u32));
			v30 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v31 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v30 as u32));
			v33 = lda_u64(add64(v28, splat64(328u64 as u64)), v4);
			v39 = lda_u32(add64(v25, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), (lo::<1, 2>(v33)))), R([vdupq_n_u32(0); 1]))), v4);
			v43 = v39;
			break 'b3;
		} else {
			v41 = ia7492ef98b4f1ef4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, a1, a2, v16, a4, a5);
			v43 = splat(v41 as u32);
			break 'b3;
		}
	}
	return v43;
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i959d8ff7087ccc2f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: u64;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 40960);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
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
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla(cx.fp as u64 + 19968, 48);
				v114 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v53, v114);
				v117 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v118 = (((v70 as u64)) as *const u32).read_unaligned();
				v119 = fla(cx.fp as u64 + 21504, 48);
				v121 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v122 = bic_r(v100, v121);
				v123 = any(&v122);
				if v123 {
					i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v67, splat64(v115 as u64), splat64(0u64 as u64), 2u32, v117, v118);
					v127 = fla(cx.fp as u64 + 27136, 48);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), at((cx.fp as u64 + 27136), iota(0), 48), &v100, 48);
					break 'b13;
				} else {
					ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v67, v115, 0u64, 2u32, v117, v118);
					v131 = (cx.fp as u64 + 27136);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v131 as u64); 8], &v100, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 21504), iota(0), 48), &v100, 48);
			v135 = i59a2e3defab41db6(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v112, v81);
			v137 = ceq_r(v135, R([vdupq_n_u32(0); 1]));
			v138 = and_r(v100, v137);
			v139 = orr_r(v99, v138);
			v140 = bic_r(v100, v139);
			v141 = any(&v140);
			if v141 {
				v144 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v140, v53, v144);
				v147 = { let b = bits(&v140); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v149 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v147));
				{ let i = words1(v149); stj_u32(v140, v81, |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95d61f205409f8bd(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95f82f133573bfee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 53760);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, v58);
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
				v111 = fla(cx.fp as u64 + 19968, 168);
				v112 = fla(cx.fp as u64 + 25344, 168);
				ib2247c9e0fb94725(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v66, v69);
				v114 = fla(cx.fp as u64 + 49664, 168);
				cpy(at((cx.fp as u64 + 25344), iota(0), 168), at((cx.fp as u64 + 49664), iota(0), 168), &v99, 168);
				cpy(at((cx.fp as u64 + 19968), iota(0), 168), at((cx.fp as u64 + 25344), iota(0), 168), &v99, 168);
				v117 = fla(cx.fp as u64 + 30720, 16);
				v119 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 37120, 16);
				zro(at((cx.fp as u64 + 37120), iota(0), 16), &v99, 16);
				{ let i = words1(iota(0)); stj_u64(v99, splat64(v120 as u64), |j| (((cx.fp as u64 + 37120)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 37128, 16);
				v126 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v99, splat(v126 as u32), |j| (((cx.fp as u64 + 37128)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v128 = fla(cx.fp as u64 + 37888, 16);
				cpy(at((cx.fp as u64 + 37888), iota(0), 16), at((cx.fp as u64 + 37120), iota(0), 16), &v99, 16);
				v130 = fla(cx.fp as u64 + 31232, 16);
				cpy(at((cx.fp as u64 + 31232), iota(0), 16), at((cx.fp as u64 + 37888), iota(0), 16), &v99, 16);
				cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 31232), iota(0), 16), &v99, 16);
				v133 = fla(cx.fp as u64 + 31744, 56);
				v134 = fla(cx.fp as u64 + 33536, 56);
				v135 = (l64(v111)[first(&v99)] as u64);
				v137 = eq64(v111, splat64(v135 as u64));
				v138 = bic_r(v99, v137);
				v139 = any(&v138);
				if v139 {
					iebd74fa30b3f16fe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v111, v80);
					v143 = fla(cx.fp as u64 + 40448, 56);
					cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v99, 56);
					break 'b13;
				} else {
					i85d00446eb1fe8be(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v135, v80);
					v147 = fla(cx.fp as u64 + 40448, 56);
					cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v99, 56);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 31744), iota(0), 56), at((cx.fp as u64 + 33536), iota(0), 56), &v99, 56);
				v151 = fla(cx.fp as u64 + 31792, 56);
				v152 = cne_r(ld_u8(((cx.fp as u64 + 31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v153 = v152;
				v154 = and_r(v99, v153);
				v155 = any(&v154);
				if v155 {
					v157 = i41e825f9e9f13874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v154, v133);
					v158 = ie3061e4306f5c2a7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v154, v117, v133, v157);
					v159 = bsl_r(v154, v158, splat(0u32 as u32));
					v161 = ceq_r(v159, splat(4294967295u32 as u32));
					v162 = and_r(v154, v161);
					v163 = fla(cx.fp as u64 + 31793, 56);
					v164 = cne_r(ld_u8(((cx.fp as u64 + 31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v165 = v164;
					v166 = bic_r(v162, v165);
					v168 = bsl_r(v162, bsl_r(v166, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v159);
					v171 = v168;
					break 'b16;
				} else {
					v171 = splat(0u32 as u32);
					break 'b16;
				}
			}
			'b19: {
				v172 = fla(cx.fp as u64 + 31794, 56);
				v173 = cne_r(ld_u8(((cx.fp as u64 + 31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v174 = v173;
				v175 = and_r(v99, v174);
				v176 = any(&v175);
				if v176 {
					v178 = add64(v133, splat64(24u64 as u64));
					v179 = i41e825f9e9f13874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, v178);
					v180 = ie3061e4306f5c2a7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, v117, v178, v179);
					v181 = bsl_r(v175, v180, splat(0u32 as u32));
					v183 = ceq_r(v181, splat(4294967295u32 as u32));
					v184 = and_r(v175, v183);
					v185 = bsl_r(v184, splat(4294967295u32 as u32), v181);
					v188 = v185;
					break 'b19;
				} else {
					v188 = splat(0u32 as u32);
					break 'b19;
				}
			}
			v190 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v99, v52, v190);
			v193 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v80));
			v194 = cat_w(v193, R([vdupq_n_u32(0); 1]));
			{ let i = words1(v193); stj_u32(v99, v171, |j| ((0u64.wrapping_add((v191 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			{ let i = words1(v193); stj_u32(v99, v188, |j| ((0u64.wrapping_add(4u64).wrapping_add((v191 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `anti_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9603f5505e3a50e2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9622c84023629470(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	'b5: {
		v6 = k;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = (l64(a3)[first(&v6)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = fla(cx.fp as u64 + 7424, 216);
				v30 = fla(cx.fp as u64 + 14336, 216);
				v31 = any(&v21);
				if v31 {
					ia791e621683bb86e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a1, a2, false);
					v38 = fla(cx.fp as u64 + 60416, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v6, 216);
					break 'b6;
				} else {
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v18, a1, a2, false);
					v42 = fla(cx.fp as u64 + 60416, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v6, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v6, 216);
				v46 = fla(cx.fp as u64 + 21248, 64);
				v47 = a1.wrapping_add(4u64);
				v48 = (((v47 as u64)) as *const u32).read_unaligned();
				v49 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, splat(v48 as u32));
				v50 = fla(cx.fp as u64 + 7636, 216);
				v51 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v52 = fla(cx.fp as u64 + 23296, 64);
				v53 = (l64(v49)[first(&v6)] as u64);
				v55 = eq64(v49, splat64(v53 as u64));
				v56 = bic_r(v6, v55);
				v57 = any(&v56);
				if v57 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v49, v51);
					v60 = fla(cx.fp as u64 + 43520, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v6, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v53, v51);
					v64 = fla(cx.fp as u64 + 43520, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v6, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v6, 64);
			v68 = (((v47 as u64)) as *const u32).read_unaligned();
			v69 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, splat(v68 as u32));
			v70 = fla(cx.fp as u64 + 40448, 64);
			cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v6, 64);
			v72 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
			v74 = lda_u32(add64(v72, splat64(8u64 as u64)), v6);
			v76 = cne_r(v74, splat(0u32 as u32));
			v77 = and_r(v6, v76);
			v78 = bic_r(v6, v77);
			v79 = any(&v78);
			if v79 {
				'b14: {
					v81 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v78, 64);
					v83 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
					v85 = lda_u32(add64(v83, splat64(0u64 as u64)), v78);
					v86 = add64(v81, splat64(24u64 as u64));
					v87 = lda_u32(v86, v78);
					v89 = cge_r(v87, v85);
					v90 = and_r(v78, v89);
					v91 = bic_r(v78, v90);
					v92 = any(&v91);
					if v92 {
						v95 = mul_r(splat(16u32 as u32), v87);
						sta_u32(v86, v91, v95);
						v97 = add64(v81, splat64(28u64 as u64));
						v98 = lda_u32(v97, v91);
						sta_u32(v97, v91, eor_r(v98, splat(1u32 as u32)));
						v102 = bsl_r(v91, clt_r(v95, v85), splat(if false { u32::MAX } else { 0 }));
						v105 = v102;
						break 'b14;
					} else {
						v105 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v106 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					v107 = fla(cx.fp as u64 + 26112, 216);
					v108 = (l64(v29)[first(&v78)] as u64);
					v110 = eq64(v29, splat64(v108 as u64));
					v111 = bic_r(v78, v110);
					v112 = any(&v111);
					if v112 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v78, v29);
						v115 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v78, 216);
						break 'b17;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v78, v108);
						v119 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v78, 216);
						break 'b17;
					}
				}
				'b20: {
					v122 = ld_u32(((cx.fp as u64 + 26112)) as *const u8, iota(0), 216);
					v123 = fla(cx.fp as u64 + 33024, 216);
					if v112 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v78, v29);
						v126 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v78, 216);
						break 'b20;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v78, v108);
						v130 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v78, 216);
						break 'b20;
					}
				}
				'b23: {
					v134 = ld_u32(((cx.fp as u64 + 33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v135 = add_r(v122, v134);
					cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v78, 64);
					v137 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
					v139 = lda_u32(add64(v137, splat64(4u64 as u64)), v78);
					v140 = mul_r(v135, v139);
					v141 = add64(v106, splat64(32u64 as u64));
					v142 = lda_u32(v141, v78);
					v144 = cge_r(v142, v140);
					v145 = and_r(v78, v144);
					v146 = bic_r(v78, v145);
					v147 = any(&v146);
					if v147 {
						v149 = mul_r(splat(16u32 as u32), v142);
						sta_u32(v141, v146, v149);
						v151 = add64(v106, splat64(36u64 as u64));
						v152 = lda_u32(v151, v146);
						sta_u32(v151, v146, eor_r(v152, splat(1u32 as u32)));
						v156 = bsl_r(v146, clt_r(v149, v140), splat(if false { u32::MAX } else { 0 }));
						v159 = v156;
						break 'b23;
					} else {
						v159 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v161 = bsl_r(v78, orr_r(v105, v159), splat(if false { u32::MAX } else { 0 }));
				v35 = v161;
				break 'b5;
			} else {
				v35 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v33 = ic31a0f9b0c294288(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18, a1, a2, v22, a4, a5);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9672855fe034fb72(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = i56e52d501d8b9ef5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v34 = (((a0.wrapping_add(((v30.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v38 = bsl_r(v18, splat(if ((!((((v34 & 16777216u32)) != 0u32)))) { u32::MAX } else { 0 }), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

