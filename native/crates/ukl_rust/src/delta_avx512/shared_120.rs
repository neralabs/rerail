//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdcb2e8b4403c0a7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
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
	v18 = k;
	v63 = (l64(a3)[first(&v18)] as u64);
	v65 = eq64(a3, splat64(v63 as u64));
	v66 = bic_r(v18, v65);
	v67 = any(&v66);
	if v67 {
		v69 = (cx.fp as u64 + 7936);
		v70 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v72 = (cx.fp as u64 + 39424);
		{ let f = [(v72 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v70 as u64) as *mut u8, 176); }
		{ let f = [(v70 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v69 as u64) as *mut u8, 176); }
		v75 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, a27);
		v77 = ceq_r(v75, splat(4294967295u32 as u32));
		v78 = and_r(v18, v77);
		v79 = bic_r(v18, v78);
		v80 = any(&v79);
		if v80 {
			'b7: {
				v84 = (words1(v75)[first(&v79)] as u32);
				v85 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v79, a5, a3, v84);
				v87 = lda_u32(add64(a3, splat64(12u64 as u64)), v79);
				v92 = bsl_w(v79, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v75, v87), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v79);
				v98 = bsl_w(v79, add64(splat64(a2 as u64), cat_w(mul_r(v75, v94), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v104 = mul64(cat_w(mul_r(v75, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v106 = bsl_w(v79, add64(splat64(a4 as u64), v104), splat64(a4 as u64));
				v108 = bsl_w(v79, add64(splat64(a5 as u64), v104), splat64(a5 as u64));
				v111 = add_r(mul_r(sub_r(splat(a27 as u32), v85), splat(16u32 as u32)), a28);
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
					v145 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v144);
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
				v194 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v193);
				v196 = lda_u32(add64(v98, splat64(8u64 as u64)), v140);
				v198 = lda_u32(add64(v92, splat64(4u64 as u64)), v140);
				v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v198);
				v201 = lda_u32(add64(v92, splat64(20u64 as u64)), v140);
				v202 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v201);
				v203 = (l64(v194)[first(&v140)] as u64);
				v204 = (l64(v199)[first(&v140)] as u64);
				v205 = (l64(v145)[first(&v140)] as u64);
				v206 = (l64(v202)[first(&v140)] as u64);
				v207 = (words1(v196)[first(&v140)] as u32);
				v208 = i7270e103039ec035(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v203, v204, v205, v206, v207);
				v210 = lda_u32(add64(v194, splat64(496u64 as u64)), v140);
				v211 = add_r(splat(4u32 as u32), v210);
				v215 = cat_w(add_r(splat(384u32 as u32), mul_r(mul_r(splat(4u32 as u32), v211), splat(v208 as u32))), R([vdupq_n_u32(0); 1]));
				v216 = (l64(v108)[first(&v140)] as u64);
				v217 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v216, 2u32, v215);
				v219 = ceq_r(v217, R([vdupq_n_u32(0); 1]));
				v220 = and_r(v140, v219);
				v221 = orr_r(v139, v220);
				v222 = bic_r(v140, v221);
				v223 = any(&v222);
				if v223 {
					v268 = (l64(v108)[first(&v222)] as u64);
					v269 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v268, 4u32, 384u64);
					if ((!v269)) {
						return ;
					} else {
						if v223 {
							v276 = lda_u32(add64(v92, splat64(8u64 as u64)), v222);
							v277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v69, v276);
							v279 = lda_u32(add64(v92, splat64(16u64 as u64)), v222);
							v280 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v69, v279);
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
		i97dae970aa8c10a2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, a0, a1, a2, v63, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd6795293950928(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i1633e2646379264f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = i2202bf09c9b36511(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdde920894e17065(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i99ba1bb13c68c243(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i203b36e2834a7d44(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i203b36e2834a7d44(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, splat64(v28 as u64), a1);
			v31 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife18f8f5161dec47(cx: Cx) {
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
	i11d5951cc1b3c6fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ord_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife4045bdfe56a830(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v76: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v105: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v80: R<1>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a4.wrapping_mul(16u32);
			v20 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v18 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v18 as u32));
			v22 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
			v24 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
			v27 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
			v29 = add_r(v20, sub_r(a5, v22));
			v32 = clt_r(sub_r(splat(a3 as u32), v20), splat(v18 as u32));
			v33 = bic_r(v0, v32);
			v35 = bsl_r(v33, add_r(v20, splat(v18 as u32)), splat(a3 as u32));
			(v41, v42, v43, v44) = (v0, v20, splat(v8 as u32), v29);
			'l3: loop {
				v45 = any(&v41);
				if v45 {
					v48 = clt_r(v42, v35);
					v49 = and_r(v41, v48);
					v50 = any(&v49);
					if v50 {
						'b12: {
							v54 = ceq_r(v42, v22);
							v55 = and_r(v49, v54);
							v56 = bic_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v62 = clt_r(sub_r(v35, v42), splat(a4 as u32));
								v63 = and_r(v56, v62);
								v64 = bic_r(v56, v62);
								v65 = bsl_r(v63, v35, v43);
								v67 = bsl_r(v64, add_r(v42, splat(a4 as u32)), v65);
								(v73, v74, v75) = (v56, v42, v67);
								'l11: loop {
									'b19: {
										v76 = any(&v73);
										if v76 {
											v83 = clt_r(v74, v75);
											v84 = and_r(v73, v83);
											v85 = any(&v84);
											if v85 {
												v89 = R(core::array::from_fn(|r| vshlq_u32(add_r(v74, v75).0[r], vdupq_n_s32(-1))));
												v91 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v89));
												v94 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v84, v91), 1);
												v95 = i291c699f5fb01fb6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v84, a0, v94, v27);
												v96 = v95;
												v97 = and_r(v84, v96);
												v98 = bic_r(v84, v96);
												v100 = bsl_r(v97, add_r(v89, splat(1u32 as u32)), v74);
												v101 = bsl_r(v98, v89, v75);
												(v73, v74, v75) = (v84, v100, v101);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v80 = bsl_r(v56, add_r(v44, sub_r(v74, v42)), v44);
									(v70, v71) = (v67, v80);
									break 'b12;
								}
							} else {
								(v70, v71) = (v43, v44);
								break 'b12;
							}
						}
						if v50 {
							v105 = bsl_r(v49, add_r(v42, splat(a4 as u32)), v42);
							(v41, v42, v43, v44) = (v49, v105, v70, v71);
							continue 'l3;
						} else {
							v39 = v71;
							break 'b4;
						}
					} else {
						v39 = v44;
						break 'b4;
					}
				} else {
					v39 = v44;
					break 'b4;
				}
			}
		} else {
			v37 = id985b7d19e7841de(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4, a5);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife79387ed113f9a1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v19); stj_u8(v2, splat(((v20 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return v21;
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife947736905240f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v140, 176);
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
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i55c4413a2f1a9156(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `one_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifebc1593fd969915(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v85: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v79: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v121: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v114: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v212: bool;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v214: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = false;
		v19 = (l64(a0)[first(&v3)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = (l64(a1)[first(&v3)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v3);
			v33 = lda_u32(add64(v31, splat64(0u64 as u64)), v3);
			v34 = sub_r(v33, splat(1u32 as u32));
			v35 = lda_u64(a1, v3);
			v36 = add64(a1, splat64(36u64 as u64));
			v37 = lda_u32(v36, v3);
			v42 = lda_u32(add64(v35, cat_w(add_r(v37, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
			v43 = add_r(a2, splat(1u32 as u32));
			v44 = lda_u64(v30, v3);
			v45 = i2015d8fddc062cf6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v44, v34);
			(v51, v52) = (v3, a2);
			'l3: loop {
				'b9: {
					v53 = any(&v51);
					if v53 {
						'b10: {
							v55 = cgt_r(v52, splat(0u32 as u32));
							v56 = v55;
							v57 = and_r(v51, v56);
							v58 = any(&v57);
							if v58 {
								v61 = lda_u64(a1, v57);
								v62 = lda_u32(v36, v57);
								v68 = lda_u32(add64(v61, cat_w(add_r(v62, mul_r(splat(4u32 as u32), sub_r(v52, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v57);
								v69 = i12f784f5a8416c8b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v57, a0, v45, v34, v68, v42);
								v70 = bsl_r(v57, v69, v55);
								v73 = v70;
								break 'b10;
							} else {
								v73 = v55;
								break 'b10;
							}
						}
						v74 = v73;
						v75 = and_r(v51, v74);
						v76 = any(&v75);
						if v76 {
							v79 = bsl_r(v75, sub_r(v52, splat(1u32 as u32)), v52);
							(v51, v52) = (v75, v79);
							continue 'l3;
						} else {
							(v82, v83, v84) = (v3, v43, splat(v10 as u32));
							break 'b9;
						}
					} else {
						(v82, v83, v84) = (v3, v43, splat(v10 as u32));
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v85 = any(&v82);
						if v85 {
							'b18: {
								v87 = lda_u64(a1, v82);
								v89 = lda_u32(add64(v87, splat64(0u64 as u64)), v82);
								v90 = bsl_r(v82, v89, v84);
								v91 = clt_r(v83, v90);
								v92 = v91;
								v93 = and_r(v82, v92);
								v94 = any(&v93);
								if v94 {
									v97 = lda_u64(a1, v93);
									v98 = lda_u32(v36, v93);
									v103 = lda_u32(add64(v97, cat_w(add_r(v98, mul_r(splat(4u32 as u32), v83)), R([vdupq_n_u32(0); 1]))), v93);
									v104 = i12f784f5a8416c8b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v93, a0, v45, v34, v103, v42);
									v105 = bsl_r(v93, v104, v91);
									v108 = v105;
									break 'b18;
								} else {
									v108 = v91;
									break 'b18;
								}
							}
							v109 = v108;
							v110 = and_r(v82, v109);
							v111 = any(&v110);
							if v111 {
								v114 = bsl_r(v110, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84) = (v110, v114, v90);
								continue 'l9;
							} else {
								(v117, v118, v119, v120) = (v3, v52, splat(if v15 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v117, v118, v119, v120) = (v3, v52, splat(if v15 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v121 = any(&v117);
							if v121 {
								v129 = clt_r(v118, v83);
								v130 = and_r(v117, v129);
								v131 = any(&v130);
								if v131 {
									v134 = cne_r(v118, a2);
									v135 = v134;
									v136 = and_r(v130, v135);
									v137 = lda_u64(a1, v136);
									v139 = lda_u32(add64(a1, splat64(40u64 as u64)), v136);
									v144 = lda_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v118)), R([vdupq_n_u32(0); 1]))), v136);
									v147 = and_r(v134, ceq_r(v144, splat(1u32 as u32)));
									v148 = and_r(v130, v147);
									v149 = bsl_r(v148, splat(if false { u32::MAX } else { 0 }), v119);
									v150 = orr_r(v120, v148);
									v151 = bic_r(v130, v150);
									v152 = any(&v151);
									if v152 {
										v156 = bsl_r(v151, add_r(v118, splat(1u32 as u32)), v118);
										(v117, v118, v119, v120) = (v151, v156, v149, v150);
										continue 'l17;
									} else {
										(v123, v124) = (v150, v149);
										break 'b25;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b25;
								}
							} else {
								(v123, v124) = (v120, v119);
								break 'b25;
							}
						}
						v125 = bic_r(v3, v123);
						v126 = any(&v125);
						if v126 {
							'b32: {
								v159 = fla(cx.fp as u64 + 10496, 368);
								v160 = add64(a0, splat64(208u64 as u64));
								v161 = lda_u32(v160, v125);
								v163 = lda_u64(add64(a0, splat64(176u64 as u64)), v125);
								v164 = fla(cx.fp as u64 + 22272, 368);
								v165 = (l64(a0)[first(&v125)] as u64);
								v167 = eq64(a0, splat64(v165 as u64));
								v168 = bic_r(v125, v167);
								v169 = (l64(v163)[first(&v125)] as u64);
								v171 = eq64(v163, splat64(v169 as u64));
								v172 = bic_r(v125, v171);
								v173 = orr_r(v168, v172);
								v174 = any(&v173);
								if v174 {
									i158a9c1abb55354c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v125, a0, v161, v163, v42, v45, v34);
									v178 = fla(cx.fp as u64 + 66560, 368);
									cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v125, 368);
									break 'b32;
								} else {
									i2cf3cb6f1fddceb9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v125, v165, v161, v169, v42, v45, v34);
									v182 = fla(cx.fp as u64 + 66560, 368);
									cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v125, 368);
									break 'b32;
								}
							}
							cpy(at((cx.fp as u64 + 10496), iota(0), 368), at((cx.fp as u64 + 22272), iota(0), 368), &v125, 368);
							v186 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v125, v159);
							(v188, v189, v190, v191) = (v125, v186, v123, v124);
							'l33: loop {
								'b38: {
									v192 = any(&v188);
									if v192 {
										v200 = cne_r(v189, splat(4294967295u32 as u32));
										v201 = and_r(v188, v200);
										v202 = any(&v201);
										if v202 {
											v205 = lda_u32(v160, v201);
											v206 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v201, a0, v205, v189, v34);
											(v209, v210, v211) = (v201, v52, splat(if false { u32::MAX } else { 0 }));
											'l39: loop {
												'b44: {
													v212 = any(&v209);
													if v212 {
														v224 = clt_r(v210, v83);
														v227 = and_r(v224, ceq_r(v211, R([vdupq_n_u32(0); 1])));
														v228 = and_r(v209, v227);
														v229 = any(&v228);
														if v229 {
															'b49: {
																v232 = lda_u64(a1, v228);
																v234 = lda_u32(add64(a1, splat64(40u64 as u64)), v228);
																v235 = mul_r(splat(4u32 as u32), v210);
																v239 = lda_u32(add64(v232, cat_w(add_r(v234, v235), R([vdupq_n_u32(0); 1]))), v228);
																v240 = cne_r(v239, splat(1u32 as u32));
																v241 = v240;
																v242 = and_r(v228, v241);
																v243 = any(&v242);
																if v243 {
																	v246 = lda_u64(a1, v242);
																	v247 = lda_u32(v36, v242);
																	v251 = lda_u32(add64(v246, cat_w(add_r(v247, v235), R([vdupq_n_u32(0); 1]))), v242);
																	v252 = i877fc1bd56b8af1d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v242, a0, v251, v34);
																	v254 = bsl_r(v242, eq64(v252, v206), v240);
																	v257 = v254;
																	break 'b49;
																} else {
																	v257 = v240;
																	break 'b49;
																}
															}
															v258 = bsl_r(v228, v257, v211);
															v259 = bic_r(v228, v190);
															v260 = any(&v259);
															if v260 {
																v263 = bsl_r(v259, add_r(v210, splat(1u32 as u32)), v210);
																(v209, v210, v211) = (v259, v263, v258);
																continue 'l39;
															} else {
																v214 = v258;
																break 'b44;
															}
														} else {
															v214 = v211;
															break 'b44;
														}
													} else {
														v214 = v211;
														break 'b44;
													}
												}
												v215 = bic_r(v201, v190);
												v217 = ceq_r(v214, R([vdupq_n_u32(0); 1]));
												v218 = and_r(v215, v217);
												v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v191);
												v220 = orr_r(v190, v218);
												v221 = bic_r(v201, v220);
												v222 = any(&v221);
												if v222 {
													v266 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v221, v159);
													v267 = bsl_r(v221, v266, v189);
													(v188, v189, v190, v191) = (v221, v267, v220, v219);
													continue 'l33;
												} else {
													(v194, v195) = (v220, v219);
													break 'b38;
												}
											}
										} else {
											(v194, v195) = (v190, v191);
											break 'b38;
										}
									} else {
										(v194, v195) = (v190, v191);
										break 'b38;
									}
								}
								v196 = bic_r(v125, v194);
								v197 = bsl_r(v196, splat(if true { u32::MAX } else { 0 }), v195);
								v49 = v197;
								break 'b4;
							}
						} else {
							v49 = v124;
							break 'b4;
						}
					}
				}
			}
		} else {
			v47 = i03e5d29891c2f645(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v19, v23, a2);
			v49 = v47;
			break 'b4;
		}
	}
	return v49;
}

/// `doc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifef2ae929929d6a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v8 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v8 as u64) as *mut u8, 32); }
		v11 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v12 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v11);
		v13 = (((v8 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v15);
		v17 = (cx.fp as u64 + 6160);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		v19 = (cx.fp as u64 + 6168);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v22);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v25);
		v27 = fla(cx.fp as u64 + 7168, 168);
		v29 = splat(if ((v12 == v12)) { u32::MAX } else { 0 });
		v30 = bic_r(v3, v29);
		v32 = splat(if ((v16 == v16)) { u32::MAX } else { 0 });
		v33 = bic_r(v3, v32);
		v34 = orr_r(v30, v33);
		v36 = splat(if ((v23 == v23)) { u32::MAX } else { 0 });
		v37 = bic_r(v3, v36);
		v38 = orr_r(v34, v37);
		v40 = splat(if ((v26 == v26)) { u32::MAX } else { 0 });
		v41 = bic_r(v3, v40);
		v42 = orr_r(v38, v41);
		v43 = any(&v42);
		if v43 {
			iae9cb95ec8f27fba(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, splat64(v12 as u64), splat64(v13 as u64), splat64(v16 as u64), splat64(v18 as u64), splat64(v20 as u64), splat64(v23 as u64), splat64(v26 as u64));
			v46 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		} else {
			i223060d6755ad94a(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v12, splat64(v13 as u64), v16, splat64(v18 as u64), splat64(v20 as u64), v23, v26);
			v50 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		}
	}
	v53 = fla(cx.fp as u64 + 12800, 168);
	cpy(at((cx.fp as u64 + 12800), iota(0), 168), at((cx.fp as u64 + 7168), iota(0), 168), &v3, 168);
	return ;
}

