//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d669acd6b841bc7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v188: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73728);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 38144, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 41472, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v95, 104);
				v166 = fla(cx.fp as u64 + 44800, 360);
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
					i5b8355b32244959c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v95, 360);
					break 'b19;
				} else {
					ia1804b4e80325550(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v150, v167, v136, v176);
					v188 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v95, 360);
					break 'b19;
				}
			}
			ib3d91ccfcffbafa0(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v166, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d6ee31ad92dade7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i44436f027fb0c6ff(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v10;
}

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d97610481e03b40(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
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
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v58: R<1>;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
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
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, splat(a5 as u32));
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a0, splat(a1 as u32), a2, v30);
							v47 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a3, a4, v30);
							v49 = ne64(v46, v47);
							v50 = and_r(v42, v49);
							v51 = bsl_r(v50, splat(if false { u32::MAX } else { 0 }), v31);
							v52 = orr_r(v32, v50);
							v53 = bic_r(v42, v52);
							v54 = any(&v53);
							if v54 {
								v58 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v53, v58, v51, v52);
								continue 'l3;
							} else {
								(v35, v36) = (v52, v51);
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
			v25 = i1c25f204eba4d1d7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `cands_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7da518f62a53f11b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = fla(cx.fp as u64 + 5888, 24);
	v8 = lda_u32(a1, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 5892, 24);
	v11 = add64(a1, splat64(4u64 as u64));
	v12 = lda_u32(v11, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v12, |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = lda_u32(a1, v0);
	v16 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v15);
	{ let i = words1(iota(0)); stj_u32(v0, v16, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 5900, 24);
	v19 = lda_u32(v11, v0);
	v20 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, v20, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = lda_u32(v11, v0);
	(v24, v25, v26) = (v0, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v45 = cne_r(v25, splat(4294967295u32 as u32));
				v46 = v45;
				v47 = and_r(v24, v46);
				v48 = lda_u32(a1, v47);
				v51 = and_r(v45, cne_r(v25, v48));
				v52 = and_r(v24, v51);
				v53 = any(&v52);
				if v53 {
					'b11: {
						v56 = fla(cx.fp as u64 + 7168, 80);
						v57 = fla(cx.fp as u64 + 9728, 80);
						v58 = (l64(a0)[first(&v52)] as u64);
						v60 = eq64(a0, splat64(v58 as u64));
						v61 = bic_r(v52, v60);
						v62 = any(&v61);
						if v62 {
							i410364107f662e32(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v25);
							v66 = fla(cx.fp as u64 + 22016, 80);
							cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v52, 80);
							break 'b11;
						} else {
							i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v58, v25);
							v70 = fla(cx.fp as u64 + 22016, 80);
							cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v52, 80);
							break 'b11;
						}
					}
					cpy(at((cx.fp as u64 + 7168), iota(0), 80), at((cx.fp as u64 + 9728), iota(0), 80), &v52, 80);
					v74 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v56);
					v76 = bsl_r(v52, add_r(v26, v74), v26);
					v77 = fla(cx.fp as u64 + 7220, 80);
					v78 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v79 = bsl_r(v52, v78, v25);
					(v24, v25, v26) = (v52, v79, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v29 = fla(cx.fp as u64 + 5908, 24);
			v30 = lda_u32(a1, v0);
			v31 = ceq_r(v30, splat(4294967295u32 as u32));
			v32 = v31;
			v33 = bic_r(v0, v32);
			v34 = lda_u32(a1, v33);
			{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v31, cne_r(v25, v34)), splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v38 = fla(cx.fp as u64 + 5904, 24);
			v39 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v40);
			v43 = any(&v41);
			if v43 {
				v81 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v82 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v84 = cgt_r(v81, v82);
				v85 = and_r(v41, v84);
				v86 = bic_r(v41, v84);
				v87 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v88 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v89 = bsl_r(v86, v88, v87);
				v92 = v89;
				break 'b12;
			} else {
				v92 = splat(v4 as u32);
				break 'b12;
			}
		}
		v93 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v94 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v42, add_r(sub_r(v93, v94), v26), v92), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 12288, 24);
		cpy(at((cx.fp as u64 + 12288), iota(0), 24), at((cx.fp as u64 + 5888), iota(0), 24), &v0, 24);
		return ;
	}
}

/// `ch_projects`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7db1a49186c12eb7(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	let mut v24: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v39: u32;
	let mut v43: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v58: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v67: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: bool;
	let mut v75: R<1>;
	let mut v87: R<1>;
	let mut v92: u32;
	let mut v93: bool;
	let mut v79: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v212: u32;
	let mut v116: bool;
	let mut v105: bool;
	let mut v106: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v118: u32;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v203: u32;
	let mut v142: bool;
	let mut v138: bool;
	let mut v145: bool;
	let mut v148: bool;
	let mut v139: R<1>;
	let mut v198: bool;
	let mut v199: R<1>;
	let mut v126: R<1>;
	let mut v127: u32;
	let mut v128: bool;
	let mut v132: u32;
	let mut v135: u32;
	let mut v136: bool;
	let mut v155: u32;
	let mut v159: u32;
	let mut v161: bool;
	let mut v164: bool;
	let mut v169: u32;
	let mut v173: u32;
	let mut v175: bool;
	let mut v178: bool;
	let mut v179: bool;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: u32;
	let mut v187: bool;
	let mut v191: bool;
	let mut v194: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v19 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = a1.wrapping_add(48u32);
		v21 = (0u32 < v19);
		if v21 {
			(v23, v24) = (v20, 0u32);
			'l3: loop {
				v28 = (((a0.wrapping_add(((v23.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v23.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v28))));
				v33 = any(&v3);
				if v33 {
					v43 = v24.wrapping_add(1u32);
					if v33 {
						if ((v43 < v19)) {
							(v23, v24) = (v32, v43);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = v20;
			break 'b4;
		}
	}
	'b12: {
		v39 = (((a0.wrapping_add(((v35.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v21 {
			(v51, v52, v53, v54, v55) = (v3, v20, v15, v10, 0u32);
			'l11: loop {
				'b19: {
					v58 = (((base_on(&v51, (a0.wrapping_add(((v52 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v62 = (((base_on(&v51, (a0.wrapping_add(((v52.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v63 = any(&v51);
					if v63 {
						if ((0u32 < v62)) {
							(v72, v73, v74, v75) = (v51, 0u32, v53, v54);
							'l20: loop {
								'b37: {
									'b29: {
										v79 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v73))));
										v81 = a0.wrapping_add(((v79 as u64)));
										v82 = (((base_on(&v72, (v81 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v82 == 6u32)) {
											'b32: {
												if ((v58 == 1u32)) {
													break 'b32;
												} else {
													if ((v58 == 2u32)) {
														break 'b32;
													} else {
														break 'b29;
													}
												}
											}
											v105 = if any(&v72) { true } else { v74 };
											v106 = orr_r(v75, v72);
											(v100, v101) = (v106, v105);
											break 'b37;
										} else {
											break 'b29;
										}
									}
									v116 = any(&v72);
									if v116 {
										v118 = (((v81 as u64)) as *const u32).read_unaligned();
										if ((v118 != 1u32)) {
											(v100, v101) = (v75, v74);
											break 'b37;
										} else {
											if v116 {
												'b52: {
													if v116 {
														'b53: {
															v142 = (0u32 < v39);
															if v142 {
																v145 = if any(&v72) { true } else { v142 };
																v148 = v145;
																break 'b53;
															} else {
																v148 = v142;
																break 'b53;
															}
														}
														if v148 {
															(v126, v127, v128) = (v72, 0u32, false);
															'l58: loop {
																'b61: {
																	v132 = v35.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v127))));
																	v135 = (((base_on(&v126, (a0.wrapping_add(((v132 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v136 = (v135 == 2u32);
																	if v136 {
																		v155 = (((base_on(&v126, (a0.wrapping_add(((v132.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v159 = (((base_on(&v126, (a0.wrapping_add(((v79.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v161 = if any(&v126) { ((v155 == v159)) } else { v136 };
																		v164 = v161;
																		break 'b61;
																	} else {
																		v164 = v136;
																		break 'b61;
																	}
																}
																'b64: {
																	if v164 {
																		v169 = (((base_on(&v126, (a0.wrapping_add(((v132.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v173 = (((base_on(&v126, (a0.wrapping_add(((v79.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v175 = if any(&v126) { ((v169 == v173)) } else { v164 };
																		v178 = v175;
																		break 'b64;
																	} else {
																		v178 = v164;
																		break 'b64;
																	}
																}
																v179 = if any(&v126) { v178 } else { v128 };
																v180 = bic_r(v126, v75);
																v181 = any(&v180);
																if v181 {
																	v184 = if any(&v180) { v127.wrapping_add(1u32) } else { v127 };
																	if v181 {
																		'b71: {
																			v187 = (v184 < v39);
																			if v187 {
																				v191 = if any(&v180) { ((!v179)) } else { v187 };
																				v194 = v191;
																				break 'b71;
																			} else {
																				v194 = v187;
																				break 'b71;
																			}
																		}
																		if v194 {
																			(v126, v127, v128) = (v180, v184, v179);
																			continue 'l58;
																		} else {
																			v138 = v179;
																			break 'b52;
																		}
																	} else {
																		v138 = v179;
																		break 'b52;
																	}
																} else {
																	v138 = v179;
																	break 'b52;
																}
															}
														} else {
															v138 = false;
															break 'b52;
														}
													} else {
														v138 = false;
														break 'b52;
													}
												}
												v139 = bic_r(v72, v75);
												if ((!v138)) {
													v198 = if any(&v139) { true } else { v74 };
													v199 = orr_r(v75, v139);
													(v100, v101) = (v199, v198);
													break 'b37;
												} else {
													(v100, v101) = (v75, v74);
													break 'b37;
												}
											} else {
												(v100, v101) = (v75, v74);
												break 'b37;
											}
										}
									} else {
										(v100, v101) = (v75, v74);
										break 'b37;
									}
								}
								v102 = bic_r(v72, v100);
								v103 = any(&v102);
								if v103 {
									v203 = if any(&v102) { v73.wrapping_add(1u32) } else { v73 };
									if v103 {
										if ((v203 < v62)) {
											(v72, v73, v74, v75) = (v102, v203, v101, v100);
											continue 'l20;
										} else {
											(v85, v86) = (v100, v101);
											break 'b19;
										}
									} else {
										(v85, v86) = (v100, v101);
										break 'b19;
									}
								} else {
									(v85, v86) = (v100, v101);
									break 'b19;
								}
							}
						} else {
							(v85, v86) = (v54, v53);
							break 'b19;
						}
					} else {
						(v85, v86) = (v54, v53);
						break 'b19;
					}
				}
				v87 = bic_r(v51, v85);
				v92 = if any(&v87) { v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62)))) } else { v52 };
				v93 = any(&v87);
				if v93 {
					v212 = if any(&v87) { v55.wrapping_add(1u32) } else { v55 };
					if v93 {
						if ((v212 < v19)) {
							(v51, v52, v53, v54, v55) = (v87, v92, v86, v85, v212);
							continue 'l11;
						} else {
							(v65, v66) = (v85, v86);
							break 'b12;
						}
					} else {
						(v65, v66) = (v85, v86);
						break 'b12;
					}
				} else {
					(v65, v66) = (v85, v86);
					break 'b12;
				}
			}
		} else {
			(v65, v66) = (v10, v15);
			break 'b12;
		}
	}
	v67 = bic_r(v3, v65);
	return (if any(&v67) { false } else { v66 });
}

/// `state_serves`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dbaa6dede065944(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u64, a3: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	'b5: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			if ((a3 == 0u32)) {
				v21 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			} else {
				(v25, v26, v27, v28) = (v2, splat(a1 as u32), splat(if v9 { u32::MAX } else { 0 }), v7);
				'l6: loop {
					'b11: {
						v29 = any(&v25);
						if v29 {
							v35 = cne_r(v26, splat(4294967295u32 as u32));
							v36 = and_r(v25, v35);
							v37 = any(&v36);
							if v37 {
								'b14: {
									v40 = fla(cx.fp as u64 + 6656, 80);
									v41 = fla(cx.fp as u64 + 9216, 80);
									v42 = (l64(a0)[first(&v36)] as u64);
									v44 = eq64(a0, splat64(v42 as u64));
									v45 = bic_r(v36, v44);
									v46 = any(&v45);
									if v46 {
										i410364107f662e32(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v36, a0, v26);
										v50 = fla(cx.fp as u64 + 20992, 80);
										cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v36, 80);
										break 'b14;
									} else {
										i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v36, v42, v26);
										v54 = fla(cx.fp as u64 + 20992, 80);
										cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v36, 80);
										break 'b14;
									}
								}
								cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v36, 80);
								v58 = i3433602ef9d231b0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v36, v40, splat64(a2 as u64), splat(a3 as u32));
								v60 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
								v61 = and_r(v36, v60);
								v62 = bsl_r(v61, splat(if false { u32::MAX } else { 0 }), v27);
								v63 = orr_r(v28, v61);
								v64 = bic_r(v36, v63);
								v65 = fla(cx.fp as u64 + 6708, 80);
								v66 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
								v67 = bsl_r(v64, v66, v26);
								(v25, v26, v27, v28) = (v64, v67, v62, v63);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v31 = bic_r(v2, v28);
					v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
					v21 = v32;
					break 'b5;
				}
			}
		} else {
			v19 = i98e1b111b1739b40(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, a3);
			v21 = v19;
			break 'b5;
		}
	}
	return v21;
}

/// `wv_xown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de72f50cbc9698a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a0, splat64(184u64 as u64));
				v19 = lda_u64(v18, v0);
				v20 = add64(a0, splat64(176u64 as u64));
				v21 = lda_u64(v20, v0);
				v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
				v26 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v19, v25);
				v27 = ceq_r(v26, splat(4294967295u32 as u32));
				v28 = v27;
				v29 = bic_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v36 = lda_u64(v20, v29);
					v40 = lda_u32(add64(v36, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v29);
					v44 = bsl_r(v29, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v27);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v27;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = bic_r(v0, v48);
			v50 = any(&v49);
			if v50 {
				v52 = lda_u64(v18, v49);
				v54 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v49, v52, add64(a0, splat64(208u64 as u64)), v26);
				v56 = bsl_r(v49, cne_r(v54, splat(4294967295u32 as u32)), v47);
				v34 = v56;
				break 'b5;
			} else {
				v34 = v47;
				break 'b5;
			}
		} else {
			v32 = i872eebced8e001cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dfc382bb9a0031d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v7: R<1>;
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
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	'b5: {
		v7 = k;
		v19 = (l64(a0)[first(&v7)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v7, v21);
		v23 = (l64(a3)[first(&v7)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v7, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = fla(cx.fp as u64 + 7424, 216);
				v31 = fla(cx.fp as u64 + 14336, 216);
				v32 = any(&v22);
				if v32 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, a1, a2, true);
					v39 = fla(cx.fp as u64 + 60416, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v7, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, v19, a1, a2, true);
					v43 = fla(cx.fp as u64 + 60416, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v7, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v7, 216);
				v47 = fla(cx.fp as u64 + 21248, 64);
				v48 = a1.wrapping_add(4u64);
				v49 = (((v48 as u64)) as *const u32).read_unaligned();
				v50 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, splat(v49 as u32));
				v51 = fla(cx.fp as u64 + 7636, 216);
				v52 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v53 = fla(cx.fp as u64 + 23296, 64);
				v54 = (l64(v50)[first(&v7)] as u64);
				v56 = eq64(v50, splat64(v54 as u64));
				v57 = bic_r(v7, v56);
				v58 = any(&v57);
				if v58 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, v50, v52);
					v61 = fla(cx.fp as u64 + 43520, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v7, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, v54, v52);
					v65 = fla(cx.fp as u64 + 43520, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v7, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v7, 64);
			v69 = (((v48 as u64)) as *const u32).read_unaligned();
			v70 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, splat(v69 as u32));
			v71 = fla(cx.fp as u64 + 40448, 64);
			cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v7, 64);
			v73 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
			v75 = lda_u32(add64(v73, splat64(8u64 as u64)), v7);
			v77 = cne_r(v75, splat(0u32 as u32));
			v78 = and_r(v7, v77);
			v79 = bic_r(v7, v78);
			v80 = any(&v79);
			if v80 {
				'b14: {
					v82 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v79, 64);
					v84 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
					v86 = lda_u32(add64(v84, splat64(0u64 as u64)), v79);
					v87 = add64(v82, splat64(24u64 as u64));
					v88 = lda_u32(v87, v79);
					v90 = cge_r(v88, v86);
					v91 = and_r(v79, v90);
					v92 = bic_r(v79, v91);
					v93 = any(&v92);
					if v93 {
						v96 = mul_r(splat(16u32 as u32), v88);
						sta_u32(v87, v92, v96);
						v98 = add64(v82, splat64(28u64 as u64));
						v99 = lda_u32(v98, v92);
						sta_u32(v98, v92, eor_r(v99, splat(1u32 as u32)));
						v103 = bsl_r(v92, clt_r(v96, v86), splat(if false { u32::MAX } else { 0 }));
						v106 = v103;
						break 'b14;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v107 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					v108 = fla(cx.fp as u64 + 26112, 216);
					v109 = (l64(v30)[first(&v79)] as u64);
					v111 = eq64(v30, splat64(v109 as u64));
					v112 = bic_r(v79, v111);
					v113 = any(&v112);
					if v113 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v79, v30);
						v116 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v79, 216);
						break 'b17;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v79, v109);
						v120 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v79, 216);
						break 'b17;
					}
				}
				'b20: {
					v123 = ld_u32(((cx.fp as u64 + 26112)) as *const u8, iota(0), 216);
					v124 = fla(cx.fp as u64 + 33024, 216);
					if v113 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v79, v30);
						v127 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v79, 216);
						break 'b20;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v79, v109);
						v131 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v79, 216);
						break 'b20;
					}
				}
				'b23: {
					v135 = ld_u32(((cx.fp as u64 + 33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v136 = add_r(v123, v135);
					cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v79, 64);
					v138 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
					v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v79);
					v141 = mul_r(v136, v140);
					v142 = add64(v107, splat64(32u64 as u64));
					v143 = lda_u32(v142, v79);
					v145 = cge_r(v143, v141);
					v146 = and_r(v79, v145);
					v147 = bic_r(v79, v146);
					v148 = any(&v147);
					if v148 {
						v150 = mul_r(splat(16u32 as u32), v143);
						sta_u32(v142, v147, v150);
						v152 = add64(v107, splat64(36u64 as u64));
						v153 = lda_u32(v152, v147);
						sta_u32(v152, v147, eor_r(v153, splat(1u32 as u32)));
						v157 = bsl_r(v147, clt_r(v150, v141), splat(if false { u32::MAX } else { 0 }));
						v160 = v157;
						break 'b23;
					} else {
						v160 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v162 = bsl_r(v79, orr_r(v106, v160), splat(if false { u32::MAX } else { 0 }));
				v36 = v162;
				break 'b5;
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = ib5fc89da84ff7edd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v19, a1, a2, v23, a4, a5);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e153874f1a21dc2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i63495a701097e9dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e1d94f5027e22ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_waits_on`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e3e093932b9def0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: bool, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v16: bool;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v147: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v143: R<1>;
	'b4: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35, v36) = (v4, splat(0u32 as u32), v12, splat(if v16 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = lda_u32(add64(a1, splat64(52u64 as u64)), v33);
						v47 = clt_r(v34, v45);
						v48 = and_r(v33, v47);
						v49 = any(&v48);
						if v49 {
							'b12: {
								v52 = ceq_r(v34, a2);
								v53 = v52;
								v54 = bic_r(v48, v53);
								if a4 {
									v61 = bsl_r(v54, eq64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v34, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
									v64 = v61;
									break 'b12;
								} else {
									v64 = splat(if a4 { u32::MAX } else { 0 });
									break 'b12;
								}
							}
							'b15: {
								v65 = orr_r(v52, v64);
								v66 = v65;
								v67 = bic_r(v48, v66);
								v68 = any(&v67);
								if v68 {
									v70 = i0bf2f15f21f64387(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a1, v34);
									v72 = bsl_r(v67, ceq_r(v70, R([vdupq_n_u32(0); 1])), v65);
									v75 = v72;
									break 'b15;
								} else {
									v75 = v65;
									break 'b15;
								}
							}
							'b20: {
								v76 = v75;
								v77 = and_r(v48, v76);
								v78 = bic_r(v48, v77);
								v79 = bic_r(v78, v35);
								v80 = any(&v79);
								if v80 {
									'b21: {
										v82 = a5;
										v83 = and_r(v79, v82);
										v84 = any(&v83);
										if v84 {
											v92 = ie73b6128039863da(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v83, a0, a1, v34);
											v94 = eq64(v92, a6);
											v95 = and_r(v83, v94);
											v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v36);
											v97 = orr_r(v35, v95);
											v98 = bic_r(v83, v77);
											v99 = bic_r(v98, v97);
											v100 = orr_r(v77, v99);
											(v103, v104, v105) = (v100, v97, v96);
											break 'b21;
										} else {
											(v103, v104, v105) = (v77, v35, v36);
											break 'b21;
										}
									}
									v106 = bic_r(v79, v103);
									v107 = bic_r(v106, v104);
									v108 = any(&v107);
									if v108 {
										v110 = i0e61412bf5ac12ff(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v107, a0, a1, v34);
										(v113, v114, v115, v116) = (v107, splat(0u32 as u32), v105, v104);
										'l26: loop {
											v117 = any(&v113);
											if v117 {
												v120 = clt_r(v114, v110);
												v121 = and_r(v113, v120);
												v122 = any(&v121);
												if v122 {
													v125 = fla(cx.fp as u64 + 11008, 8);
													v126 = (words1(v114)[first(&v121)] as u32);
													v127 = ia320f85c5eb779fe(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v121, a0, a1, v34, v126, v125);
													v128 = ceq_r(v127, splat(1u32 as u32));
													v129 = v128;
													v130 = and_r(v121, v129);
													v131 = ld64n((cx.fp as u64 + 11008) as u64);
													v134 = and_r(v128, eq64(v131, a6));
													v135 = and_r(v121, v134);
													v136 = bsl_r(v135, splat(if true { u32::MAX } else { 0 }), v115);
													v137 = orr_r(v116, v135);
													v138 = bic_r(v121, v137);
													v139 = any(&v138);
													if v139 {
														v143 = bsl_r(v138, add_r(v114, splat(1u32 as u32)), v114);
														(v113, v114, v115, v116) = (v138, v143, v136, v137);
														continue 'l26;
													} else {
														(v87, v88) = (v137, v136);
														break 'b20;
													}
												} else {
													(v87, v88) = (v116, v115);
													break 'b20;
												}
											} else {
												(v87, v88) = (v116, v115);
												break 'b20;
											}
										}
									} else {
										(v87, v88) = (v104, v105);
										break 'b20;
									}
								} else {
									(v87, v88) = (v35, v36);
									break 'b20;
								}
							}
							v89 = bic_r(v48, v87);
							v90 = any(&v89);
							if v90 {
								v147 = bsl_r(v89, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v89, v147, v87, v88);
								continue 'l3;
							} else {
								(v39, v40) = (v87, v88);
								break 'b9;
							}
						} else {
							(v39, v40) = (v35, v36);
							break 'b9;
						}
					} else {
						(v39, v40) = (v35, v36);
						break 'b9;
					}
				}
				v41 = bic_r(v4, v39);
				v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = icefa33af0246db63(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, a2, a3, a4, a5, a6);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e60d33c6795ba9a(cx: Cx) {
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
	i323ba5f719750bb5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6da63c492acce0(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9a1fe775a52a1f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea35cea991d5f5d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v143: i64;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = ie272f84e00135f51(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v26, a2, 0u32);
		v54 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v26, a2, 1u32);
		v55 = i72f03490de9fecd9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v53, v54);
		v56 = i5c51590df517f398(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v53, v54, true, (0i64 as i64), (0i64 as i64));
		(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v50, v56, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v70 = any(&v59);
				if v70 {
					v79 = cne_r(v60, splat(4294967295u32 as u32));
					v80 = and_r(v59, v79);
					v81 = any(&v80);
					if v81 {
						'b13: {
							v84 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v80, a0, v28, v60, 2u32);
							v85 = bsl_w(v80, v84, v61);
							v86 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v80, a0, v28, v60, 3u32);
							v87 = bsl_w(v80, v86, v62);
							v88 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v63);
							v89 = i51ddf739ab192d69(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v80, a0, v53, v54, v85, v87);
							v91 = bsl_r(v80, add_r(v64, splat(1u32 as u32)), v64);
							v93 = bsl_r(v80, add_r(v65, v89), v65);
							v94 = cgt_r(v89, splat(16u32 as u32));
							v97 = and_r(v94, ceq_r(v66, splat(0u32 as u32)));
							v98 = and_r(v80, v97);
							v99 = bsl_r(v98, splat(2u32 as u32), v66);
							v100 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v80, a0, v28, v60, 4u32);
							v102 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
							v104 = bsl_w(v80, splat64(((v102 as i64)) as u64), v67);
							v106 = eq64(v100, v104);
							v107 = and_r(v80, v106);
							v108 = bic_r(v80, v107);
							v109 = bic_r(v108, v49);
							v110 = any(&v109);
							if v110 {
								v114 = bsl_r(v109, add_r(v68, splat(1u32 as u32)), v68);
								v115 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v109, a0, v28, v60, 5u32);
								v116 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v109, splat64(a1 as u64), v115, v89);
								v118 = ceq_r(v116, splat(4294967295u32 as u32));
								v119 = and_r(v109, v118);
								v120 = bic_r(v109, v118);
								v122 = bsl_r(v119, add_r(v69, splat(1u32 as u32)), v69);
								v123 = ceq_r(v55, R([vdupq_n_u32(0); 1]));
								v125 = and_r(v123, cne_r(v116, splat(6u32 as u32)));
								v128 = and_r(v125, ceq_r(v99, splat(0u32 as u32)));
								v129 = and_r(v120, v128);
								v130 = bsl_r(v129, splat(3u32 as u32), v99);
								(v133, v134, v135) = (v130, v114, v122);
								break 'b13;
							} else {
								(v133, v134, v135) = (v99, v68, v69);
								break 'b13;
							}
						}
						v136 = bic_r(v80, v49);
						v137 = any(&v136);
						if v137 {
							v139 = i33edcf280363921d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v136, a0, v53, v54, v88, v85, v87);
							v140 = bsl_r(v136, v139, v60);
							(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v136, v140, v85, v87, v88, v91, v93, v133, v104, v134, v135);
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76) = (v91, v133, v93, v134, v135);
							break 'b8;
						}
					} else {
						(v72, v73, v74, v75, v76) = (v64, v66, v65, v68, v69);
						break 'b8;
					}
				} else {
					(v72, v73, v74, v75, v76) = (v64, v66, v65, v68, v69);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v143 = ((-1i64 as i32) as i64);
					v144 = i66fcf4369557789d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v53, v54, v143, v143);
					v146 = cgt_r(v72, splat(64u32 as u32));
					v147 = and_r(v50, v146);
					v148 = bic_r(v50, v146);
					v149 = bsl_r(v147, splat(1u32 as u32), v73);
					v150 = cgt_r(v144, splat(16u32 as u32));
					v153 = and_r(v150, ceq_r(v149, splat(0u32 as u32)));
					v154 = and_r(v148, v153);
					v155 = bsl_r(v154, splat(2u32 as u32), v149);
					v157 = cne_r(v155, splat(0u32 as u32));
					v158 = and_r(v50, v157);
					v159 = any(&v158);
					if v159 {
						{ let i = words1(v42); stj_u32(v158, v155, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v163 = orr_r(v49, v158);
						v166 = v163;
						break 'b18;
					} else {
						v166 = v49;
						break 'b18;
					}
				}
				v167 = bic_r(v50, v166);
				v168 = any(&v167);
				if v168 {
					v170 = v55;
					v171 = bic_r(v167, v170);
					v173 = add_r(v72, bsl_r(v171, splat(1u32 as u32), splat(0u32 as u32)));
					v176 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v173, splat(1u32 as u32))));
					{ let i = words1(v30); stj_u32(v167, add_r(v176, mul_r(splat(4u32 as u32), add_r(v74, v144))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v34); stj_u32(v167, bsl_r(v171, add_r(splat(2u32 as u32), v75), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v38); stj_u32(v167, orr_r(v173, R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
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

/// `k0_pass_keep_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eb48201f353bd4a(cx: Cx) {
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
	if5d070691cacf77c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ee137557dce0a91(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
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
	v15 = i581383647c9da90c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, a2);
	v16 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 2u32);
	v17 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 3u32);
	v18 = ie3d95bb63b71a743(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, v16, v17);
	return v18;
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ee7e9065d96ec95(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v324: R<1>;
	let mut v325: R<2>;
	let mut v326: u64;
	let mut v327: R<1>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: u64;
	let mut v332: u64;
	v36 = k;
	v75 = (l64(a3)[first(&v36)] as u64);
	v77 = eq64(a3, splat64(v75 as u64));
	v78 = bic_r(v36, v77);
	v79 = any(&v78);
	if v79 {
		v81 = (cx.fp as u64 + 7936);
		v82 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v84 = (cx.fp as u64 + 37376);
		{ let f = [(v84 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v82 as u64) as *mut u8, 176); }
		{ let f = [(v82 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
		v87 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
		v89 = ceq_r(v87, splat(4294967295u32 as u32));
		v90 = and_r(v36, v89);
		v91 = bic_r(v36, v90);
		v92 = any(&v91);
		if v92 {
			'b7: {
				v96 = (words1(v87)[first(&v91)] as u32);
				v97 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v91, a5, a3, v96);
				v99 = lda_u32(add64(a3, splat64(12u64 as u64)), v91);
				v104 = bsl_w(v91, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v87, v99), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v106 = lda_u32(add64(a3, splat64(16u64 as u64)), v91);
				v110 = bsl_w(v91, add64(splat64(a2 as u64), cat_w(mul_r(v87, v106), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v116 = mul64(cat_w(mul_r(v87, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v118 = bsl_w(v91, add64(splat64(a4 as u64), v116), splat64(a4 as u64));
				v120 = bsl_w(v91, add64(splat64(a5 as u64), v116), splat64(a5 as u64));
				v123 = add_r(mul_r(sub_r(splat(a27 as u32), v97), splat(16u32 as u32)), a28);
				v124 = lda_u32(a3, v91);
				v129 = lda_u32(add64(v118, mul64(cat_w(add_r(splat(0u32 as u32), v124), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v91);
				v130 = cge_r(v123, v129);
				v131 = v130;
				v132 = bic_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v137 = lda_u32(add64(v120, splat64(360u64 as u64)), v132);
					v138 = cne_r(v137, splat(0u32 as u32));
					v139 = v138;
					v140 = bic_r(v132, v139);
					v142 = lda_u32(add64(v120, splat64(364u64 as u64)), v140);
					v145 = bsl_r(v132, orr_r(v138, cne_r(v142, splat(0u32 as u32))), v130);
					v148 = v145;
					break 'b7;
				} else {
					v148 = v130;
					break 'b7;
				}
			}
			v149 = v148;
			v150 = and_r(v91, v149);
			v151 = orr_r(v90, v150);
			v152 = bic_r(v91, v151);
			v153 = any(&v152);
			if v153 {
				'b12: {
					v155 = add64(v110, splat64(56u64 as u64));
					v156 = lda_u32(v155, v152);
					v160 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v161 = and_r(v152, v160);
					v162 = any(&v161);
					if v162 {
						v165 = add64(v104, splat64(8u64 as u64));
						v166 = lda_u32(v165, v161);
						v167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v166);
						v169 = lda_u64(add64(v110, splat64(8u64 as u64)), v161);
						v171 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, (lo::<1, 2>(v169)));
						v172 = (l64(v167)[first(&v161)] as u64);
						v173 = (l64(v171)[first(&v161)] as u64);
						ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v172, v173);
						v175 = lda_u32(v165, v161);
						v176 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v175);
						v177 = (((v81 as u64)) as *const u64).read_unaligned();
						v178 = lda_u32(v165, v161);
						v179 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v177, v178);
						v181 = lda_u64(add64(v179, splat64(24u64 as u64)), v161);
						v182 = (l64(v176)[first(&v161)] as u64);
						v183 = (l64(v181)[first(&v161)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v182, v183);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v187 = lda_u32(v155, v152);
				v191 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v192 = and_r(v152, v191);
				v193 = any(&v192);
				if v193 {
					v195 = add64(v104, splat64(16u64 as u64));
					v196 = lda_u32(v195, v192);
					v197 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v196);
					sta_u32(add64(v197, splat64(344u64 as u64)), v192, splat(1u32 as u32));
					v200 = lda_u32(v195, v192);
					v201 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v200);
					sta_u32(add64(v201, splat64(348u64 as u64)), v192, splat(0u32 as u32));
					v204 = lda_u32(v195, v192);
					v205 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v204);
					sta_u32(add64(v205, splat64(352u64 as u64)), v192, splat(0u32 as u32));
					v208 = lda_u32(v195, v192);
					v209 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v208);
					sta_u32(add64(v209, splat64(356u64 as u64)), v192, splat(0u32 as u32));
					v212 = lda_u32(v195, v192);
					v213 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v212);
					sta_u32(add64(v213, splat64(360u64 as u64)), v192, splat(0u32 as u32));
					v216 = lda_u32(v195, v192);
					v217 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v216);
					sta_u32(add64(v217, splat64(364u64 as u64)), v192, splat(0u32 as u32));
					v220 = lda_u32(v195, v192);
					v221 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v220);
					sta_u32(add64(v221, splat64(368u64 as u64)), v192, splat(0u32 as u32));
					v224 = lda_u32(v195, v192);
					v225 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v224);
					sta_u32(add64(v225, splat64(372u64 as u64)), v192, splat(0u32 as u32));
					v228 = lda_u32(v195, v192);
					v229 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v228);
					sta_u32(add64(v229, splat64(376u64 as u64)), v192, splat(0u32 as u32));
					v232 = lda_u32(v195, v192);
					v233 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v232);
					sta_u32(add64(v233, splat64(380u64 as u64)), v192, splat(0u32 as u32));
					v236 = lda_u32(v195, v192);
					v237 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v236);
					sta_u32(add64(v237, splat64(384u64 as u64)), v192, splat(0u32 as u32));
					v240 = lda_u32(v195, v192);
					v241 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v240);
					sta_u32(add64(v241, splat64(388u64 as u64)), v192, splat(0u32 as u32));
					v244 = lda_u32(v195, v192);
					v245 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v244);
					sta_u32(add64(v245, splat64(392u64 as u64)), v192, splat(0u32 as u32));
					v248 = lda_u32(v195, v192);
					v249 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v248);
					sta_u32(add64(v249, splat64(396u64 as u64)), v192, splat(0u32 as u32));
					v252 = lda_u32(v195, v192);
					v253 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v252);
					sta_u32(add64(v253, splat64(400u64 as u64)), v192, splat(0u32 as u32));
					v256 = lda_u32(v195, v192);
					v257 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v256);
					sta_u32(add64(v257, splat64(404u64 as u64)), v192, splat(0u32 as u32));
					v260 = lda_u32(v195, v192);
					v261 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v260);
					sta_u32(add64(v261, splat64(408u64 as u64)), v192, splat(0u32 as u32));
					v264 = lda_u32(v195, v192);
					v265 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v264);
					sta_u32(add64(v265, splat64(412u64 as u64)), v192, splat(0u32 as u32));
					v268 = lda_u32(v195, v192);
					v269 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v268);
					sta_u32(add64(v269, splat64(416u64 as u64)), v192, splat(0u32 as u32));
					v272 = lda_u32(v195, v192);
					v273 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v272);
					sta_u32(add64(v273, splat64(420u64 as u64)), v192, splat(0u32 as u32));
					v276 = lda_u32(v195, v192);
					v277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v276);
					sta_u32(add64(v277, splat64(424u64 as u64)), v192, splat(0u32 as u32));
					v280 = lda_u32(v195, v192);
					v281 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v280);
					sta_u32(add64(v281, splat64(428u64 as u64)), v192, splat(0u32 as u32));
					v284 = lda_u32(v195, v192);
					v285 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v284);
					sta_u32(add64(v285, splat64(432u64 as u64)), v192, splat(0u32 as u32));
					v288 = lda_u32(v195, v192);
					v289 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v288);
					sta_u32(add64(v289, splat64(436u64 as u64)), v192, splat(0u32 as u32));
					v292 = lda_u32(v195, v192);
					v293 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v292);
					sta_u32(add64(v293, splat64(440u64 as u64)), v192, splat(0u32 as u32));
					v296 = lda_u32(v195, v192);
					v297 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v296);
					sta_u32(add64(v297, splat64(444u64 as u64)), v192, splat(0u32 as u32));
					v300 = lda_u32(v195, v192);
					v301 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v300);
					sta_u32(add64(v301, splat64(448u64 as u64)), v192, splat(0u32 as u32));
					v304 = lda_u32(v195, v192);
					v305 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v304);
					sta_u32(add64(v305, splat64(452u64 as u64)), v192, splat(0u32 as u32));
					v308 = lda_u32(v195, v192);
					v309 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v308);
					sta_u32(add64(v309, splat64(456u64 as u64)), v192, splat(0u32 as u32));
					v312 = lda_u32(v195, v192);
					v313 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v312);
					sta_u32(add64(v313, splat64(460u64 as u64)), v192, splat(0u32 as u32));
					v316 = lda_u32(v195, v192);
					v317 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v316);
					sta_u32(add64(v317, splat64(464u64 as u64)), v192, splat(0u32 as u32));
					v320 = lda_u32(v195, v192);
					v321 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v320);
					sta_u32(add64(v321, splat64(468u64 as u64)), v192, splat(0u32 as u32));
					v324 = lda_u32(v195, v192);
					v325 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v324);
					v326 = (((v81 as u64)) as *const u64).read_unaligned();
					v327 = lda_u32(v195, v192);
					v328 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v326, v327);
					v330 = lda_u64(add64(v328, splat64(24u64 as u64)), v192);
					v331 = (l64(v325)[first(&v192)] as u64);
					v332 = (l64(v330)[first(&v192)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v331, v332);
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
		i5c6f1bb8c01832e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v36, a0, a1, a2, v75, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f1844a86b64a491(cx: Cx, k: R<1>, a0: u64) {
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
							v57 = i8ab231f0b76c7a23(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, splat64(v21 as u64), v30, add64(v52, mul64(cat_w(v53, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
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
									v209 = i8ab231f0b76c7a23(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, splat64(v21 as u64), v174, add64(v204, mul64(cat_w(v205, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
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

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f7cab56413352e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_memo_counts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fbfc811e7c848d5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v55: u32;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v69: bool;
	let mut v115: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v109: R<1>;
	v1 = k;
	v10 = 0u32;
	if ((a4 >= 64u32)) {
		return ;
	} else {
		if ((0u32 < a3)) {
			(v28, v29, v30, v31, v32, v33, v34) = (0u32, v10, v10, v10, v10, v10, splat(v10 as u32));
			'l5: loop {
				'b8: {
					v35 = a1.wrapping_add(324u64);
					v36 = (((v35 as u64)) as *const u32).read_unaligned();
					v37 = if any(&v1) { v36 } else { v29 };
					v42 = if any(&v1) { 384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(v28).wrapping_add(3u32))) } else { v30 };
					v45 = (((a1.wrapping_add(((v42 as u64))) as u64)) as *const u32).read_unaligned();
					v46 = (((v35 as u64)) as *const u32).read_unaligned();
					v47 = if any(&v1) { v46 } else { v31 };
					v52 = if any(&v1) { 384u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_mul(v28).wrapping_add(0u32))) } else { v32 };
					v55 = (((a1.wrapping_add(((v52 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v45.wrapping_shr(28u32 as u32) != a5)) {
						(v61, v62) = (v33, v34);
						break 'b8;
					} else {
						if ((v55 == 4294967295u32)) {
							(v61, v62) = (v33, v34);
							break 'b8;
						} else {
							v69 = any(&v1);
							if v69 {
								'b21: {
									v72 = 336u32.wrapping_add(1704u32.wrapping_mul(v55));
									v74 = v72.wrapping_add(4u32.wrapping_mul(a4));
									v77 = a2.wrapping_add(((v74.wrapping_add(424u32) as u64)));
									v78 = (((v77 as u64)) as *const u32).read_unaligned();
									if ((v78 == 4294967295u32)) {
										v82 = if any(&v1) { v78 } else { v33 };
										v87 = v82;
										break 'b21;
									} else {
										v85 = if any(&v1) { v78.wrapping_add(1u32) } else { v33 };
										v87 = v85;
										break 'b21;
									}
								}
								(((v77 as u64)) as *mut u32).write_unaligned(v87);
								v89 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, splat64(a0 as u64), splat64(a1 as u64), splat(v28 as u32), a4);
								v91 = ceq_r(v89, R([vdupq_n_u32(0); 1]));
								v92 = and_r(v1, v91);
								v93 = any(&v92);
								if v93 {
									'b26: {
										v97 = a2.wrapping_add(((v74.wrapping_add(680u32) as u64)));
										v98 = (((v97 as u64)) as *const u32).read_unaligned();
										v99 = (v98 as u64);
										v102 = v99.wrapping_add(((((v45 & 268435455u32)) as u64)));
										if ((v102 > 4294967295u64)) {
											v106 = bsl_r(v92, splat(4294967295u32 as u32), v34);
											v111 = v106;
											break 'b26;
										} else {
											v109 = bsl_r(v92, splat(((v102 as u32)) as u32), v34);
											v111 = v109;
											break 'b26;
										}
									}
									(((v97 as u64)) as *mut u32).write_unaligned((words1(v111)[last(&v92)] as u32));
									(v61, v62) = (v87, v111);
									break 'b8;
								} else {
									(v61, v62) = (v87, v34);
									break 'b8;
								}
							} else {
								(v61, v62) = (v33, v34);
								break 'b8;
							}
						}
					}
				}
				v63 = any(&v1);
				if v63 {
					v115 = if any(&v1) { v28.wrapping_add(1u32) } else { v28 };
					if v63 {
						if ((v115 < a3)) {
							(v28, v29, v30, v31, v32, v33, v34) = (v115, v37, v42, v47, v52, v61, v62);
							continue 'l5;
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

/// `wv_pcol`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fcd29d7f4632195(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v79: u32;
	let mut v82: u32;
	let mut v83: u32;
	'b3: {
		v0 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 1]);
		v17 = (((a0.wrapping_add(260u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35, v36, v37, v38) = (v0, 0u32, v5, v5, v6, v5);
					'l6: loop {
						'b12: {
							v43 = if any(&v33) { v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v34)))) } else { v35 };
							v47 = (((base_on(&v33, (v19.wrapping_add(((v43.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v50 = (((base_on(&v33, (v19.wrapping_add(((v43 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v50 == 2u32)) {
								if ((((v47 & 255u32)) == v21)) {
									if ((((v47.wrapping_shr(16u32 as u32) & 255u32)) == a1)) {
										v69 = if any(&v33) { v34 } else { v36 };
										v70 = orr_r(v37, v33);
										(v73, v74) = (v70, v69);
										break 'b12;
									} else {
										(v73, v74) = (v37, v36);
										break 'b12;
									}
								} else {
									(v73, v74) = (v37, v36);
									break 'b12;
								}
							} else {
								(v73, v74) = (v37, v36);
								break 'b12;
							}
						}
						v75 = bic_r(v33, v73);
						v76 = any(&v75);
						if v76 {
							v79 = if any(&v75) { v34.wrapping_add(1u32) } else { v34 };
							if v76 {
								v82 = (((v27 as u64)) as *const u32).read_unaligned();
								v83 = if any(&v75) { v82 } else { v38 };
								if ((v79 < v83)) {
									(v33, v34, v35, v36, v37, v38) = (v75, v79, v43, v74, v73, v83);
									continue 'l6;
								} else {
									(v53, v54) = (v73, v74);
									break 'b7;
								}
							} else {
								(v53, v54) = (v73, v74);
								break 'b7;
							}
						} else {
							(v53, v54) = (v73, v74);
							break 'b7;
						}
					}
				} else {
					(v53, v54) = (v6, v5);
					break 'b7;
				}
			}
			v55 = bic_r(v0, v53);
			v56 = if any(&v55) { 4294967295u32 } else { v54 };
			v31 = v56;
			break 'b3;
		}
	}
	return v31;
}

