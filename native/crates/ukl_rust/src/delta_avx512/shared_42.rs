//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i597e568a244e118e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	'b5: {
		v4 = k;
		v12 = (l64(a0)[first(&v4)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a1)[first(&v4)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v4)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = ceq_r(a3, splat(0u32 as u32));
			v30 = and_r(v4, v29);
			v31 = (4294967295u32 as u64);
			v32 = bic_r(v4, v30);
			v33 = any(&v32);
			if v33 {
				v39 = sub_r(a3, splat(1u32 as u32));
				v40 = i1555b3f4dfa66682(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v32, a0, a1, a2, 0u32, v39);
				v43 = eq64(and_r(v40, splat64(1u64 as u64)), splat64(0u64 as u64));
				v44 = and_r(v32, v43);
				v46 = bsl_w(v44, cat_w(v39, R([vdupq_n_u32(0); 1])), splat64(v31 as u64));
				v47 = orr_r(v30, v44);
				v48 = bic_r(v32, v47);
				v49 = any(&v48);
				if v49 {
					v53 = lo::<1, 2>(shr64(v40, (2u64 as u32) % 64));
					v56 = cge_r(sub_r(v53, splat(1u32 as u32)), a3);
					v57 = and_r(v48, v56);
					v58 = bsl_w(v57, splat64(v31 as u64), v46);
					v59 = orr_r(v47, v57);
					v60 = bic_r(v48, v59);
					v61 = any(&v60);
					if v61 {
						v64 = sub_r(a3, v53);
						v67 = ne64(and_r(v40, splat64(2u64 as u64)), splat64(0u64 as u64));
						v68 = and_r(v60, v67);
						v69 = cat_w(v64, R([vdupq_n_u32(0); 1]));
						v70 = bsl_w(v68, v69, v58);
						v71 = orr_r(v59, v68);
						v72 = bic_r(v60, v71);
						v74 = ceq_r(v64, splat(0u32 as u32));
						v75 = and_r(v72, v74);
						v76 = bsl_w(v75, splat64(v31 as u64), v70);
						v77 = orr_r(v71, v75);
						v78 = bic_r(v72, v77);
						v81 = bsl_w(v78, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v69), v76);
						v37 = v81;
						break 'b5;
					} else {
						v37 = v58;
						break 'b5;
					}
				} else {
					v37 = v46;
					break 'b5;
				}
			} else {
				v37 = splat64(v31 as u64);
				break 'b5;
			}
		} else {
			v35 = i575a6341427d8038(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, v16, v21, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59be4c61341a9e21(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v222: bool;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v217: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v230: u64;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v281: R<1>;
	v7 = k;
	v37 = 0u32;
	v53 = (l64(a3)[first(&v7)] as u64);
	v55 = eq64(a3, splat64(v53 as u64));
	v56 = bic_r(v7, v55);
	v57 = any(&v56);
	if v57 {
		v59 = (cx.fp as u64 + 7936);
		v60 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v62 = (cx.fp as u64 + 39424);
		{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v60 as u64) as *mut u8, 176); }
		{ let f = [(v60 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v59 as u64) as *mut u8, 176); }
		v65 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, a27);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v7, v67);
		v69 = bic_r(v7, v68);
		v70 = any(&v69);
		if v70 {
			'b7: {
				v74 = (words1(v65)[first(&v69)] as u32);
				v75 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v69, a5, a3, v74);
				v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
				v82 = bsl_w(v69, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v65, v77), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v84 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
				v88 = bsl_w(v69, add64(splat64(a2 as u64), cat_w(mul_r(v65, v84), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v94 = mul64(cat_w(mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v96 = bsl_w(v69, add64(splat64(a4 as u64), v94), splat64(a4 as u64));
				v98 = bsl_w(v69, add64(splat64(a5 as u64), v94), splat64(a5 as u64));
				v101 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(16u32 as u32)), a28);
				v102 = lda_u32(a3, v69);
				v107 = lda_u32(add64(v96, mul64(cat_w(add_r(splat(0u32 as u32), v102), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
				v108 = cge_r(v101, v107);
				v109 = v108;
				v110 = bic_r(v69, v109);
				v111 = any(&v110);
				if v111 {
					v115 = lda_u32(add64(v98, splat64(360u64 as u64)), v110);
					v116 = cne_r(v115, splat(0u32 as u32));
					v117 = v116;
					v118 = bic_r(v110, v117);
					v120 = lda_u32(add64(v98, splat64(364u64 as u64)), v118);
					v123 = bsl_r(v110, orr_r(v116, cne_r(v120, splat(0u32 as u32))), v108);
					v126 = v123;
					break 'b7;
				} else {
					v126 = v108;
					break 'b7;
				}
			}
			v127 = v126;
			v128 = and_r(v69, v127);
			v129 = orr_r(v68, v128);
			v130 = bic_r(v69, v129);
			v131 = any(&v130);
			if v131 {
				v134 = lda_u32(add64(v82, splat64(4u64 as u64)), v130);
				v135 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v130, v59, v134);
				v137 = lda_u32(add64(v82, splat64(0u64 as u64)), v130);
				v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v130, v59, v137);
				v139 = lda_u32(v88, v130);
				(v142, v143, v144, v145, v146, v147, v148, v149, v150, v151) = (v130, splat(0u32 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v152 = any(&v142);
						if v152 {
							v158 = lda_u32(add64(v135, splat64(320u64 as u64)), v142);
							v159 = bsl_r(v142, v158, v144);
							v161 = clt_r(v143, v159);
							v162 = and_r(v142, v161);
							v163 = any(&v162);
							if v163 {
								'b19: {
									v166 = add64(v135, splat64(324u64 as u64));
									v167 = lda_u32(v166, v162);
									v168 = bsl_r(v162, v167, v145);
									v173 = bsl_r(v162, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v168, v143), splat(3u32 as u32)))), v146);
									v176 = lda_u32(add64(v135, cat_w(v173, R([vdupq_n_u32(0); 1]))), v162);
									v179 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
									v180 = and_r(v162, v179);
									v181 = any(&v180);
									if v181 {
										v184 = lda_u32(v166, v180);
										v185 = bsl_r(v180, v184, v147);
										v190 = bsl_r(v180, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v185, v143), splat(0u32 as u32)))), v148);
										v193 = lda_u32(add64(v135, cat_w(v190, R([vdupq_n_u32(0); 1]))), v180);
										v194 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v180, v138, v193, v139);
										v198 = lda_u32(add64(v138, cat_w(add_r(v194, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v180);
										v199 = bsl_r(v180, v198, v149);
										v201 = bsl_r(v180, add_r(v150, splat(1u32 as u32)), v150);
										v203 = cgt_r(v199, v151);
										v204 = and_r(v180, v203);
										v205 = bsl_r(v204, v199, v151);
										(v208, v209, v210, v211, v212) = (v185, v190, v199, v201, v205);
										break 'b19;
									} else {
										(v208, v209, v210, v211, v212) = (v147, v148, v149, v150, v151);
										break 'b19;
									}
								}
								v213 = bic_r(v162, v129);
								v214 = any(&v213);
								if v214 {
									v217 = bsl_r(v213, add_r(v143, splat(1u32 as u32)), v143);
									(v142, v143, v144, v145, v146, v147, v148, v149, v150, v151) = (v213, v217, v159, v168, v173, v208, v209, v210, v211, v212);
									continue 'l10;
								} else {
									(v154, v155) = (v211, v212);
									break 'b15;
								}
							} else {
								(v154, v155) = (v150, v151);
								break 'b15;
							}
						} else {
							(v154, v155) = (v150, v151);
							break 'b15;
						}
					}
					(v220, v221) = (v130, splat(16u32 as u32));
					'l18: loop {
						'b26: {
							v222 = any(&v220);
							if v222 {
								v241 = clt_r(v221, mul_r(splat(2u32 as u32), v154));
								v242 = and_r(v220, v241);
								v243 = any(&v242);
								if v243 {
									v247 = bsl_r(v242, mul_r(v221, splat(2u32 as u32)), v221);
									v248 = bic_r(v242, v129);
									(v220, v221) = (v248, v247);
									continue 'l18;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v225 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v221));
						v229 = cat_w(add_r(v225, mul_r(mul_r(splat(8u32 as u32), v155), v221)), R([vdupq_n_u32(0); 1]));
						v230 = (l64(v98)[first(&v130)] as u64);
						v231 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v130, v230, 4u32, v229);
						v233 = ceq_r(v231, R([vdupq_n_u32(0); 1]));
						v234 = and_r(v130, v233);
						v235 = orr_r(v129, v234);
						v236 = bic_r(v130, v235);
						v237 = any(&v236);
						if v237 {
							v252 = lda_u32(add64(v82, splat64(16u64 as u64)), v236);
							v253 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v236, v59, v252);
							sta_u32(add64(v253, splat64(320u64 as u64)), v236, v221);
							sta_u32(add64(v253, splat64(324u64 as u64)), v236, v155);
							(v260, v261) = (v236, splat(0u32 as u32));
							'l29: loop {
								v262 = any(&v260);
								if v262 {
									v266 = clt_r(v261, mul_r(splat(4u32 as u32), v221));
									v267 = and_r(v260, v266);
									v268 = any(&v267);
									if v268 {
										sta_u32(add64(v253, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v261)), R([vdupq_n_u32(0); 1]))), v267, splat(0u32 as u32));
										v276 = bic_r(v267, v235);
										v277 = any(&v276);
										if v277 {
											v281 = bsl_r(v276, add_r(v261, splat(1u32 as u32)), v261);
											(v260, v261) = (v276, v281);
											continue 'l29;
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i903f012d3d4bc365(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v53, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `refs_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c01f7116e1ef5a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v109 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i4409db83efe9329f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 30u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `ukl_atomic_add_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c6c8d74d4a2f3d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v12 = { let a = l64(add64(a0, a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 16]; let b = bits(&v0); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v16 = v12;
			break 'b3;
		} else {
			v14 = i90a43fb4cceba996(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v4, a1, a2);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59d985b2180a3e7c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(340u64 as u64)), v0);
			v21 = lda_u32(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = i39d403de1c2e2313(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = ic8e3f485c08b635a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `po_search`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59f3d71eb4298603(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v14: R<1>;
	let mut v19: bool;
	let mut v29: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v124: bool;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v105: R<1>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v207: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v226: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v240: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v242: R<1>;
	let mut v542: R<1>;
	let mut v565: bool;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v570: R<1>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v567: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v287: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v289: R<1>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v595: bool;
	let mut v281: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v600: R<1>;
	let mut v602: R<2>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v597: R<2>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v620: R<1>;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v361: bool;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v637: u32;
	let mut v638: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v349: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v639: u64;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v647: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v651: u32;
	let mut v652: R<1>;
	let mut v654: R<2>;
	let mut v658: R<1>;
	let mut v661: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v663: u32;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v538: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v516: R<2>;
	let mut v518: R<1>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v523: R<1>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v529: R<1>;
	let mut v531: R<2>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	v29 = 0u64;
	v34 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v36 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	(v38, v39, v40, v41, v42) = (v6, splat(0u32 as u32), v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v43 = any(&v38);
			if v43 {
				v52 = clt_r(v39, splat(v34 as u32));
				v53 = and_r(v38, v52);
				v54 = any(&v53);
				if v54 {
					'b11: {
						v60 = ne64(and_r(shrv64(a2, and_r(lo::<1, 2>(cat_w(v39, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v61 = v60;
						v62 = bic_r(v53, v61);
						v63 = any(&v62);
						if v63 {
							v66 = i62f364dfcaf68fcb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a0, a1, v39);
							v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 1])), v60);
							v71 = v68;
							break 'b11;
						} else {
							v71 = v60;
							break 'b11;
						}
					}
					'b20: {
						v72 = v71;
						v73 = and_r(v53, v72);
						v74 = bic_r(v53, v73);
						v75 = bic_r(v74, v40);
						v76 = any(&v75);
						if v76 {
							v79 = ceq_r(v41, splat(12u32 as u32));
							v80 = and_r(v75, v79);
							v81 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v42);
							v82 = orr_r(v40, v80);
							v83 = bic_r(v75, v73);
							v84 = bic_r(v83, v82);
							v85 = any(&v84);
							if v85 {
								v95 = add_r(add_r(a4, splat(114688u32 as u32)), v41);
								v97 = add64(splat64(a3 as u64), cat_w(v95, R([vdupq_n_u32(0); 1])));
								{ let i = words1(v95); stj_u8(v84, and_r(v39, splat(0xff)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v101 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
								(v88, v89, v90) = (v82, v101, v81);
								break 'b20;
							} else {
								(v88, v89, v90) = (v82, v41, v81);
								break 'b20;
							}
						} else {
							(v88, v89, v90) = (v40, v41, v42);
							break 'b20;
						}
					}
					v91 = bic_r(v53, v88);
					v92 = any(&v91);
					if v92 {
						v105 = bsl_r(v91, add_r(v39, splat(1u32 as u32)), v39);
						(v38, v39, v40, v41, v42) = (v91, v105, v88, v89, v90);
						continue 'l1;
					} else {
						(v45, v46, v47) = (v88, v89, v90);
						break 'b6;
					}
				} else {
					(v45, v46, v47) = (v40, v41, v42);
					break 'b6;
				}
			} else {
				(v45, v46, v47) = (v40, v41, v42);
				break 'b6;
			}
		}
		'b14: {
			v48 = bic_r(v6, v45);
			v49 = any(&v48);
			if v49 {
				v109 = clt_r(v46, splat(2u32 as u32));
				v110 = and_r(v48, v109);
				v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v47);
				v112 = orr_r(v45, v110);
				v113 = bic_r(v48, v112);
				v114 = any(&v113);
				if v114 {
					v119 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v46.0[r], vdupq_n_u32(31))))));
					(v122, v123) = (v113, splat(0u32 as u32));
					'l17: loop {
						'b27: {
							v124 = any(&v122);
							if v124 {
								v142 = clt_r(v123, v119);
								v143 = and_r(v122, v142);
								v144 = any(&v143);
								if v144 {
									v148 = add_r(a4, mul_r(splat(24u32 as u32), v123));
									{ let i = words1(v148); stj_u64(v143, splat64(18446744073709551615u64 as u64), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v152 = bic_r(v143, v112);
									v153 = any(&v152);
									if v153 {
										v157 = bsl_r(v152, add_r(v123, splat(1u32 as u32)), v123);
										(v122, v123) = (v152, v157);
										continue 'l17;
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
						v126 = fla(cx.fp as u64 + 10496, 8);
						{ let i = words1(iota(0)); stj_u64(v113, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v128 = fla(cx.fp as u64 + 10752, 8);
						{ let i = words1(iota(0)); stj_u64(v113, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v130 = fla(cx.fp as u64 + 11008, 8);
						{ let i = words1(iota(0)); stj_u64(v113, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v132 = if185cbc16e14865c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v113, splat64(a0 as u64), splat64(a1 as u64), v126, v128, v130);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 1]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v160 = ld64n((cx.fp as u64 + 10496) as u64);
							v161 = ie2dc487d633498e3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v138, a3, a4, v46, v160);
							v163 = add_r(a4, mul_r(splat(24u32 as u32), v161));
							v165 = add64(splat64(a3 as u64), cat_w(v163, R([vdupq_n_u32(0); 1])));
							v166 = ld64n((cx.fp as u64 + 10752) as u64);
							{ let i = words1(v163); stj_u64(v138, v166, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v168 = add_r(v163, splat(8u32 as u32));
							v170 = add64(splat64(a3 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
							v171 = ld64n((cx.fp as u64 + 11008) as u64);
							{ let i = words1(v168); stj_u64(v138, v171, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v173 = add_r(v163, splat(16u32 as u32));
							v175 = add64(splat64(a3 as u64), cat_w(v173, R([vdupq_n_u32(0); 1])));
							v176 = ld64n((cx.fp as u64 + 10496) as u64);
							{ let i = words1(v173); stj_u64(v138, v176, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v178 = add_r(a4, splat(98304u32 as u32));
							v180 = add_r(v178, mul_r(splat(4u32 as u32), v161));
							{ let i = words1(v180); stj_u32(v138, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v186, v187, v188, v189, v190, v191, v192) = (v138, v161, v137, v136, splat64(v29 as u64), splat64(v29 as u64), splat64(v29 as u64));
							'l32: loop {
								'b37: {
									v193 = any(&v186);
									if v193 {
										v201 = clt_r(v187, v119);
										v202 = and_r(v186, v201);
										v203 = any(&v202);
										if v203 {
											'b43: {
												v207 = add_r(a4, mul_r(splat(24u32 as u32), v187));
												v210 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v202, v207), 1);
												v212 = eq64(v210, splat64(18446744073709551615u64 as u64));
												v213 = and_r(v202, v212);
												v214 = bic_r(v202, v213);
												v215 = bic_r(v214, v188);
												v216 = any(&v215);
												if v216 {
													v219 = add_r(v207, splat(8u32 as u32));
													v222 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v215, v219), 1);
													v223 = add_r(v207, splat(16u32 as u32));
													v226 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v215, v223), 1);
													(v237, v238, v239) = (v215, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v240 = any(&v237);
															if v240 {
																v245 = clt_r(v238, v46);
																v246 = and_r(v237, v245);
																v247 = any(&v246);
																if v247 {
																	'b62: {
																		v251 = add_r(add_r(a4, splat(114688u32 as u32)), v238);
																		v254 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v246, v251), 1);
																		v255 = v254;
																		v258 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v238.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																		v263 = and_r(v258, eq64(and_r(shrv64(v226, and_r(lo::<1, 2>(cat_w(v254, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v264 = v263;
																		v265 = and_r(v246, v264);
																		v266 = any(&v265);
																		if v266 {
																			v269 = if090d67bc08f2254(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v265, a0, a1, v255, v226);
																			v270 = bsl_r(v265, v269, v263);
																			v273 = v270;
																			break 'b62;
																		} else {
																			v273 = v263;
																			break 'b62;
																		}
																	}
																	v274 = v273;
																	v275 = and_r(v246, v274);
																	v276 = bsl_r(v275, splat(if true { u32::MAX } else { 0 }), v239);
																	v277 = bic_r(v246, v188);
																	v278 = any(&v277);
																	if v278 {
																		v281 = bsl_r(v277, add_r(v238, splat(1u32 as u32)), v238);
																		(v237, v238, v239) = (v277, v281, v276);
																		continue 'l42;
																	} else {
																		v242 = v276;
																		break 'b53;
																	}
																} else {
																	v242 = v239;
																	break 'b53;
																}
															} else {
																v242 = v239;
																break 'b53;
															}
														}
														(v284, v285, v286) = (v215, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v287 = any(&v284);
																if v287 {
																	v292 = clt_r(v285, v46);
																	v293 = and_r(v284, v292);
																	v294 = any(&v293);
																	if v294 {
																		'b84: {
																			v298 = add_r(add_r(a4, splat(114688u32 as u32)), v285);
																			v301 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v293, v298), 1);
																			v302 = v301;
																			v305 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v285.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v311 = orr_r(v305, ne64(and_r(shrv64(v226, and_r(lo::<1, 2>(cat_w(v301, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v312 = and_r(v293, v311);
																			v313 = bic_r(v293, v312);
																			v314 = bic_r(v313, v188);
																			v315 = any(&v314);
																			if v315 {
																				'b90: {
																					v318 = v242;
																					v319 = and_r(v314, v318);
																					v320 = any(&v319);
																					if v320 {
																						v327 = if090d67bc08f2254(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v319, a0, a1, v302, v226);
																						v329 = bsl_r(v319, ceq_r(v327, R([vdupq_n_u32(0); 1])), v242);
																						v332 = v329;
																						break 'b90;
																					} else {
																						v332 = v242;
																						break 'b90;
																					}
																				}
																				v333 = v332;
																				v334 = and_r(v314, v333);
																				v335 = orr_r(v312, v334);
																				v336 = bic_r(v314, v335);
																				v337 = bic_r(v336, v188);
																				v338 = any(&v337);
																				if v338 {
																					v340 = fla(cx.fp as u64 + 13824, 4);
																					v341 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v337, splat64(a0 as u64), splat64(a1 as u64), v302, v226, v340);
																					v343 = cne_r(v341, splat(0u32 as u32));
																					v344 = and_r(v337, v343);
																					v345 = bsl_r(v344, splat(if true { u32::MAX } else { 0 }), v286);
																					v323 = v345;
																					break 'b84;
																				} else {
																					v323 = v286;
																					break 'b84;
																				}
																			} else {
																				v323 = v286;
																				break 'b84;
																			}
																		}
																		v324 = bic_r(v293, v188);
																		v325 = any(&v324);
																		if v325 {
																			v349 = bsl_r(v324, add_r(v285, splat(1u32 as u32)), v285);
																			(v284, v285, v286) = (v324, v349, v323);
																			continue 'l58;
																		} else {
																			v289 = v323;
																			break 'b72;
																		}
																	} else {
																		v289 = v286;
																		break 'b72;
																	}
																} else {
																	v289 = v286;
																	break 'b72;
																}
															}
															if v216 {
																(v354, v355, v356, v357, v358, v359, v360) = (v215, splat(0u32 as u32), v188, v189, v190, v191, v192);
																'l85: loop {
																	v361 = any(&v354);
																	if v361 {
																		v364 = clt_r(v355, v46);
																		v365 = and_r(v354, v364);
																		v366 = any(&v365);
																		if v366 {
																			'b108: {
																				v370 = add_r(add_r(a4, splat(114688u32 as u32)), v355);
																				v373 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v365, v370), 1);
																				v374 = v373;
																				v377 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v355.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v378 = cat_w(v373, R([vdupq_n_u32(0); 1]));
																				v383 = orr_r(v377, ne64(and_r(shrv64(v226, and_r(lo::<1, 2>(v378), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v384 = and_r(v365, v383);
																				v385 = bic_r(v365, v384);
																				v386 = bic_r(v385, v356);
																				v387 = any(&v386);
																				if v387 {
																					'b111: {
																						v390 = v242;
																						v391 = and_r(v386, v390);
																						v392 = any(&v391);
																						if v392 {
																							v403 = if090d67bc08f2254(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v391, a0, a1, v374, v226);
																							v405 = bsl_r(v391, ceq_r(v403, R([vdupq_n_u32(0); 1])), v242);
																							v408 = v405;
																							break 'b111;
																						} else {
																							v408 = v242;
																							break 'b111;
																						}
																					}
																					v409 = v408;
																					v410 = and_r(v386, v409);
																					v411 = orr_r(v384, v410);
																					v412 = bic_r(v386, v411);
																					v413 = bic_r(v412, v356);
																					v414 = any(&v413);
																					if v414 {
																						'b122: {
																							v416 = v289;
																							v417 = and_r(v413, v416);
																							v418 = any(&v417);
																							if v418 {
																								v421 = fla(cx.fp as u64 + 13824, 4);
																								v422 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, splat64(a0 as u64), splat64(a1 as u64), v374, v226, v421);
																								v424 = bsl_r(v417, ceq_r(v422, splat(0u32 as u32)), v289);
																								v427 = v424;
																								break 'b122;
																							} else {
																								v427 = v289;
																								break 'b122;
																							}
																						}
																						v428 = v427;
																						v429 = and_r(v413, v428);
																						v430 = orr_r(v411, v429);
																						v431 = bic_r(v413, v430);
																						v432 = bic_r(v431, v356);
																						v433 = any(&v432);
																						if v433 {
																							v435 = fla(cx.fp as u64 + 14080, 48);
																							v436 = fla(cx.fp as u64 + 15616, 48);
																							ia85bd76b85080ab2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v432, a0, a1, v374, v226);
																							v438 = fla(cx.fp as u64 + 33280, 48);
																							cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v432, 48);
																							cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v432, 48);
																							v441 = fla(cx.fp as u64 + 14124, 48);
																							v442 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																							v444 = ceq_r(v442, splat(0u32 as u32));
																							v445 = and_r(v432, v444);
																							v446 = bsl_r(v445, splat(if false { u32::MAX } else { 0 }), v357);
																							v447 = orr_r(v356, v445);
																							v448 = bic_r(v432, v430);
																							v449 = bic_r(v448, v447);
																							v450 = any(&v449);
																							if v450 {
																								'b129: {
																									v453 = fla(cx.fp as u64 + 17152, 8);
																									v454 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v449, v435, v210, v222);
																									{ let i = words1(iota(0)); stj_u64(v449, v454, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v456 = fla(cx.fp as u64 + 17408, 8);
																									v457 = fla(cx.fp as u64 + 14088, 48);
																									v458 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																									v459 = ge64(splat64(4294967295u64 as u64), v222);
																									v462 = and_r(v459, ge64(splat64(4294967295u64 as u64), v458));
																									v463 = and_r(v449, v462);
																									v466 = bsl_w(v463, shr64(mul64(v222, v458), (16u64 as u32) % 64), v358);
																									v467 = bic_r(v449, v430);
																									v468 = bic_r(v467, v463);
																									v469 = any(&v468);
																									if v469 {
																										v473 = ge64(v222, v458);
																										v474 = and_r(v468, v473);
																										v475 = bic_r(v468, v473);
																										v477 = bsl_w(v475, v458, bsl_w(v474, v222, v359));
																										v479 = bsl_w(v475, v222, bsl_w(v474, v458, v360));
																										v481 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v468, shr64(v477, (16u64 as u32) % 64), v479);
																										v482 = bsl_w(v468, v481, v466);
																										(v485, v486, v487) = (v482, v477, v479);
																										break 'b129;
																									} else {
																										(v485, v486, v487) = (v466, v359, v360);
																										break 'b129;
																									}
																								}
																								{ let i = words1(iota(0)); stj_u64(v449, v485, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v489 = fla(cx.fp as u64 + 17664, 8);
																								{ let i = words1(iota(0)); stj_u64(v449, orr_r(v226, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v378), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v493 = if185cbc16e14865c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v449, splat64(a0 as u64), splat64(a1 as u64), v489, v453, v456);
																								v495 = ceq_r(v493, R([vdupq_n_u32(0); 1]));
																								v496 = and_r(v449, v495);
																								v497 = bsl_r(v496, splat(if false { u32::MAX } else { 0 }), v446);
																								v498 = orr_r(v447, v496);
																								v499 = bic_r(v467, v498);
																								v500 = any(&v499);
																								if v500 {
																									v502 = ld64n((cx.fp as u64 + 17664) as u64);
																									v503 = ia8356ccf1305eeca(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v499, splat64(a3 as u64), a4, v46, v502);
																									v505 = add_r(a4, mul_r(splat(24u32 as u32), v503));
																									v506 = ld64n((cx.fp as u64 + 17152) as u64);
																									v508 = add64(splat64(a3 as u64), cat_w(v505, R([vdupq_n_u32(0); 1])));
																									v509 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v499, v505), 1);
																									v511 = lt64(v506, v509);
																									v512 = and_r(v499, v511);
																									v513 = any(&v512);
																									if v513 {
																										v516 = ld64n((cx.fp as u64 + 17152) as u64);
																										{ let i = words1(v505); stj_u64(v512, v516, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v518 = add_r(v505, splat(8u32 as u32));
																										v520 = add64(splat64(a3 as u64), cat_w(v518, R([vdupq_n_u32(0); 1])));
																										v521 = ld64n((cx.fp as u64 + 17408) as u64);
																										{ let i = words1(v518); stj_u64(v512, v521, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v523 = add_r(v505, splat(16u32 as u32));
																										v525 = add64(splat64(a3 as u64), cat_w(v523, R([vdupq_n_u32(0); 1])));
																										v526 = ld64n((cx.fp as u64 + 17664) as u64);
																										{ let i = words1(v523); stj_u64(v512, v526, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v529 = add_r(v178, mul_r(splat(4u32 as u32), v503));
																										v531 = add64(splat64(a3 as u64), cat_w(v529, R([vdupq_n_u32(0); 1])));
																										{ let i = words1(v529); stj_u32(v512, orr_r(v187, R(core::array::from_fn(|r| vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v395, v396, v397, v398, v399) = (v498, v497, v485, v486, v487);
																										break 'b108;
																									} else {
																										(v395, v396, v397, v398, v399) = (v498, v497, v485, v486, v487);
																										break 'b108;
																									}
																								} else {
																									(v395, v396, v397, v398, v399) = (v498, v497, v485, v486, v487);
																									break 'b108;
																								}
																							} else {
																								(v395, v396, v397, v398, v399) = (v447, v446, v358, v359, v360);
																								break 'b108;
																							}
																						} else {
																							(v395, v396, v397, v398, v399) = (v356, v357, v358, v359, v360);
																							break 'b108;
																						}
																					} else {
																						(v395, v396, v397, v398, v399) = (v356, v357, v358, v359, v360);
																						break 'b108;
																					}
																				} else {
																					(v395, v396, v397, v398, v399) = (v356, v357, v358, v359, v360);
																					break 'b108;
																				}
																			}
																			v400 = bic_r(v365, v395);
																			v401 = any(&v400);
																			if v401 {
																				v538 = bsl_r(v400, add_r(v355, splat(1u32 as u32)), v355);
																				(v354, v355, v356, v357, v358, v359, v360) = (v400, v538, v395, v396, v397, v398, v399);
																				continue 'l85;
																			} else {
																				(v229, v230, v231, v232, v233) = (v395, v396, v397, v398, v399);
																				break 'b43;
																			}
																		} else {
																			(v229, v230, v231, v232, v233) = (v356, v357, v358, v359, v360);
																			break 'b43;
																		}
																	} else {
																		(v229, v230, v231, v232, v233) = (v356, v357, v358, v359, v360);
																		break 'b43;
																	}
																}
															} else {
																(v229, v230, v231, v232, v233) = (v188, v189, v190, v191, v192);
																break 'b43;
															}
														}
													}
												} else {
													(v229, v230, v231, v232, v233) = (v188, v189, v190, v191, v192);
													break 'b43;
												}
											}
											v234 = bic_r(v202, v229);
											v235 = any(&v234);
											if v235 {
												v542 = bsl_r(v234, add_r(v187, splat(1u32 as u32)), v187);
												(v186, v187, v188, v189, v190, v191, v192) = (v234, v542, v229, v230, v231, v232, v233);
												continue 'l32;
											} else {
												(v195, v196) = (v229, v230);
												break 'b37;
											}
										} else {
											(v195, v196) = (v188, v189);
											break 'b37;
										}
									} else {
										(v195, v196) = (v188, v189);
										break 'b37;
									}
								}
								v197 = bic_r(v138, v195);
								v198 = any(&v197);
								if v198 {
									v545 = sub_r(v119, splat(1u32 as u32));
									v547 = add_r(a4, mul_r(splat(24u32 as u32), v545));
									v550 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v197, v547), 1);
									v552 = eq64(v550, splat64(18446744073709551615u64 as u64));
									v553 = and_r(v197, v552);
									v554 = bsl_r(v553, splat(if false { u32::MAX } else { 0 }), v196);
									v555 = orr_r(v195, v553);
									v556 = bic_r(v197, v555);
									v557 = any(&v556);
									if v557 {
										(v562, v563, v564) = (v556, v545, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v565 = any(&v562);
												if v565 {
													v570 = add_r(v178, mul_r(splat(4u32 as u32), v563));
													v572 = add64(splat64(a3 as u64), cat_w(v570, R([vdupq_n_u32(0); 1])));
													v573 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v562, v570), 1);
													v575 = cne_r(v573, splat(4294967295u32 as u32));
													v576 = and_r(v562, v575);
													v577 = any(&v576);
													if v577 {
														v581 = bsl_r(v576, add_r(v564, splat(1u32 as u32)), v564);
														v582 = bic_r(v576, v555);
														v583 = any(&v582);
														if v583 {
															v586 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v582, v570), 1);
															v588 = bsl_r(v582, and_r(v586, splat(65535u32 as u32)), v563);
															(v562, v563, v564) = (v582, v588, v581);
															continue 'l50;
														} else {
															v567 = v581;
															break 'b61;
														}
													} else {
														v567 = v564;
														break 'b61;
													}
												} else {
													v567 = v564;
													break 'b61;
												}
											}
											(v591, v592, v593, v594) = (v556, v545, v567, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v595 = any(&v591);
													if v595 {
														v600 = add_r(v178, mul_r(splat(4u32 as u32), v592));
														v602 = add64(splat64(a3 as u64), cat_w(v600, R([vdupq_n_u32(0); 1])));
														v603 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v591, v600), 1);
														v605 = cne_r(v603, splat(4294967295u32 as u32));
														v606 = and_r(v591, v605);
														v607 = any(&v606);
														if v607 {
															v610 = add_r(a4, splat(114688u32 as u32));
															v611 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v606, v600), 1);
															v613 = add_r(v610, R(core::array::from_fn(|r| vshlq_u32(v611.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
															v616 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v606, v613), 1);
															v618 = bsl_r(v606, sub_r(v593, splat(1u32 as u32)), v593);
															v619 = v36.wrapping_add(24u32);
															v620 = add_r(splat(v619 as u32), v618);
															{ let i = words1(v620); stj_u8(v606, v616, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v627 = bsl_w(v606, orr_r(v594, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v616, R([vdupq_n_u32(0); 1]))), splat(63)))), v594);
															v628 = bic_r(v606, v555);
															v629 = any(&v628);
															if v629 {
																v632 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v628, v600), 1);
																v634 = bsl_r(v628, and_r(v632, splat(65535u32 as u32)), v592);
																(v591, v592, v593, v594) = (v628, v634, v618, v627);
																continue 'l67;
															} else {
																v597 = v627;
																break 'b81;
															}
														} else {
															v597 = v594;
															break 'b81;
														}
													} else {
														v597 = v594;
														break 'b81;
													}
												}
												'b96: {
													if v557 {
														(v637, v638) = (0u32, v567);
														'l95: loop {
															'b105: {
																v639 = (v637 as u64);
																v643 = eq64(and_r(shr64(v597, (v639 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v644 = and_r(v556, v643);
																v645 = any(&v644);
																if v645 {
																	v651 = v36.wrapping_add(24u32);
																	v652 = add_r(splat(v651 as u32), v638);
																	v654 = add64(splat64(a5 as u64), cat_w(v652, R([vdupq_n_u32(0); 1])));
																	{ let i = words1(v652); stj_u8(v644, splat(((v637 as u8)) as u32), |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v658 = bsl_r(v644, add_r(v638, splat(1u32 as u32)), v638);
																	v661 = v658;
																	break 'b105;
																} else {
																	v661 = v638;
																	break 'b105;
																}
															}
															if v557 {
																v663 = v637.wrapping_add(1u32);
																if v557 {
																	if ((v663 < 64u32)) {
																		(v637, v638) = (v663, v661);
																		continue 'l95;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
													} else {
														break 'b96;
													}
												}
												v647 = bsl_r(v556, splat(if true { u32::MAX } else { 0 }), v554);
												v117 = v647;
												break 'b14;
											}
										}
									} else {
										v117 = v554;
										break 'b14;
									}
								} else {
									v117 = v196;
									break 'b14;
								}
							}
						} else {
							v117 = v136;
							break 'b14;
						}
					}
				} else {
					v117 = v111;
					break 'b14;
				}
			} else {
				v117 = v47;
				break 'b14;
			}
		}
		return v117;
	}
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a040fc981a5d854(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	v9 = lo::<1, 2>(a2);
	v11 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v28);
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a590ffbdc062f54(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: i64, a7: i64) {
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
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64 + 3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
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
				id2c4ef9403624ad4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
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

/// `clif_tape_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aaf68c07c56354d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i9fa8273905e64a2a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i8ec7e98e00f81ec7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ae6281b3bd7f803(cx: Cx) {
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
	i86c02708521b1e0d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b2ea9782e937fbf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i0b3f3763e64f15f2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
		i437dcd98bc891af1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b30e91d9aac1bfc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i0755263e83efee1d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
		i2d2f1b925573aad8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b43cad45b912764(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b4ab6f9ca6ec983(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: u32;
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
		v11 = 0u32;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32(add64(a1, splat64((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v37 = add_r(v35, splat(8u32.wrapping_mul(a3) as u32));
			v38 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(0u32 as u32), 4u32);
			v39 = lo::<1, 2>(v38);
			v40 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(4u32 as u32), 4u32);
			v41 = lo::<1, 2>(v40);
			v43 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
			v44 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, v43, 4u32);
			v45 = lo::<1, 2>(v44);
			v47 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, add_r(v43, splat(4u32 as u32)), 4u32);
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
							v73 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v66, a0, v41, mul_r(splat(8u32 as u32), v71), 4u32);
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
						v85 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v61, a0, v41, mul_r(splat(8u32 as u32), v55), 4u32);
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
						v98 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v93, a0, v41, add_r(mul_r(splat(8u32 as u32), v55), splat(4u32 as u32)), 4u32);
						v99 = lo::<1, 2>(v98);
						(v102, v103) = (v93, v99);
						break 'b15;
					} else {
						(v102, v103) = (v7, splat(v11 as u32));
						break 'b15;
					}
				}
				v104 = bic_r(v1, v102);
				v105 = bsl_r(v104, splat(0u32 as u32), v103);
				v52 = v105;
				break 'b4;
			}
		} else {
			v50 = i2ae579d8d2ad615c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v52 = v50;
			break 'b4;
		}
	}
	return v52;
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b567ae90adf50f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if5d070691cacf77c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `enc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b668e957e67b86c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v24: u32;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v10.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(v14.wrapping_add(a1).wrapping_mul(v16).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
	return v24.checked_rem(v16).unwrap_or(0);
}

/// `enc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b8355b32244959c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v10 = fla(cx.fp as u64 + 12544, 360);
		v11 = fla(cx.fp as u64 + 24064, 248);
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			icc878032b313769c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
			v24 = fla(cx.fp as u64 + 61440, 248);
			cpy(at((cx.fp as u64 + 24064), iota(0), 248), at((cx.fp as u64 + 61440), iota(0), 248), &v1, 248);
			break 'b3;
		} else {
			ib1aa2fb3e3fd58f0(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, v12, v16);
			v28 = fla(cx.fp as u64 + 61440, 248);
			cpy(at((cx.fp as u64 + 24064), iota(0), 248), at((cx.fp as u64 + 61440), iota(0), 248), &v1, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 12544), iota(0), 360), at((cx.fp as u64 + 24064), iota(0), 248), &v1, 248);
	cpy(at((cx.fp as u64 + 12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v34 = fla(cx.fp as u64 + 12896, 360);
	v35 = lda_u64(a1, v1);
	v37 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v39 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v41 = lda_u32(add64(v35, splat64(36u64 as u64)), v1);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v1, v43);
	{ let i = words1(iota(0)); stj_u32(v1, bsl_r(v44, v37, v39), |j| (((cx.fp as u64 + 12896)).wrapping_add(i[j] as u64 * 360)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 32256, 360);
	cpy(at((cx.fp as u64 + 32256), iota(0), 360), at((cx.fp as u64 + 12544), iota(0), 360), &v1, 360);
	return ;
}