/// `po_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff1e69bf2a23fd5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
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
	v15 = ie19f3dffa37b13b6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, a2);
	v16 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 2u32);
	v17 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 3u32);
	v18 = ie3d95bb63b71a743(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, v16, v17);
	return v18;
}

/// `k0_args`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff23cecb6c01f127(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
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
			v37 = i31dec7980899cff0(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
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
								v61 = i463bfd845d9171a1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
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
									i2f06685e544dfde3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, splat64(v74 as u64), v77, cat_w(v44, R([vdupq_n_u32(0); 1])));
									v80 = i023d64050948297e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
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
								v94 = i2514b4a18cf984fc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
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
			v39 = i60512a515eda6066(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff4e7827a495f90e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ia246d346a178bafb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff77833778c24b92(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v38: u32;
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
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	v7 = k;
	v38 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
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
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v159 = mul_r(v90, v158);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v163 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v142, 176);
									v166 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v142, v159), 4);
									v167 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v142, v163, v166);
									v169 = lda_u32(add64(v167, splat64(320u64 as u64)), v142);
									v170 = bsl_r(v142, v169, v92);
									v173 = v170;
									break 'b23;
								} else {
									v173 = v92;
									break 'b23;
								}
							}
							v174 = bsl_r(v155, splat(0u32 as u32), v173);
							v175 = (l64(v111)[first(&v101)] as u64);
							v176 = (words1(v174)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v175, a3, v176);
							v178 = bic_r(v101, v59);
							v179 = any(&v178);
							if v179 {
								v182 = bsl_r(v178, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v178, v182, v140, v174);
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
		i1ae73285adb34281(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `state_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff7ddc6be169f75b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v59: R<1>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	(((a3 as u64)) as *mut u64).write_unaligned(0u64);
	v11 = a3.wrapping_add(8u64);
	(((v11 as u64)) as *mut u64).write_unaligned(0u64);
	v13 = a3.wrapping_add(16u64);
	(((v13 as u64)) as *mut u64).write_unaligned(0u64);
	(v16, v17, v18) = (v1, a1, v8);
	'l1: loop {
		v19 = any(&v16);
		if v19 {
			v22 = cne_r(v17, splat(4294967295u32 as u32));
			v23 = and_r(v16, v22);
			v24 = any(&v23);
			if v24 {
				'b10: {
					v27 = fla(cx.fp as u64 + 6656, 80);
					v28 = fla(cx.fp as u64 + 9216, 80);
					i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v23, a0, v17);
					v30 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v23, 80);
					cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v23, 80);
					v33 = fla(cx.fp as u64 + 6720, 80);
					v34 = cne_r(ld_u8(((cx.fp as u64 + 6720)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v36 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
					v37 = and_r(v23, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = if35baa9cfa0a4975(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v37, v27, a2, splat64(a3 as u64));
							v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
							v44 = and_r(v37, v43);
							v45 = any(&v44);
							if v45 {
								(((a3 as u64)) as *mut u64).write_unaligned(0u64);
								(((v11 as u64)) as *mut u64).write_unaligned(0u64);
								(((v13 as u64)) as *mut u64).write_unaligned(0u64);
								break 'b11;
							} else {
								break 'b11;
							}
						}
						v59 = orr_r(v18, v37);
						v48 = v59;
						break 'b10;
					} else {
						v48 = v18;
						break 'b10;
					}
				}
				v49 = bic_r(v23, v48);
				v50 = fla(cx.fp as u64 + 6708, 80);
				v51 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
				v52 = bsl_r(v49, v51, v17);
				(v16, v17, v18) = (v49, v52, v48);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb59ba6a5e2d205(cx: Cx) {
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
	ibeda627eeeb7aa4b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc5f837c8c8384d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v23: bool;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v87: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v145: R<2>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v159: bool;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v188: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v161: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v184: R<1>;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v23 = false;
		v24 = (l64(a0)[first(&v8)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
			v31 = add64(v30, splat64(432u64 as u64));
			v33 = lda_u32(add64(v31, splat64(24u64 as u64)), v8);
			(v39, v40, v41, v42, v43) = (v8, splat(0u32 as u32), splat(v13 as u32), v11, splat(if v23 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v52 = clt_r(v40, v33);
						v53 = and_r(v39, v52);
						v54 = any(&v53);
						if v54 {
							v58 = add_r(splat(64u32 as u32), mul_r(v40, splat(16u32 as u32)));
							v62 = lda_u32(add64(v31, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
							v67 = lda_u64(add64(v30, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v40)), R([vdupq_n_u32(0); 1]))), v53);
							v70 = lda_u32(add64(v31, cat_w(v58, R([vdupq_n_u32(0); 1]))), v53);
							v72 = cne_r(and_r(v70, splat(16u32 as u32)), splat(0u32 as u32));
							v73 = v72;
							v74 = and_r(v53, v73);
							v75 = add64(a0, splat64(304u64 as u64));
							v76 = lda_u32(v75, v74);
							v78 = and_r(v72, ceq_r(v62, v76));
							v80 = and_r(v78, ne64(v67, splat64(0u64 as u64)));
							(v83, v84, v85, v86) = (v53, splat(0u32 as u32), v80, v41);
							'l10: loop {
								'b15: {
									v87 = any(&v83);
									if v87 {
										v101 = and_r(clt_r(v84, v62), v85);
										v102 = and_r(v83, v101);
										v103 = any(&v102);
										if v103 {
											v110 = lda_u8(add64(v31, cat_w(add_r(add_r(v58, splat(8u32 as u32)), v84), R([vdupq_n_u32(0); 1]))), v102);
											v111 = v110;
											v113 = lda_u64(add64(a0, splat64(280u64 as u64)), v102);
											v119 = bsl_r(v102, and_r((lo::<1, 2>(shrv64(v113, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v84), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v86);
											v121 = bsl_r(v102, ceq_r(v111, v119), v85);
											v122 = bic_r(v102, v42);
											v123 = any(&v122);
											if v123 {
												v127 = bsl_r(v122, add_r(v84, splat(1u32 as u32)), v84);
												(v83, v84, v85, v86) = (v122, v127, v121, v119);
												continue 'l10;
											} else {
												(v89, v90) = (v121, v119);
												break 'b15;
											}
										} else {
											(v89, v90) = (v85, v86);
											break 'b15;
										}
									} else {
										(v89, v90) = (v85, v86);
										break 'b15;
									}
								}
								'b22: {
									v91 = bic_r(v53, v42);
									v93 = ceq_r(v89, R([vdupq_n_u32(0); 1]));
									v94 = and_r(v91, v93);
									v95 = bic_r(v91, v94);
									v96 = bic_r(v95, v42);
									v97 = any(&v96);
									if v97 {
										'b24: {
											v130 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, a0, 0u32);
											v131 = lda_u32(v75, v96);
											v133 = cgt_r(v131, splat(1u32 as u32));
											v134 = and_r(v96, v133);
											v135 = any(&v134);
											if v135 {
												(v156, v157, v158) = (v134, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v159 = any(&v156);
														if v159 {
															v167 = lda_u32(v75, v156);
															v169 = clt_r(v157, v167);
															v170 = and_r(v156, v169);
															v171 = any(&v170);
															if v171 {
																v174 = (words1(v157)[first(&v170)] as u32);
																v175 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, a0, v174);
																v177 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, 0u64, 0u32, v158, v175);
																v178 = bsl_w(v170, v177, v158);
																v179 = bic_r(v170, v42);
																v180 = any(&v179);
																if v180 {
																	v184 = bsl_r(v179, add_r(v157, splat(1u32 as u32)), v157);
																	(v156, v157, v158) = (v179, v184, v178);
																	continue 'l23;
																} else {
																	v161 = v178;
																	break 'b31;
																}
															} else {
																v161 = v158;
																break 'b31;
															}
														} else {
															v161 = v158;
															break 'b31;
														}
													}
													v162 = bic_r(v134, v42);
													v163 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v162, 0u64, 0u32, v161, 24301u64);
													v165 = bsl_w(v162, v163, v130);
													v145 = v165;
													break 'b24;
												}
											} else {
												v145 = v130;
												break 'b24;
											}
										}
										v146 = lo::<1, 2>(v67);
										v148 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, 0u64, 0u32, v145);
										v149 = i12f64c1c35bb2240(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, v30, v146, v148);
										v151 = ceq_r(v149, splat(0u32 as u32));
										v152 = and_r(v96, v151);
										v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v43);
										v154 = orr_r(v42, v152);
										(v138, v139) = (v154, v153);
										break 'b22;
									} else {
										(v138, v139) = (v42, v43);
										break 'b22;
									}
								}
								v140 = bic_r(v53, v138);
								v141 = any(&v140);
								if v141 {
									v188 = bsl_r(v140, add_r(v40, splat(1u32 as u32)), v40);
									(v39, v40, v41, v42, v43) = (v140, v188, v90, v138, v139);
									continue 'l3;
								} else {
									(v46, v47) = (v138, v139);
									break 'b9;
								}
							}
						} else {
							(v46, v47) = (v42, v43);
							break 'b9;
						}
					} else {
						(v46, v47) = (v42, v43);
						break 'b9;
					}
				}
				v48 = bic_r(v8, v46);
				v49 = bsl_r(v48, splat(if true { u32::MAX } else { 0 }), v47);
				v37 = v49;
				break 'b4;
			}
		} else {
			v35 = i33f2bdb609cd97bb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1);
			v37 = v35;
			break 'b4;
		}
	}
	return v37;
}

