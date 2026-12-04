//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `due_to_merge`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13d15a960eb408ec(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v2, splat(a1 as u32), splat(a2 as u32), v6, splat(1u32 as u32));
			'l3: loop {
				v27 = any(&v22);
				if v27 {
					v30 = cne_r(v23, splat(4294967295u32 as u32));
					v31 = and_r(v22, v30);
					v32 = any(&v31);
					if v32 {
						v35 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, v23);
						v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v31);
						v39 = lda_u32(add64(v35, splat64(364u64 as u64)), v31);
						v40 = add_r(v37, v39);
						v43 = cle_r(v24, R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-1)))));
						v44 = and_r(v31, v43);
						v45 = orr_r(v25, v44);
						v46 = bic_r(v31, v45);
						v47 = any(&v46);
						if v47 {
							'b13: {
								v51 = bsl_r(v46, add_r(v24, v40), v24);
								v53 = bsl_r(v46, add_r(v26, splat(1u32 as u32)), v26);
								v54 = fla(cx.fp as u64 + 7424, 80);
								v55 = (l64(a0)[first(&v46)] as u64);
								v57 = eq64(a0, splat64(v55 as u64));
								v58 = bic_r(v46, v57);
								v59 = any(&v58);
								if v59 {
									i410364107f662e32(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, v23);
									v63 = fla(cx.fp as u64 + 19456, 80);
									cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v46, 80);
									break 'b13;
								} else {
									i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, v55, v23);
									v67 = fla(cx.fp as u64 + 19456, 80);
									cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v46, 80);
									break 'b13;
								}
							}
							v71 = ld_u32(((cx.fp as u64 + 7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v72 = bsl_r(v46, v71, v23);
							(v22, v23, v24, v25, v26) = (v46, v72, v51, v45, v53);
							continue 'l3;
						} else {
							(v22, v23, v24, v25, v26) = (v46, v23, v24, v45, v26);
							continue 'l3;
						}
					} else {
						v20 = v26;
						break 'b4;
					}
				} else {
					v20 = v26;
					break 'b4;
				}
			}
		} else {
			v18 = i1369ca821fa441a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `order_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13e4bcfdfe0e8a27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v172 = i79ac2136d2ff7ba9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
		ic2c6f5247d93c42b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `kill_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13f6ae8fd782c2d7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 1]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 1]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 1]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 1]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = i4cfd90d907d7be76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i145969500c2e57a5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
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
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = ie7ada10230772406(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = ie7ada10230772406(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `layer_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1463d9cda3663f51(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i77ab6283cb959622(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i573cb291c7d32ead(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = ifdde920894e17065(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `ch_negates_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i148025da1d3824a9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v65: R<1>;
	let mut v88: u32;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: bool;
	let mut v81: bool;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v70: bool;
	let mut v71: R<1>;
	let mut v102: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v22 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49, v50) = (v3, v39, v18, v8, 0u32);
			'l3: loop {
				'b12: {
					'b9: {
						v54 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v58 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((((v58.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v58 & 255u32)) == 255u32)) {
								'b13: {
									if ((v54 == v32)) {
										break 'b13;
									} else {
										v81 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, a0, a1, a2, v54, v32);
										if v81 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v70 = if any(&v46) { true } else { v48 };
								v71 = orr_r(v49, v46);
								(v95, v96, v97) = (v71, v47, v70);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v88 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v93 = if any(&v46) { v47.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v88)))) } else { v47 };
					(v95, v96, v97) = (v49, v93, v48);
					break 'b12;
				}
				v98 = bic_r(v46, v95);
				v99 = any(&v98);
				if v99 {
					v102 = if any(&v98) { v50.wrapping_add(1u32) } else { v50 };
					if v99 {
						if ((v102 < v43)) {
							(v46, v47, v48, v49, v50) = (v98, v96, v97, v95, v102);
							continue 'l3;
						} else {
							(v63, v64) = (v95, v97);
							break 'b4;
						}
					} else {
						(v63, v64) = (v95, v97);
						break 'b4;
					}
				} else {
					(v63, v64) = (v95, v97);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v8, v18);
			break 'b4;
		}
	}
	v65 = bic_r(v3, v63);
	return (if any(&v65) { false } else { v64 });
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1483237f80116f4b(cx: Cx) {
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
	ia9ecda6eb3ac6b26(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14bad8953c5b75f2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, a1, splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla(cx.fp as u64 + 6400, 80);
					v25 = fla(cx.fp as u64 + 8960, 80);
					i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v20, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v20, 80);
					v30 = fla(cx.fp as u64 + 6444, 80);
					v31 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v33 = cge_r(a2, v31);
					v34 = and_r(v20, v33);
					v35 = fla(cx.fp as u64 + 6448, 80);
					v36 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v38 = clt_r(a2, v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla(cx.fp as u64 + 6452, 80);
					v47 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `ow_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14c0ccb937d2fbed(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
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
							v50 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a1, v49);
							v51 = lda_u32(v48, v42);
							v52 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a2, v51);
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
			v25 = i20a41f21d5a8ad0e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14d4b54845bb5a4d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v123: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v125: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v243: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v245: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v187: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v200: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v326: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v329: R<1>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v275: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v338: bool;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v304: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v752: u64;
	let mut v756: R<2>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v763: R<1>;
	let mut v764: R<2>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v356: R<2>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v340: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v564: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<1>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v784: R<1>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v765: R<1>;
	let mut v766: R<2>;
	let mut v379: bool;
	let mut v588: bool;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v795: bool;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v381: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v797: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v855: R<1>;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v623: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v809: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<2>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v834: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v842: R<2>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v798: R<1>;
	let mut v799: R<2>;
	let mut v800: R<1>;
	let mut v872: bool;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v637: R<1>;
	let mut v654: R<1>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v848: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v874: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v673: bool;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v875: R<2>;
	let mut v876: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v539: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: bool;
	let mut v675: R<2>;
	let mut v891: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v699: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v728: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v490: bool;
	let mut v742: R<1>;
	let mut v932: R<1>;
	let mut v936: R<2>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v893: R<1>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v898: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<2>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v914: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v949: R<1>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v521: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v535: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v40 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v48 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v49 = add_r(a2, splat(0u32 as u32));
		v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(4u32 as u32));
		v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(8u32 as u32));
		v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(12u32 as u32));
		v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(16u32 as u32));
		v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(24u32 as u32));
		v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(32u32 as u32));
		v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = add_r(a2, splat(40u32 as u32));
		v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v77), 1);
		v81 = ceq_r(v52, splat(1u32 as u32));
		v82 = ceq_r(v52, splat(3u32 as u32));
		v84 = orr_r(v81, v82);
		v85 = and_r(v7, v84);
		v86 = any(&v85);
		if v86 {
			v89 = ceq_r(v56, splat(0u32 as u32));
			v90 = and_r(v85, v89);
			v91 = bic_r(v85, v90);
			v92 = any(&v91);
			if v92 {
				v102 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v103 = cat_w(v56, R([vdupq_n_u32(0); 1]));
				v105 = lo::<1, 2>(bsl_w(v91, { let w0 = l64(v102); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v106 = add64(v102, splat64(63u64 as u64));
				v108 = add64(bsl_w(v91, { let w0 = l64(v106); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v111 = lt64(v108, cat_w(v60, R([vdupq_n_u32(0); 1])));
				v112 = bic_r(v91, v111);
				v114 = bsl_r(v112, v60, (lo::<1, 2>(v108)));
				(v117, v118, v119, v120, v121, v122) = (v91, v105, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v123 = any(&v117);
						if v123 {
							v130 = clt_r(v118, v114);
							v131 = and_r(v117, v130);
							v132 = any(&v131);
							if v132 {
								'b25: {
									v135 = i473b7f7d513df65e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, a0, a3, v118);
									v136 = v135;
									v138 = sub64(v136, v72);
									v139 = v82;
									v140 = and_r(v131, v139);
									v141 = any(&v140);
									if v141 {
										v144 = cat_w(v118, R([vdupq_n_u32(0); 1]));
										v147 = mul64(v144, cat_w((lo::<1, 2>(v76)), R([vdupq_n_u32(0); 1])));
										v148 = cat_w(v118, R([vdupq_n_u32(0); 1]));
										v154 = shl64(mul64(v148, sar64(v76, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v158 = bsl_w(v140, add64(v154, shr64(v147, (16u64 as u32) % 64)), v119);
										v160 = sub64(v138, v158);
										v163 = bsl_w(v140, sub64(v160, v80), v138);
										(v166, v167) = (v163, v158);
										break 'b25;
									} else {
										(v166, v167) = (v138, v119);
										break 'b25;
									}
								}
								v169 = mul64(cat_w(v118, R([vdupq_n_u32(0); 1])), v103);
								v171 = ge64(v169, add64(v102, splat64(64u64 as u64)));
								v175 = orr_r(v171, ge64(v102, add64(v169, v103)));
								v176 = and_r(v131, v175);
								v177 = bsl_w(v176, splat64(0u64 as u64), v120);
								v178 = bic_r(v131, v176);
								v180 = ge64(v169, v102);
								v181 = and_r(v178, v180);
								v182 = bic_r(v178, v180);
								v187 = bsl_w(v181, shlv64(v166, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v169, v102))), R([vdupq_n_u32(0); 1]))), splat(63))), v121);
								v192 = bsl_w(v182, shrv64(v166, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v102, v169))), R([vdupq_n_u32(0); 1]))), splat(63))), v187);
								v193 = bsl_w(v178, v192, v177);
								v195 = bsl_w(v131, orr_r(v122, v193), v122);
								v196 = bic_r(v131, v90);
								v197 = any(&v196);
								if v197 {
									v200 = bsl_r(v196, add_r(v118, splat(1u32 as u32)), v118);
									(v117, v118, v119, v120, v121, v122) = (v196, v200, v167, v193, v192, v195);
									continue 'l6;
								} else {
									v125 = v195;
									break 'b16;
								}
							} else {
								v125 = v122;
								break 'b16;
							}
						} else {
							v125 = v122;
							break 'b16;
						}
					}
					v126 = bsl_w(v91, v125, splat64(0u64 as u64));
					v127 = orr_r(v90, v91);
					(v95, v96, v97) = (v127, v125, v126);
					break 'b5;
				}
			} else {
				(v95, v96, v97) = (v90, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v95, v96, v97) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v98 = bic_r(v7, v95);
		v99 = any(&v98);
		if v99 {
			'b18: {
				v204 = ceq_r(v52, splat(2u32 as u32));
				v205 = and_r(v98, v204);
				v206 = any(&v205);
				if v206 {
					v212 = ceq_r(a4, splat(0u32 as u32));
					v213 = bic_r(v205, v212);
					v214 = bsl_r(v213, v64, v56);
					v216 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v217 = cat_w(v214, R([vdupq_n_u32(0); 1]));
					v219 = lo::<1, 2>(bsl_w(v205, { let w0 = l64(v216); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v220 = add64(v216, splat64(63u64 as u64));
					v222 = add64(bsl_w(v205, { let w0 = l64(v220); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v225 = lt64(v222, cat_w(v68, R([vdupq_n_u32(0); 1])));
					v226 = bic_r(v205, v225);
					v228 = bsl_r(v226, v68, (lo::<1, 2>(v222)));
					(v237, v238, v239, v240, v241, v242) = (v205, v219, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v96);
					'l17: loop {
						'b28: {
							v243 = any(&v237);
							if v243 {
								v251 = clt_r(v238, v228);
								v252 = and_r(v237, v251);
								v253 = any(&v252);
								if v253 {
									'b38: {
										v256 = i629339ae083bd96c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v252, a0, a3, v238);
										v257 = and_r(v252, v212);
										v258 = bic_r(v252, v212);
										v259 = any(&v257);
										if v259 {
											v262 = i473b7f7d513df65e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v257, a0, a3, v256);
											v263 = v262;
											v266 = bsl_w(v257, sub64(v263, v72), v239);
											v269 = v266;
											break 'b38;
										} else {
											v269 = v239;
											break 'b38;
										}
									}
									v271 = bsl_w(v258, cat_w(v256, R([vdupq_n_u32(0); 1])), v269);
									v273 = mul64(cat_w(v238, R([vdupq_n_u32(0); 1])), v217);
									v275 = ge64(v273, add64(v216, splat64(64u64 as u64)));
									v279 = orr_r(v275, ge64(v216, add64(v273, v217)));
									v280 = and_r(v252, v279);
									v281 = bsl_w(v280, splat64(0u64 as u64), v240);
									v282 = bic_r(v252, v280);
									v284 = ge64(v273, v216);
									v285 = and_r(v282, v284);
									v286 = bic_r(v282, v284);
									v291 = bsl_w(v285, shlv64(v271, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v273, v216))), R([vdupq_n_u32(0); 1]))), splat(63))), v241);
									v296 = bsl_w(v286, shrv64(v271, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v216, v273))), R([vdupq_n_u32(0); 1]))), splat(63))), v291);
									v297 = bsl_w(v282, v296, v281);
									v299 = bsl_w(v252, orr_r(v242, v297), v242);
									v300 = bic_r(v252, v95);
									v301 = any(&v300);
									if v301 {
										v304 = bsl_r(v300, add_r(v238, splat(1u32 as u32)), v238);
										(v237, v238, v239, v240, v241, v242) = (v300, v304, v271, v297, v296, v299);
										continue 'l17;
									} else {
										v245 = v299;
										break 'b28;
									}
								} else {
									v245 = v242;
									break 'b28;
								}
							} else {
								v245 = v242;
								break 'b28;
							}
						}
						v246 = bic_r(v205, v95);
						v247 = bsl_w(v246, v245, v97);
						v248 = orr_r(v95, v246);
						(v231, v232, v233) = (v248, v245, v247);
						break 'b18;
					}
				} else {
					(v231, v232, v233) = (v95, v96, v97);
					break 'b18;
				}
			}
			v234 = bic_r(v98, v231);
			v235 = any(&v234);
			if v235 {
				'b37: {
					v308 = ceq_r(v52, splat(4u32 as u32));
					v309 = and_r(v234, v308);
					v310 = any(&v309);
					if v310 {
						'b40: {
							v314 = ceq_r(a4, splat(0u32 as u32));
							v315 = and_r(v309, v314);
							v316 = any(&v315);
							if v316 {
								v326 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v335, v336, v337) = (v315, v68, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v338 = any(&v335);
										if v338 {
											v344 = cgt_r(sub_r(v336, v337), splat(1u32 as u32));
											v345 = and_r(v335, v344);
											v346 = any(&v345);
											if v346 {
												v350 = R(core::array::from_fn(|r| vshlq_u32(add_r(v337, v336).0[r], vdupq_n_s32(-1))));
												v353 = add_r(add_r(splat(v42 as u32), mul_r(v350, splat(v44 as u32))), splat(48u32 as u32));
												v356 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v345, v353), 1);
												v358 = ge64(v326, v356);
												v359 = and_r(v345, v358);
												v360 = bic_r(v345, v358);
												v361 = bsl_r(v359, v350, v337);
												v362 = bsl_r(v360, v350, v336);
												v363 = bic_r(v345, v231);
												(v335, v336, v337) = (v363, v362, v361);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v340 = bic_r(v315, v231);
									(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v340, v337, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v232);
									'l59: loop {
										'b76: {
											v379 = any(&v366);
											if v379 {
												v386 = clt_r(v367, v68);
												v387 = and_r(v366, v386);
												v388 = any(&v387);
												if v388 {
													'b96: {
														v392 = add_r(splat(v42 as u32), mul_r(v367, splat(v44 as u32)));
														v393 = add_r(v392, splat(48u32 as u32));
														v396 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v387, v393), 1);
														v397 = add64(v326, splat64(64u64 as u64));
														v399 = ge64(v396, v397);
														v400 = and_r(v387, v399);
														v401 = orr_r(v368, v400);
														v402 = bic_r(v387, v401);
														v403 = bic_r(v402, v231);
														v404 = any(&v403);
														if v404 {
															v409 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v392), 1);
															v410 = add_r(v392, splat(8u32 as u32));
															v413 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v410), 1);
															v414 = v413;
															v415 = v409;
															v416 = sub64(v414, v415);
															v417 = { let w0 = l64(v416); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v419 = bsl_r(v403, (lo::<1, 2>(v417)), v369);
															v421 = bsl_r(v403, sub_r(splat(64u32 as u32), v419), v370);
															v422 = mul_r(v367, splat(128u32 as u32));
															v423 = sub_r(v60, v422);
															v425 = clt_r(splat(128u32 as u32), v423);
															v426 = and_r(v403, v425);
															v427 = bic_r(v403, v425);
															v429 = bsl_r(v427, v423, bsl_r(v426, splat(128u32 as u32), v371));
															v430 = bsl_r(v403, v429, v372);
															v432 = ceq_r(v421, splat(0u32 as u32));
															v433 = and_r(v403, v432);
															v434 = bic_r(v403, v401);
															v435 = bic_r(v434, v433);
															v436 = bic_r(v435, v231);
															v437 = any(&v436);
															if v437 {
																'b108: {
																	v452 = ge64(v396, v326);
																	v453 = and_r(v436, v452);
																	v454 = bic_r(v436, v452);
																	v455 = bsl_r(v453, splat(0u32 as u32), v373);
																	v456 = any(&v454);
																	if v456 {
																		v459 = sub64(v326, v396);
																		v460 = cat_w(v421, R([vdupq_n_u32(0); 1]));
																		v463 = bsl_r(v454, (lo::<1, 2>(bsl_w(v454, { let w0 = l64(v459); let w1 = l64(v460); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v455);
																		v466 = v463;
																		break 'b108;
																	} else {
																		v466 = v455;
																		break 'b108;
																	}
																}
																v467 = add64(v326, splat64(63u64 as u64));
																v468 = sub64(v467, v396);
																v469 = cat_w(v421, R([vdupq_n_u32(0); 1]));
																v472 = add_r((lo::<1, 2>(bsl_w(v436, { let w0 = l64(v468); let w1 = l64(v469); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v474 = clt_r(v430, v472);
																v475 = and_r(v436, v474);
																v476 = bic_r(v436, v474);
																v478 = bsl_r(v476, v472, bsl_r(v475, v430, v374));
																v479 = bsl_r(v436, v478, v375);
																v481 = lt64(v467, v396);
																v482 = and_r(v436, v481);
																v483 = bsl_r(v482, splat(0u32 as u32), v479);
																(v485, v486, v487, v488, v489) = (v436, v466, v376, v377, v378);
																'l114: loop {
																	v490 = any(&v485);
																	if v490 {
																		v493 = clt_r(v486, v483);
																		v494 = and_r(v485, v493);
																		v495 = any(&v494);
																		if v495 {
																			v499 = i473b7f7d513df65e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a3, add_r(v422, v486));
																			v501 = sub64(v499, v415);
																			v504 = add64(v396, mul64(cat_w(v486, R([vdupq_n_u32(0); 1])), v469));
																			v505 = ge64(v504, v397);
																			v509 = orr_r(v505, ge64(v326, add64(v504, v469)));
																			v510 = and_r(v494, v509);
																			v511 = bsl_w(v510, splat64(0u64 as u64), v487);
																			v512 = bic_r(v494, v510);
																			v514 = ge64(v504, v326);
																			v515 = and_r(v512, v514);
																			v516 = bic_r(v512, v514);
																			v521 = bsl_w(v515, shlv64(v501, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v504, v326))), R([vdupq_n_u32(0); 1]))), splat(63))), v488);
																			v526 = bsl_w(v516, shrv64(v501, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v326, v504))), R([vdupq_n_u32(0); 1]))), splat(63))), v521);
																			v527 = bsl_w(v512, v526, v511);
																			v529 = bsl_w(v494, orr_r(v489, v527), v489);
																			v530 = bic_r(v494, v231);
																			v531 = any(&v530);
																			if v531 {
																				v535 = bsl_r(v530, add_r(v486, splat(1u32 as u32)), v486);
																				(v485, v486, v487, v488, v489) = (v530, v535, v527, v526, v529);
																				continue 'l114;
																			} else {
																				(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v527, v526, v529);
																				break 'b96;
																			}
																		} else {
																			(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																			break 'b96;
																		}
																	} else {
																		(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																		break 'b96;
																	}
																}
															} else {
																(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v373, v374, v375, v376, v377, v378);
																break 'b96;
															}
														} else {
															(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v369, v370, v371, v372, v373, v374, v375, v376, v377, v378);
															break 'b96;
														}
													}
													if v404 {
														v539 = bsl_r(v403, add_r(v367, splat(1u32 as u32)), v367);
														(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v403, v539, v401, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449);
														continue 'l59;
													} else {
														v381 = v449;
														break 'b76;
													}
												} else {
													v381 = v378;
													break 'b76;
												}
											} else {
												v381 = v378;
												break 'b76;
											}
										}
										v382 = bsl_w(v340, v381, v233);
										v383 = orr_r(v231, v340);
										(v329, v330, v331) = (v383, v381, v382);
										break 'b40;
									}
								}
							} else {
								(v329, v330, v331) = (v231, v232, v233);
								break 'b40;
							}
						}
						v332 = bic_r(v309, v329);
						v333 = any(&v332);
						if v333 {
							'b61: {
								v543 = cgt_r(v56, splat(0u32 as u32));
								v544 = and_r(v332, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v550 = cat_w(v56, R([vdupq_n_u32(0); 1]));
									v552 = lo::<1, 2>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v68, R([vdupq_n_u32(0); 1])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v68, (lo::<1, 2>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v330);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), v550);
												v599 = add_r(splat(v42 as u32), mul_r(v584, splat(v44 as u32)));
												v602 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v599), 1);
												v603 = v602;
												v605 = sub64(v603, v72);
												v607 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v611 = orr_r(v607, ge64(v549, add64(v597, v550)));
												v612 = and_r(v592, v611);
												v613 = bsl_w(v612, splat64(0u64 as u64), v585);
												v614 = bic_r(v592, v612);
												v616 = ge64(v597, v549);
												v617 = and_r(v614, v616);
												v618 = bic_r(v614, v616);
												v623 = bsl_w(v617, shlv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v597, v549))), R([vdupq_n_u32(0); 1]))), splat(63))), v586);
												v628 = bsl_w(v618, shrv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v549, v597))), R([vdupq_n_u32(0); 1]))), splat(63))), v623);
												v629 = bsl_w(v614, v628, v613);
												v631 = bsl_w(v592, orr_r(v587, v629), v587);
												v632 = bic_r(v592, v329);
												v633 = any(&v632);
												if v633 {
													v637 = bsl_r(v632, add_r(v584, splat(1u32 as u32)), v584);
													(v583, v584, v585, v586, v587) = (v632, v637, v629, v628, v631);
													continue 'l60;
												} else {
													v564 = v631;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v330;
									break 'b61;
								}
							}
							v565 = cat_w(v68, R([vdupq_n_u32(0); 1]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v56, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v332, v576);
							v578 = bsl_w(v577, v564, v331);
							v579 = orr_r(v329, v577);
							v580 = bic_r(v332, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v641 = lt64(v571, v573);
									v642 = and_r(v580, v641);
									v643 = bic_r(v580, v641);
									v644 = any(&v642);
									if v644 {
										v647 = sub64(v573, v571);
										v648 = cat_w(v64, R([vdupq_n_u32(0); 1]));
										v650 = lo::<1, 2>(bsl_w(v642, { let w0 = l64(v647); let w1 = l64(v648); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v653 = v650;
										break 'b89;
									} else {
										v653 = splat(v16 as u32);
										break 'b89;
									}
								}
								v654 = bsl_r(v643, splat(0u32 as u32), v653);
								v656 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v657 = cat_w(v64, R([vdupq_n_u32(0); 1]));
								v660 = add_r((lo::<1, 2>(bsl_w(v580, { let w0 = l64(v656); let w1 = l64(v657); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v662 = clt_r(v68, v660);
								v663 = bic_r(v580, v662);
								v664 = bsl_r(v663, v660, v68);
								(v666, v667, v668, v669, v670, v671, v672) = (v580, v654, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v673 = any(&v666);
										if v673 {
											v680 = clt_r(v667, v664);
											v681 = and_r(v666, v680);
											v682 = any(&v681);
											if v682 {
												v686 = add_r(splat(v42 as u32), mul_r(v667, splat(v44 as u32)));
												v687 = add_r(v686, splat(8u32 as u32));
												v690 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v687), 1);
												v691 = v690;
												v694 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v686), 1);
												v696 = sub64(v691, v694);
												v697 = { let w0 = l64(v696); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v699 = bsl_r(v681, (lo::<1, 2>(v697)), v668);
												v701 = bsl_r(v681, sub_r(splat(64u32 as u32), v699), v669);
												v702 = add_r(v686, splat(48u32 as u32));
												v705 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v702), 1);
												v706 = shl64(v705, (7u64 as u32) % 64);
												v708 = orr_r(v706, cat_w(v701, R([vdupq_n_u32(0); 1])));
												v711 = add64(v571, mul64(cat_w(v667, R([vdupq_n_u32(0); 1])), v657));
												v712 = ge64(v711, v574);
												v716 = orr_r(v712, ge64(v573, add64(v711, v657)));
												v717 = and_r(v681, v716);
												v718 = bsl_w(v717, splat64(0u64 as u64), v670);
												v719 = bic_r(v681, v717);
												v721 = ge64(v711, v573);
												v722 = and_r(v719, v721);
												v723 = bic_r(v719, v721);
												v728 = bsl_w(v722, shlv64(v708, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v711, v573))), R([vdupq_n_u32(0); 1]))), splat(63))), v671);
												v733 = bsl_w(v723, shrv64(v708, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v573, v711))), R([vdupq_n_u32(0); 1]))), splat(63))), v728);
												v734 = bsl_w(v719, v733, v718);
												v736 = bsl_w(v681, orr_r(v672, v734), v672);
												v737 = bic_r(v681, v579);
												v738 = any(&v737);
												if v738 {
													v742 = bsl_r(v737, add_r(v667, splat(1u32 as u32)), v667);
													(v666, v667, v668, v669, v670, v671, v672) = (v737, v742, v699, v701, v734, v733, v736);
													continue 'l97;
												} else {
													v675 = v736;
													break 'b111;
												}
											} else {
												v675 = v672;
												break 'b111;
											}
										} else {
											v675 = v672;
											break 'b111;
										}
									}
									v676 = bsl_w(v580, v675, v578);
									v677 = orr_r(v579, v580);
									(v319, v320, v321) = (v677, v675, v676);
									break 'b37;
								}
							} else {
								(v319, v320, v321) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v319, v320, v321) = (v329, v330, v331);
							break 'b37;
						}
					} else {
						(v319, v320, v321) = (v231, v232, v233);
						break 'b37;
					}
				}
				v322 = bic_r(v234, v319);
				v323 = any(&v322);
				if v323 {
					'b58: {
						v746 = ceq_r(v52, splat(5u32 as u32));
						v747 = and_r(v322, v746);
						v748 = any(&v747);
						if v748 {
							'b63: {
								v752 = v40.wrapping_add(((v46 as u64)));
								v756 = add64(splat64(v752 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v48 as u32)), R([vdupq_n_u32(0); 1])));
								v758 = ceq_r(a4, splat(1u32 as u32));
								v759 = and_r(v747, v758);
								v760 = any(&v759);
								if v760 {
									v769 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v770 = cat_w(v56, R([vdupq_n_u32(0); 1]));
									v772 = lo::<1, 2>(bsl_w(v759, { let w0 = l64(v769); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v773 = add64(v769, splat64(63u64 as u64));
									v775 = add64(bsl_w(v759, { let w0 = l64(v773); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v778 = lt64(v775, cat_w(v68, R([vdupq_n_u32(0); 1])));
									v779 = bic_r(v759, v778);
									v781 = bsl_r(v779, v68, (lo::<1, 2>(v775)));
									(v790, v791, v792, v793, v794) = (v759, v772, splat64(v25 as u64), splat64(v25 as u64), v320);
									'l62: loop {
										'b83: {
											v795 = any(&v790);
											if v795 {
												v803 = clt_r(v791, v781);
												v804 = and_r(v790, v803);
												v805 = any(&v804);
												if v805 {
													v809 = mul64(cat_w(v791, R([vdupq_n_u32(0); 1])), v770);
													v813 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v791), R([vdupq_n_u32(0); 1]))), v804);
													v814 = v813;
													v816 = sub64(v814, v72);
													v818 = ge64(v809, add64(v769, splat64(64u64 as u64)));
													v822 = orr_r(v818, ge64(v769, add64(v809, v770)));
													v823 = and_r(v804, v822);
													v824 = bsl_w(v823, splat64(0u64 as u64), v792);
													v825 = bic_r(v804, v823);
													v827 = ge64(v809, v769);
													v828 = and_r(v825, v827);
													v829 = bic_r(v825, v827);
													v834 = bsl_w(v828, shlv64(v816, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v809, v769))), R([vdupq_n_u32(0); 1]))), splat(63))), v793);
													v839 = bsl_w(v829, shrv64(v816, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v769, v809))), R([vdupq_n_u32(0); 1]))), splat(63))), v834);
													v840 = bsl_w(v825, v839, v824);
													v842 = bsl_w(v804, orr_r(v794, v840), v794);
													v843 = bic_r(v804, v319);
													v844 = any(&v843);
													if v844 {
														v848 = bsl_r(v843, add_r(v791, splat(1u32 as u32)), v791);
														(v790, v791, v792, v793, v794) = (v843, v848, v840, v839, v842);
														continue 'l62;
													} else {
														v797 = v842;
														break 'b83;
													}
												} else {
													v797 = v794;
													break 'b83;
												}
											} else {
												v797 = v794;
												break 'b83;
											}
										}
										v798 = bic_r(v759, v319);
										v799 = bsl_w(v798, v797, v321);
										v800 = orr_r(v319, v798);
										(v784, v785, v786) = (v800, v797, v799);
										break 'b63;
									}
								} else {
									(v784, v785, v786) = (v319, v320, v321);
									break 'b63;
								}
							}
							v787 = bic_r(v747, v784);
							v788 = any(&v787);
							if v788 {
								v852 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v853 = cat_w(v64, R([vdupq_n_u32(0); 1]));
								v855 = lo::<1, 2>(bsl_w(v787, { let w0 = l64(v852); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v856 = add64(v852, splat64(63u64 as u64));
								v858 = add64(bsl_w(v787, { let w0 = l64(v856); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v861 = lt64(v858, cat_w(v60, R([vdupq_n_u32(0); 1])));
								v862 = bic_r(v787, v861);
								v864 = bsl_r(v862, v60, (lo::<1, 2>(v858)));
								(v867, v868, v869, v870, v871) = (v787, v855, splat64(v25 as u64), splat64(v25 as u64), v785);
								'l84: loop {
									'b100: {
										v872 = any(&v867);
										if v872 {
											v879 = clt_r(v868, v864);
											v880 = and_r(v867, v879);
											v881 = any(&v880);
											if v881 {
												v884 = i473b7f7d513df65e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v880, a0, a3, v868);
												v885 = v884;
												(v888, v889, v890) = (v880, splat(0u32 as u32), v68);
												'l107: loop {
													'b119: {
														v891 = any(&v888);
														if v891 {
															v926 = clt_r(v889, v890);
															v927 = and_r(v888, v926);
															v928 = any(&v927);
															if v928 {
																v932 = R(core::array::from_fn(|r| vshlq_u32(add_r(v889, v890).0[r], vdupq_n_s32(-1))));
																v936 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v932), R([vdupq_n_u32(0); 1]))), v927);
																v939 = lt64s(v936, v885);
																v940 = and_r(v927, v939);
																v941 = bic_r(v927, v939);
																v943 = bsl_r(v940, add_r(v932, splat(1u32 as u32)), v889);
																v944 = bsl_r(v941, v932, v890);
																v945 = bic_r(v927, v784);
																(v888, v889, v890) = (v945, v943, v944);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v893 = bic_r(v880, v784);
													v895 = mul64(cat_w(v868, R([vdupq_n_u32(0); 1])), v853);
													v896 = cat_w(v889, R([vdupq_n_u32(0); 1]));
													v898 = ge64(v895, add64(v852, splat64(64u64 as u64)));
													v902 = orr_r(v898, ge64(v852, add64(v895, v853)));
													v903 = and_r(v893, v902);
													v904 = bsl_w(v903, splat64(0u64 as u64), v869);
													v905 = bic_r(v893, v903);
													v907 = ge64(v895, v852);
													v908 = and_r(v905, v907);
													v909 = bic_r(v905, v907);
													v914 = bsl_w(v908, shlv64(v896, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v895, v852))), R([vdupq_n_u32(0); 1]))), splat(63))), v870);
													v919 = bsl_w(v909, shrv64(v896, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v852, v895))), R([vdupq_n_u32(0); 1]))), splat(63))), v914);
													v920 = bsl_w(v905, v919, v904);
													v922 = bsl_w(v893, orr_r(v871, v920), v871);
													v923 = any(&v893);
													if v923 {
														v949 = bsl_r(v893, add_r(v868, splat(1u32 as u32)), v868);
														(v867, v868, v869, v870, v871) = (v893, v949, v920, v919, v922);
														continue 'l84;
													} else {
														v874 = v922;
														break 'b100;
													}
												}
											} else {
												v874 = v871;
												break 'b100;
											}
										} else {
											v874 = v871;
											break 'b100;
										}
									}
									v875 = bsl_w(v787, v874, v786);
									v876 = orr_r(v784, v787);
									(v763, v764) = (v876, v875);
									break 'b58;
								}
							} else {
								(v763, v764) = (v784, v786);
								break 'b58;
							}
						} else {
							(v763, v764) = (v319, v321);
							break 'b58;
						}
					}
					v765 = bic_r(v322, v763);
					v766 = bsl_w(v765, splat64(0u64 as u64), v764);
					v209 = v766;
					break 'b13;
				} else {
					v209 = v321;
					break 'b13;
				}
			} else {
				v209 = v233;
				break 'b13;
			}
		} else {
			v209 = v97;
			break 'b13;
		}
	}
	return v209;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14f51b6721a5aad0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	'b5: {
		v2 = k;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v2)] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = ief709f31211f362a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v34 = lo::<1, 2>(shr64(v32, (32u64 as u32) % 64));
				v35 = lo::<1, 2>(v32);
				v40 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v43 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v40)), v35);
				v44 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, v43, 1u32);
				v45 = lo::<1, 2>(v44);
				v46 = cge_r(v45, splat(240u32 as u32));
				v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
				v50 = bic_r(v2, v49);
				v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
				v53 = sub_r(a3, v52);
				v55 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, sub_r(v43, v52), 1u32);
				v56 = lo::<1, 2>(v55);
				v58 = ceq_r(v56, splat(255u32 as u32));
				v59 = and_r(v2, v58);
				v60 = any(&v59);
				if v60 {
					v66 = i5b4ab6f9ca6ec983(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v59, a0, a1, a2, 4u32, v53);
					v67 = bsl_r(v59, v66, v56);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			v71 = ceq_r(v70, splat(0u32 as u32));
			v74 = orr_r(v71, cgt_r(v70, v53));
			v75 = bic_r(v2, v74);
			v77 = bsl_r(v75, sub_r(v53, v70), splat(4294967295u32 as u32));
			v64 = v77;
			break 'b5;
		} else {
			v62 = i71fc2fa515cd0197(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, v20, v25, a3);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15418de1c65a4281(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i4e31a338fe3b5415(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1541d5077f2b17a2(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 216);
				v24 = fla(cx.fp as u64 + 14336, 216);
				v25 = any(&v15);
				if v25 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v40 = fla(cx.fp as u64 + 21248, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7636, 216);
				v45 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v46 = fla(cx.fp as u64 + 23296, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
			v62 = (((v41 as u64)) as *const u32).read_unaligned();
			v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, splat(v62 as u32));
			v64 = fla(cx.fp as u64 + 26112, 64);
			cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v66 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
			v68 = lda_u32(add64(v66, splat64(8u64 as u64)), v2);
			v70 = cne_r(v68, splat(0u32 as u32));
			v71 = bic_r(v2, v70);
			v72 = bsl_r(v71, splat(1u32 as u32), splat(0u32 as u32));
			v29 = v72;
			break 'b5;
		} else {
			v27 = i9d88bdd54860f669(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1555b3f4dfa66682(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = if8c9776161fab6a4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i145969500c2e57a5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = ie8b094cbb7b46a24(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i2ca807deafb03f91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i157b8e0162a4c8ce(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v67: u32;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v83: bool;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v91: R<1>;
	let mut v103: bool;
	let mut v247: bool;
	let mut v98: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v120: R<1>;
	let mut v105: R<1>;
	let mut v109: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v255: R<1>;
	let mut v267: bool;
	let mut v127: R<1>;
	let mut v134: bool;
	let mut v262: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v275: R<1>;
	let mut v287: bool;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v282: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v312: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v297: R<1>;
	let mut v301: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v165: bool;
	let mut v319: R<1>;
	let mut v324: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v195: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v184: R<1>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v355: bool;
	let mut v191: R<1>;
	let mut v350: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v375: R<1>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v357: R<1>;
	let mut v365: R<1>;
	let mut v386: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v28 = (l64(a0)[first(&v3)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = add64(a0, splat64(184u64 as u64));
				v35 = lda_u64(v34, v3);
				v37 = lda_u32(add64(v35, splat64(0u64 as u64)), v3);
				v39 = cgt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v3, v39);
				v41 = bsl_r(v40, splat(1u32 as u32), v37);
				v42 = lda_u64(v34, v3);
				v44 = lda_u32(add64(v42, splat64(12u64 as u64)), v3);
				v46 = ceq_r(v44, splat(2u32 as u32));
				v47 = and_r(v3, v46);
				v48 = any(&v47);
				if v48 {
					'b9: {
						v56 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
						if ((v56 > 1u32)) {
							v67 = v56;
							break 'b9;
						} else {
							v67 = 1u32;
							break 'b9;
						}
					}
					v68 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 16u32, 4u32);
					v69 = mul_r(splat(24u32 as u32), v41);
					v70 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v69, 4u32);
					v71 = ceq_r(v68, splat(4294967295u32 as u32));
					v74 = orr_r(v71, ceq_r(v70, splat(4294967295u32 as u32)));
					v75 = and_r(v47, v74);
					v76 = bic_r(v47, v75);
					v77 = any(&v76);
					if v77 {
						(v81, v82) = (v76, splat(0u32 as u32));
						'l16: loop {
							'b24: {
								v83 = any(&v81);
								if v83 {
									v86 = clt_r(v82, splat(16u32 as u32));
									v87 = and_r(v81, v86);
									v88 = any(&v87);
									if v88 {
										v91 = add_r(v68, v82);
										{ let i = words1(v91); stj_u32(v87, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v88 {
											v98 = bsl_r(v87, add_r(v82, splat(4u32 as u32)), v82);
											(v81, v82) = (v87, v98);
											continue 'l16;
										} else {
											(v101, v102) = (v76, splat(0u32 as u32));
											break 'b24;
										}
									} else {
										(v101, v102) = (v76, splat(0u32 as u32));
										break 'b24;
									}
								} else {
									(v101, v102) = (v76, splat(0u32 as u32));
									break 'b24;
								}
							}
							'l24: loop {
								'b34: {
									v103 = any(&v101);
									if v103 {
										v115 = clt_r(v102, v69);
										v116 = and_r(v101, v115);
										v117 = any(&v116);
										if v117 {
											v120 = add_r(v70, v102);
											{ let i = words1(v120); stj_u32(v116, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v117 {
												v127 = bsl_r(v116, add_r(v102, splat(4u32 as u32)), v102);
												(v101, v102) = (v116, v127);
												continue 'l24;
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
								v105 = add_r(v68, splat(0u32 as u32));
								{ let i = words1(v105); stj_u32(v76, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v109 = add_r(v68, splat(4u32 as u32));
								{ let i = words1(v109); stj_u32(v76, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v130, v131, v132, v133) = (v76, splat(0u32 as u32), splat(4294967295u32 as u32), v75);
								'l40: loop {
									'b52: {
										v134 = any(&v130);
										if v134 {
											v142 = clt_r(v131, v37);
											v143 = and_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												'b65: {
													v148 = add_r(v70, mul_r(v131, splat(24u32 as u32)));
													v149 = 64u32.wrapping_mul(v67);
													v150 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a3, 1u32, v149, 8u32);
													v152 = ceq_r(v150, splat(4294967295u32 as u32));
													v153 = and_r(v143, v152);
													v154 = bsl_r(v153, splat(4294967295u32 as u32), v132);
													v155 = orr_r(v133, v153);
													v156 = bic_r(v143, v155);
													v157 = any(&v156);
													if v157 {
														(v163, v164) = (v156, splat(0u32 as u32));
														'l64: loop {
															'b77: {
																v165 = any(&v163);
																if v165 {
																	v179 = clt_r(v164, splat(v149 as u32));
																	v180 = and_r(v163, v179);
																	v181 = any(&v180);
																	if v181 {
																		v184 = add_r(v150, v164);
																		{ let i = words1(v184); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		if v181 {
																			v191 = bsl_r(v180, add_r(v164, splat(4u32 as u32)), v164);
																			(v163, v164) = (v180, v191);
																			continue 'l64;
																		} else {
																			break 'b77;
																		}
																	} else {
																		break 'b77;
																	}
																} else {
																	break 'b77;
																}
															}
															v167 = add_r(v148, splat(0u32 as u32));
															{ let i = words1(v167); stj_u32(v156, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v171 = add_r(v148, splat(8u32 as u32));
															{ let i = words1(v171); stj_u32(v156, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v156, a1, add_r(v148, splat(16u32 as u32)), v150, v56, 8u32);
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												if v157 {
													v195 = bsl_r(v156, add_r(v131, splat(1u32 as u32)), v131);
													(v130, v131, v132, v133) = (v156, v195, v154, v155);
													continue 'l40;
												} else {
													(v136, v137) = (v155, v154);
													break 'b52;
												}
											} else {
												(v136, v137) = (v133, v132);
												break 'b52;
											}
										} else {
											(v136, v137) = (v133, v132);
											break 'b52;
										}
									}
									v138 = bic_r(v76, v136);
									v139 = any(&v138);
									if v139 {
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v138, a1, add_r(v68, splat(8u32 as u32)), v70, v37, 4u32);
										v200 = bsl_r(v138, v68, v137);
										v201 = orr_r(v136, v138);
										(v60, v61) = (v201, v200);
										break 'b8;
									} else {
										(v60, v61) = (v136, v137);
										break 'b8;
									}
								}
							}
						}
					} else {
						(v60, v61) = (v75, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v60, v61) = (v8, splat(v11 as u32));
					break 'b8;
				}
			}
			v62 = bic_r(v3, v60);
			v63 = any(&v62);
			if v63 {
				'b17: {
					v204 = fla(cx.fp as u64 + 8448, 216);
					v205 = (l64(a0)[first(&v62)] as u64);
					v207 = eq64(a0, splat64(v205 as u64));
					v208 = bic_r(v62, v207);
					v209 = any(&v208);
					if v209 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a0);
						v213 = fla(cx.fp as u64 + 33280, 216);
						cpy(at((cx.fp as u64 + 8448), iota(0), 216), at((cx.fp as u64 + 33280), iota(0), 216), &v62, 216);
						break 'b17;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, v205);
						v217 = fla(cx.fp as u64 + 33280, 216);
						cpy(at((cx.fp as u64 + 8448), iota(0), 216), at((cx.fp as u64 + 33280), iota(0), 216), &v62, 216);
						break 'b17;
					}
				}
				v221 = ld_u32(((cx.fp as u64 + 8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
				v223 = cgt_r(v221, splat(1u32 as u32));
				v224 = bic_r(v62, v223);
				v225 = bsl_r(v224, splat(1u32 as u32), v221);
				v226 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, 112u32, 8u32);
				v227 = mul_r(splat(136u32 as u32), v41);
				v228 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v227, 8u32);
				v229 = mul_r(splat(200u32 as u32), v225);
				v230 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v229, 8u32);
				v231 = ceq_r(v226, splat(4294967295u32 as u32));
				v233 = orr_r(v231, ceq_r(v228, splat(4294967295u32 as u32)));
				v236 = orr_r(v233, ceq_r(v230, splat(4294967295u32 as u32)));
				v237 = and_r(v62, v236);
				v238 = bsl_r(v237, splat(4294967295u32 as u32), v61);
				v239 = orr_r(v60, v237);
				v240 = bic_r(v62, v239);
				v241 = any(&v240);
				if v241 {
					(v245, v246) = (v240, splat(0u32 as u32));
					'l25: loop {
						'b37: {
							v247 = any(&v245);
							if v247 {
								v250 = clt_r(v246, splat(112u32 as u32));
								v251 = and_r(v245, v250);
								v252 = any(&v251);
								if v252 {
									v255 = add_r(v226, v246);
									{ let i = words1(v255); stj_u32(v251, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v252 {
										v262 = bsl_r(v251, add_r(v246, splat(4u32 as u32)), v246);
										(v245, v246) = (v251, v262);
										continue 'l25;
									} else {
										(v265, v266) = (v240, splat(0u32 as u32));
										break 'b37;
									}
								} else {
									(v265, v266) = (v240, splat(0u32 as u32));
									break 'b37;
								}
							} else {
								(v265, v266) = (v240, splat(0u32 as u32));
								break 'b37;
							}
						}
						'l37: loop {
							'b49: {
								v267 = any(&v265);
								if v267 {
									v270 = clt_r(v266, v227);
									v271 = and_r(v265, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v228, v266);
										{ let i = words1(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v266, splat(4u32 as u32)), v266);
											(v265, v266) = (v271, v282);
											continue 'l37;
										} else {
											(v285, v286) = (v240, splat(0u32 as u32));
											break 'b49;
										}
									} else {
										(v285, v286) = (v240, splat(0u32 as u32));
										break 'b49;
									}
								} else {
									(v285, v286) = (v240, splat(0u32 as u32));
									break 'b49;
								}
							}
							'l49: loop {
								'b63: {
									v287 = any(&v285);
									if v287 {
										v307 = clt_r(v286, v229);
										v308 = and_r(v285, v307);
										v309 = any(&v308);
										if v309 {
											v312 = add_r(v230, v286);
											{ let i = words1(v312); stj_u32(v308, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v309 {
												v319 = bsl_r(v308, add_r(v286, splat(4u32 as u32)), v286);
												(v285, v286) = (v308, v319);
												continue 'l49;
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									} else {
										break 'b63;
									}
								}
								v290 = clt_r(v37, splat(8u32 as u32));
								v291 = bic_r(v240, v290);
								v292 = bsl_r(v291, splat(8u32 as u32), v37);
								v293 = add_r(v226, splat(0u32 as u32));
								{ let i = words1(v293); stj_u32(v240, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v297 = add_r(v226, splat(4u32 as u32));
								{ let i = words1(v297); stj_u32(v240, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v301 = add_r(v226, splat(8u32 as u32));
								{ let i = words1(v301); stj_u32(v240, v292, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v322, v323) = (v240, splat(0u32 as u32));
								'l68: loop {
									'b80: {
										v324 = any(&v322);
										if v324 {
											v327 = clt_r(v323, v292);
											v328 = and_r(v322, v327);
											v329 = any(&v328);
											if v329 {
												v334 = add64(add64(splat64(a1 as u64), cat_w(v226, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
												v337 = add64(v334, cat_w(mul_r(splat(2u32 as u32), v323), R([vdupq_n_u32(0); 1])));
												v338 = lda_u64(v34, v328);
												v342 = lda_u8(add64(v338, cat_w(add_r(splat(48u32 as u32), v323), R([vdupq_n_u32(0); 1]))), v328);
												sta_u16(v337, v328, v342);
												v345 = bic_r(v328, v239);
												v346 = any(&v345);
												if v346 {
													v350 = bsl_r(v345, add_r(v323, splat(1u32 as u32)), v323);
													(v322, v323) = (v345, v350);
													continue 'l68;
												} else {
													(v353, v354) = (v240, splat(0u32 as u32));
													break 'b80;
												}
											} else {
												(v353, v354) = (v240, splat(0u32 as u32));
												break 'b80;
											}
										} else {
											(v353, v354) = (v240, splat(0u32 as u32));
											break 'b80;
										}
									}
									'l80: loop {
										'b89: {
											v355 = any(&v353);
											if v355 {
												v368 = clt_r(v354, v221);
												v369 = and_r(v353, v368);
												v370 = any(&v369);
												if v370 {
													v375 = add_r(add_r(v230, mul_r(v354, splat(200u32 as u32))), splat(0u32 as u32));
													v377 = add64(splat64(a1 as u64), cat_w(v375, R([vdupq_n_u32(0); 1])));
													v378 = lda_u64(v34, v369);
													v379 = i88cb842b4a7a3b0a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v369, v378, v354);
													{ let i = words1(v375); stj_u32(v369, v379, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = bic_r(v369, v239);
													v382 = any(&v381);
													if v382 {
														v386 = bsl_r(v381, add_r(v354, splat(1u32 as u32)), v354);
														(v353, v354) = (v381, v386);
														continue 'l80;
													} else {
														break 'b89;
													}
												} else {
													break 'b89;
												}
											} else {
												break 'b89;
											}
										}
										v357 = add_r(v226, splat(12u32 as u32));
										{ let i = words1(v357); stj_u32(v240, v221, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(32u32 as u32)), v228, v37, 8u32);
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(40u32 as u32)), v230, v221, 8u32);
										v365 = bsl_r(v240, v226, v238);
										v52 = v365;
										break 'b5;
									}
								}
							}
						}
					}
				} else {
					v52 = v238;
					break 'b5;
				}
			} else {
				v52 = v61;
				break 'b5;
			}
		} else {
			v50 = ide4ebf2710dd0699(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v28, a1, a2, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i157d8000cbf044be(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v28: R<2>;
	let mut v34: R<1>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i158a9c1abb55354c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v7 = fla(cx.fp as u64 + 6912, 368);
		v8 = fla(cx.fp as u64 + 18688, 368);
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			i0fd7b0dc4b7c3014(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v16 = fla(cx.fp as u64 + 60416, 368);
			cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
			break 'b3;
		} else {
			i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v9, a1);
			v20 = fla(cx.fp as u64 + 60416, 368);
			cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v0, 368);
	v24 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v26 = fla(cx.fp as u64 + 7088, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 7208, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 7192, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 7200, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v0, 368);
	return ;
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15a97aab7fbe6e33(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v35 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v36 = i0a177f44eb322342(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v35);
			v38 = ceq_r(v36, splat(4294967295u32 as u32));
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				v46 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v39, a0, v35, v36, a4);
				v47 = bsl_w(v39, v46, splat64((0i64 as i64) as u64));
				v44 = v47;
				break 'b5;
			} else {
				v44 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v42 = ice23152ffbd0d3fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

