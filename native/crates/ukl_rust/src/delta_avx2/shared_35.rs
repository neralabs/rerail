//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `atom_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6dbedab3f6a9cc43(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: i32;
	let mut v27: i32;
	let mut v29: i32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v53: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v82: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = false;
		v17 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v21 = v17.wrapping_add(88u32);
		v24 = (((v21 & ((!0u32)))) as i32);
		v27 = (((v18.wrapping_add(((v21 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = v24.wrapping_add(v27.wrapping_mul((1i64 as i32)));
		v30 = (v29 as u32);
		v32 = ceq_r(a1, splat(0u32 as u32));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = iefec81c5030ed38a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, sub_r(a1, splat(1u32 as u32)));
			v38 = bsl_r(v33, v37, splat(0u32 as u32));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v42 = iefec81c5030ed38a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
	v43 = fla((cx.fp as u64).wrapping_add(2304), 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v20 as u32), |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v46, v47, v48, v49, v50) = (v2, splat(v11 as u32), v41, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla((cx.fp as u64).wrapping_add(2560), 4);
				v61 = i7cd21c528e97d4b0(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v46, splat64(a2 as u64), v43, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, splat(0u32 as u32), v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(v74, v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v42);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = add_r(splat(v30 as u32), v75);
									v96 = ld_u8(base_on(&v92, 0u64.wrapping_add((v18 as u64))), ix_on(v92, v93), 1);
									v97 = v96;
									v98 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2560)) as *const u32).add(8 * r))));
									v104 = orr_r(v90, cne_r(v97, and_r(R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v74).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32))));
									v105 = and_r(v86, v104);
									v106 = bsl_r(v105, splat(if false { u32::MAX } else { 0 }), v76);
									v107 = orr_r(v77, v105);
									v108 = bic_r(v86, v107);
									v109 = any(&v108);
									if v109 {
										v113 = bsl_r(v108, add_r(v74, splat(1u32 as u32)), v74);
										v115 = bsl_r(v108, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v108, v113, v115, v106, v107);
										continue 'l10;
									} else {
										(v80, v81) = (v107, v106);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v42)), v49);
	}
}

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e13a52b69a8e1f1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = idc19905bfd340039(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i75d6db97823d6242(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 1]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 1]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = idc19905bfd340039(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i75d6db97823d6242(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = icb6fd4e0be66dbad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e1add85fc22ca2a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u64;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: R<1>;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v235: R<1>;
	v10 = k;
	v54 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(43520);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v10, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v10, v106);
		v108 = bic_r(v10, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v141, v61, v146);
				v148 = i5453555b217cfef7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v141, v122, v147, v125, v89, v135, 5u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = (cx.fp as u64).wrapping_add(21248);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v168 = (cx.fp as u64).wrapping_add(22784);
						ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
						v170 = (cx.fp as u64).wrapping_add(29696);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 48);
						core::ptr::copy((v168 as u64) as *const u8, (v157 as u64) as *mut u8, 48);
						v173 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v122, v125, v89, v135);
						v174 = v173;
						v175 = and_r(v153, v174);
						v176 = bic_r(v153, v174);
						v177 = any(&v175);
						if v177 {
							v181 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v175, v61, v181);
							v185 = v182;
							break 'b17;
						} else {
							v185 = v54;
							break 'b17;
						}
					}
					'b20: {
						v186 = any(&v176);
						if v186 {
							v189 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v190 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v176, v61, v189);
							v191 = bsl_w(v176, splat64(v190 as u64), splat64(v185 as u64));
							v194 = v191;
							break 'b20;
						} else {
							v194 = splat64(v185 as u64);
							break 'b20;
						}
					}
					v195 = and_r(v134, splat(268435455u32 as u32));
					v196 = v75.wrapping_add(8u64);
					v197 = (((v196 as u64)) as *const u32).read_unaligned();
					v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v197);
					v199 = v75.wrapping_add(12u64);
					v200 = (((v199 as u64)) as *const u32).read_unaligned();
					v201 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v200);
					v202 = (((v145 as u64)) as *const u32).read_unaligned();
					v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v202);
					v204 = (((v158 as u64)) as *const u32).read_unaligned();
					v205 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v204);
					v206 = ic6018b92ff667e5c(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v122, v198, v201, v203, v205, v157, v125, v89, v148, 5u32);
					v207 = (((v196 as u64)) as *const u32).read_unaligned();
					v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v207);
					v209 = (((v199 as u64)) as *const u32).read_unaligned();
					v210 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v209);
					v211 = (((v145 as u64)) as *const u32).read_unaligned();
					v212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v211);
					v213 = (((v158 as u64)) as *const u32).read_unaligned();
					v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v213);
					v215 = i0fef4d66b6b36c2f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v208 as u64), splat64(v210 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v157 as u64), splat64(v125 as u64), v89, v148, 5u32, v194, v195);
					v216 = add_r(v195, v215);
					(v218, v219) = (v153, v216);
					'l21: loop {
						v220 = any(&v218);
						if v220 {
							v224 = clt_r(v219, add_r(v195, v206));
							v225 = and_r(v218, v224);
							v226 = any(&v225);
							if v226 {
								i9ee9526312443e6a(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v225, v194, v219);
								v230 = bic_r(v225, v152);
								v231 = any(&v230);
								if v231 {
									v235 = bsl_r(v230, add_r(v219, splat(1u32 as u32)), v219);
									(v218, v219) = (v230, v235);
									continue 'l21;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e332c36cace8969(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v52: u32;
	let mut v45: u8;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: R<1>;
	let mut v55: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v79: R<1>;
	let mut v80: u32;
	let mut v81: u64;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v90: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41, v42) = (v4, v30, v13, v11, 0u64);
					'l11: loop {
						'b15: {
							v45 = (((base_on(&v38, (a0.wrapping_add(((v39 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v46 = (v45 as u32);
							v47 = v46.wrapping_sub(48u32);
							if ((v47 < 10u32)) {
								v64 = v47;
								break 'b15;
							} else {
								v61 = ((v46 | 32u32)).wrapping_sub(97u32);
								if ((v61 < 6u32)) {
									v67 = v61.wrapping_add(10u32);
									v64 = v67;
									break 'b15;
								} else {
									v64 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v64 == 16u32)) {
								v70 = if any(&v38) { 4294967295u32 } else { v40 };
								v71 = orr_r(v41, v38);
								(v79, v80, v81) = (v71, v70, v42);
								break 'b20;
							} else {
								v73 = v42.wrapping_mul(16u64);
								v76 = if any(&v38) { v73.wrapping_add(((v64 as u64))) } else { v42 };
								if ((v76 > 4294967295u64)) {
									v85 = if any(&v38) { 4294967295u32 } else { v40 };
									v86 = orr_r(v41, v38);
									(v79, v80, v81) = (v86, v85, v76);
									break 'b20;
								} else {
									(v79, v80, v81) = (v41, v40, v76);
									break 'b20;
								}
							}
						}
						v82 = bic_r(v38, v79);
						v83 = any(&v82);
						if v83 {
							v90 = if any(&v82) { v39.wrapping_add(1u32) } else { v39 };
							if v83 {
								if ((v90 < a2)) {
									(v38, v39, v40, v41, v42) = (v82, v90, v80, v79, v81);
									continue 'l11;
								} else {
									(v50, v51, v52) = (v79, v81, v80);
									break 'b12;
								}
							} else {
								(v50, v51, v52) = (v79, v81, v80);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v79, v81, v80);
							break 'b12;
						}
					}
				} else {
					(v50, v51, v52) = (v11, 0u64, v13);
					break 'b12;
				}
			}
			v53 = bic_r(v4, v50);
			v55 = if any(&v53) { ((v51 as u32)) } else { v52 };
			v36 = v55;
			break 'b8;
		}
	}
	return v36;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e5f66eb3083a606(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v121: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i6d588046934a5d80(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i8b1fbb7a68b85e1e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v121 = bsl_r(v116, add_r(v98, splat(1u32 as u32)), v98);
									(v97, v98, v99) = (v116, v121, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e8f28d15e4ba381(cx: Cx) {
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
	i8698df3fb52991d0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xknown`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ea16239ee38050b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: bool;
	let mut v17: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v22 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v23 = add_r(a1, splat(v22 as u32));
		v25 = add64(splat64(v17 as u64), cat_w(v23, R([vdupq_n_u32(0); 1])));
		v26 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v23), 1);
		v28 = ceq_r(v26, splat(1u32 as u32));
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i1dbcfc9ed30b464c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v29, a0, a2);
			v33 = (v32 != 4294967295u32);
			(v36, v37) = (v29, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, v11);
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v1, v36);
		v39 = any(&v38);
		if v39 {
			v41 = ceq_r(v26, splat(2u32 as u32));
			v42 = v41;
			v43 = and_r(v38, v42);
			v44 = add_r(v23, splat(4u32 as u32));
			v47 = ld_u32(base_on(&v43, 0u64.wrapping_add((v17 as u64))), ix_on(v43, v44), 1);
			v51 = and_r(v41, ceq_r(and_r(v47, splat(255u32 as u32)), splat(v19 as u32)));
			v52 = and_r(v38, v51);
			v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), splat(if v37 { u32::MAX } else { 0 }));
			v54 = orr_r(v36, v52);
			v55 = bic_r(v38, v54);
			v56 = any(&v55);
			if v56 {
				v61 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v55, v23), 1);
				v62 = ceq_r(v61, splat(2u32 as u32));
				v64 = orr_r(v62, ceq_r(v61, splat(4u32 as u32)));
				v67 = bsl_r(v55, orr_r(v64, ceq_r(v61, splat(5u32 as u32))), v53);
				v59 = v67;
				break 'b8;
			} else {
				v59 = v53;
				break 'b8;
			}
		} else {
			v59 = splat(if v37 { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v59;
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6eb7eeaa6112d979(cx: Cx) {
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
	ia0c2a5aafc5f2c84(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ed98443f8a4e53d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i6c4f1548da62bd31(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ee37d5ace62ff6c(cx: Cx) {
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
	ib2d9058b9c76b03a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fcac2ef9e45c6b2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i88bb0eab3165a23b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fee38be6bfaf5e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v53: R<1>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v28, a11);
		v30 = idf69d48dfc05bccb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = add_r(a8, splat(8u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v40), 1);
			v45 = bsl_r(v33, ceq_r(v39, v43), v31);
			(v48, v49, v50) = (v1, splat(0u32 as u32), v45);
			break 'b3;
		} else {
			(v48, v49, v50) = (v1, splat(0u32 as u32), v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v51 = any(&v48);
			if v51 {
				v55 = add_r(a8, splat(8u32 as u32));
				v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v48, v55), 1);
				v61 = and_r(clt_r(v49, v58), v50);
				v62 = and_r(v48, v61);
				v63 = any(&v62);
				if v63 {
					v66 = (words1(v49)[first(&v62) & 7] as u32);
					v67 = ie912a723de173590(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a7, a8, v66);
					v68 = ie912a723de173590(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a10, v29, v66);
					v70 = bsl_r(v62, eq64(v67, v68), v50);
					if v63 {
						v74 = bsl_r(v62, add_r(v49, splat(1u32 as u32)), v49);
						(v48, v49, v50) = (v62, v74, v70);
						continue 'l3;
					} else {
						v53 = v70;
						break 'b8;
					}
				} else {
					v53 = v50;
					break 'b8;
				}
			} else {
				v53 = v50;
				break 'b8;
			}
		}
		return v53;
	}
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ffce0755234ae41(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v365: R<1>;
	let mut v366: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v374: bool;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<2>;
	let mut v472: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v389: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v397: R<1>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: u64;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v409: R<2>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v592: R<1>;
	let mut v595: R<1>;
	let mut v220: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v533: bool;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v431: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v603: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v624: R<1>;
	let mut v673: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v638: R<1>;
	let mut v688: bool;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v695: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v648: R<1>;
	let mut v703: R<2>;
	let mut v704: u64;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v712: R<2>;
	let mut v716: R<2>;
	let mut v724: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v738: bool;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v670: R<1>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: u64;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v868: bool;
	let mut v760: R<2>;
	let mut v764: R<2>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v768: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v775: bool;
	let mut v889: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v780: R<1>;
	let mut v781: R<2>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v798: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v907: R<1>;
	let mut v909: R<1>;
	let mut v912: R<1>;
	let mut v809: R<2>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v922: R<1>;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: bool;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v836: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v936: R<1>;
	let mut v937: bool;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v944: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v858: R<1>;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v31 = (l64(a0)[first(&v3) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = (l64(a3)[first(&v3) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v3);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v3);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v50 = i12db7c124e0f3a5f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v3, v52);
			v54 = bic_r(v3, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v94 = ibe71d17e586ad6d1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = ic699021163ae2130(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = i190013b781b72fe6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v14 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = i3bb8809bbe597561(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v14 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = ic699021163ae2130(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b56: {
									v195 = fla((cx.fp as u64).wrapping_add(12288), 368);
									v196 = fla((cx.fp as u64).wrapping_add(24064), 368);
									v197 = (l64(a0)[first(&v150) & 7] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										i9314637bcdbdf0af(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla((cx.fp as u64).wrapping_add(71680), 368);
										cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(71680), &v150, 368);
										break 'b56;
									} else {
										ief8e04f96ee16f11(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla((cx.fp as u64).wrapping_add(71680), 368);
										cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(71680), &v150, 368);
										break 'b56;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(24064), &v150, 368);
								i64e8035a668c12c8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, a0, v195, v50, v166);
								v213 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v195);
								(v215, v216, v217, v218, v219) = (v150, v213, v149, splat(0u32 as u32), v148);
								'l62: loop {
									'b77: {
										v220 = any(&v215);
										if v220 {
											v229 = cne_r(v216, splat(4294967295u32 as u32));
											v230 = and_r(v215, v229);
											v231 = any(&v230);
											if v231 {
												'b94: {
													v234 = and_r(v230, v154);
													v235 = any(&v234);
													if v235 {
														'b102: {
															v238 = cge_r(v216, v164);
															v239 = v238;
															v240 = bic_r(v234, v239);
															v241 = any(&v240);
															if v241 {
																v251 = id8542f160ffc7613(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v240, a0, v143, v216);
																v253 = bsl_r(v240, ceq_r(v251, R([vdupq_n_u32(0); 1])), v238);
																v256 = v253;
																break 'b102;
															} else {
																v256 = v238;
																break 'b102;
															}
														}
														v257 = bsl_r(v234, v256, v135);
														v244 = v257;
														break 'b94;
													} else {
														v244 = v135;
														break 'b94;
													}
												}
												'b113: {
													v245 = v244;
													v246 = and_r(v230, v245);
													v247 = bic_r(v230, v246);
													v248 = bic_r(v247, v217);
													v249 = any(&v248);
													if v249 {
														v259 = i70463958e747ebcf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v248, a0, a1, v50, v94, v216);
														v261 = ceq_r(v259, R([vdupq_n_u32(0); 1]));
														v262 = and_r(v248, v261);
														v263 = orr_r(v246, v262);
														v264 = bic_r(v248, v263);
														v265 = bic_r(v264, v217);
														v266 = any(&v265);
														if v266 {
															'b129: {
																v275 = cne_r(v166, splat(4294967295u32 as u32));
																v276 = v275;
																v277 = and_r(v265, v276);
																v278 = any(&v277);
																if v278 {
																	v281 = lda_u64(v42, v277);
																	v282 = ibc8ee4720481d5b5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, a0, v281, v96, v50, v166, v94, v216, v194);
																	v284 = bsl_r(v277, ceq_r(v282, R([vdupq_n_u32(0); 1])), v275);
																	v287 = v284;
																	break 'b129;
																} else {
																	v287 = v275;
																	break 'b129;
																}
															}
															v288 = v287;
															v289 = and_r(v265, v288);
															v290 = orr_r(v263, v289);
															v291 = bic_r(v265, v290);
															v292 = bic_r(v291, v217);
															v293 = any(&v292);
															if v293 {
																v295 = i3624b0c66b8d2e56(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v292, a0, a1, v216, splat((1i64 as i32) as u32), a3, a4, v218);
																v296 = bsl_r(v292, v295, v218);
																if a2 {
																	v299 = bsl_r(v292, v295, v219);
																	v300 = orr_r(v217, v292);
																	(v269, v270, v271) = (v300, v296, v299);
																	break 'b113;
																} else {
																	(v269, v270, v271) = (v217, v296, v219);
																	break 'b113;
																}
															} else {
																(v269, v270, v271) = (v217, v218, v219);
																break 'b113;
															}
														} else {
															(v269, v270, v271) = (v217, v218, v219);
															break 'b113;
														}
													} else {
														(v269, v270, v271) = (v217, v218, v219);
														break 'b113;
													}
												}
												v272 = bic_r(v230, v269);
												v273 = any(&v272);
												if v273 {
													v303 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v272, v195);
													v304 = bsl_r(v272, v303, v216);
													(v215, v216, v217, v218, v219) = (v272, v304, v269, v270, v271);
													continue 'l62;
												} else {
													(v222, v223, v224) = (v269, v270, v271);
													break 'b77;
												}
											} else {
												(v222, v223, v224) = (v217, v218, v219);
												break 'b77;
											}
										} else {
											(v222, v223, v224) = (v217, v218, v219);
											break 'b77;
										}
									}
									v225 = bic_r(v150, v222);
									v226 = any(&v225);
									if v226 {
										'b105: {
											v308 = cne_r(v166, splat(4294967295u32 as u32));
											v309 = and_r(v225, v308);
											v310 = bic_r(v225, v308);
											v311 = any(&v309);
											if v311 {
												v314 = i190013b781b72fe6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v309, a0, a1, v166, a2, a3, a4, v223);
												v317 = v314;
												break 'b105;
											} else {
												v317 = splat(v14 as u32);
												break 'b105;
											}
										}
										v319 = bsl_r(v225, bsl_r(v310, v223, v317), v224);
										v320 = orr_r(v222, v225);
										(v104, v105, v106) = (v320, v319, v223);
										break 'b10;
									} else {
										(v104, v105, v106) = (v222, v224, v223);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v322 = lda_u64(v42, v107);
						v323 = add64(a0, splat64(208u64 as u64));
						v324 = i88190622a4da30e0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v322, v323, v50);
						v326 = cne_r(v324, splat(4294967295u32 as u32));
						v327 = and_r(v107, v326);
						v328 = any(&v327);
						if v328 {
							v331 = fla((cx.fp as u64).wrapping_add(36864), 48);
							cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 48), l64(v323), &v327, 48);
							v333 = fla((cx.fp as u64).wrapping_add(36872), 48);
							v334 = ld_u64(((cx.fp as u64).wrapping_add(36872)) as *const u8, iota(0), 48);
							v339 = lda_u32(add64(v334, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v324)), R([vdupq_n_u32(0); 1]))), v327);
							v340 = i993dfc482327666c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v327, v323, v324);
							v342 = cge_r(v339, v340);
							v343 = and_r(v327, v342);
							v344 = bsl_r(v343, splat(0u32 as u32), v105);
							v345 = orr_r(v104, v343);
							v346 = bic_r(v327, v345);
							v347 = any(&v346);
							if v347 {
								v356 = fla((cx.fp as u64).wrapping_add(42496), 48);
								cpy(at((cx.fp as u64).wrapping_add(42496), iota(0), 48), l64(v323), &v346, 48);
								v358 = ld_u64(((cx.fp as u64).wrapping_add(42496)) as *const u8, iota(0), 48);
								v359 = fla((cx.fp as u64).wrapping_add(42520), 48);
								v360 = ld_u32(((cx.fp as u64).wrapping_add(42520)) as *const u8, iota(0), 48);
								v365 = lda_u32(add64(v358, mul64(cat_w(add_r(v360, v324), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v346);
								v366 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v346, a0, v365);
								(v369, v370, v371, v372, v373) = (v346, v339, v345, v106, v344);
								'l28: loop {
									'b40: {
										v374 = any(&v369);
										if v374 {
											v384 = clt_r(v370, v340);
											v385 = and_r(v369, v384);
											v386 = any(&v385);
											if v386 {
												'b51: {
													v389 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v385, a0);
													v391 = ne64(v389, splat64(0u64 as u64));
													v392 = and_r(v385, v391);
													v393 = any(&v392);
													if v393 {
														{ let a = l64(add64(v389, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v392); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b51;
													} else {
														break 'b51;
													}
												}
												'b65: {
													v400 = i75a81b908d70f433(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v385, a0, a1, v366, v370);
													v402 = ceq_r(v400, R([vdupq_n_u32(0); 1]));
													v403 = and_r(v385, v402);
													v404 = bic_r(v385, v403);
													v405 = bic_r(v404, v371);
													v406 = any(&v405);
													if v406 {
														v409 = lda_u64(add64(v366, splat64(600u64 as u64)), v405);
														v415 = lda_u32(add64(v366, add64(v409, cat_w(mul_r(splat(4u32 as u32), v370), R([vdupq_n_u32(0); 1])))), v405);
														v416 = i3624b0c66b8d2e56(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v405, a0, a1, v370, v415, a3, a4, v372);
														v417 = bsl_r(v405, v416, v372);
														if a2 {
															v426 = bsl_r(v405, v416, v373);
															v427 = orr_r(v371, v405);
															(v420, v421, v422) = (v427, v417, v426);
															break 'b65;
														} else {
															(v420, v421, v422) = (v371, v417, v373);
															break 'b65;
														}
													} else {
														(v420, v421, v422) = (v371, v372, v373);
														break 'b65;
													}
												}
												v423 = bic_r(v385, v420);
												v424 = any(&v423);
												if v424 {
													v431 = bsl_r(v423, add_r(v370, splat(1u32 as u32)), v370);
													(v369, v370, v371, v372, v373) = (v423, v431, v420, v421, v422);
													continue 'l28;
												} else {
													(v376, v377, v378) = (v420, v421, v422);
													break 'b40;
												}
											} else {
												(v376, v377, v378) = (v371, v372, v373);
												break 'b40;
											}
										} else {
											(v376, v377, v378) = (v371, v372, v373);
											break 'b40;
										}
									}
									v379 = bic_r(v346, v376);
									v380 = bsl_r(v379, v377, v378);
									v381 = orr_r(v376, v379);
									(v350, v351, v352) = (v381, v380, v377);
									break 'b25;
								}
							} else {
								(v350, v351, v352) = (v345, v344, v106);
								break 'b25;
							}
						} else {
							(v350, v351, v352) = (v104, v105, v106);
							break 'b25;
						}
					}
					v353 = bic_r(v107, v350);
					v354 = any(&v353);
					if v354 {
						v434 = fla((cx.fp as u64).wrapping_add(36864), 48);
						cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 48), l64(v323), &v353, 48);
						v436 = fla((cx.fp as u64).wrapping_add(36896), 48);
						v437 = ld_u32(((cx.fp as u64).wrapping_add(36896)) as *const u8, iota(0), 48);
						v438 = cle_r(v437, splat(1u32 as u32));
						v439 = v438;
						v440 = bic_r(v353, v439);
						v441 = fla((cx.fp as u64).wrapping_add(36900), 48);
						v442 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 48);
						v446 = ceq_r(orr_r(v438, ceq_r(v442, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v447 = and_r(v353, v446);
						v448 = bsl_r(v447, splat(0u32 as u32), v351);
						v449 = orr_r(v350, v447);
						v450 = bic_r(v353, v449);
						v451 = any(&v450);
						if v451 {
							'b48: {
								v454 = lda_u64(v42, v450);
								v455 = mul_r(splat(8u32 as u32), v50);
								v461 = lda_u32(add64(v454, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v450);
								v462 = lda_u64(v42, v450);
								v468 = lda_u32(add64(v462, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v450);
								v469 = i3bb8809bbe597561(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0, v461);
								v470 = lda_u64(v44, v450);
								v472 = lda_u32(add64(v470, v63), v450);
								v476 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v472.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v477 = bic_r(v450, v476);
								v479 = bsl_r(v477, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v480 = i7a224df8ea60beae(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0);
								v481 = v479;
								v482 = i3e86321eef5f59a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v323, v481, v480);
								v483 = sub_r(R([vdupq_n_u32(0); 1]), v481);
								v484 = i3e86321eef5f59a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v323, v483, v480);
								v486 = ceq_r(v468, splat(4294967295u32 as u32));
								v487 = and_r(v450, v486);
								v488 = any(&v487);
								if v488 {
									v491 = ceq_r(v461, splat(4294967295u32 as u32));
									v494 = orr_r(v491, ceq_r(v484, R([vdupq_n_u32(0); 1])));
									v495 = and_r(v487, v494);
									v496 = bsl_r(v495, splat(0u32 as u32), v448);
									v497 = orr_r(v449, v495);
									v498 = bic_r(v487, v497);
									v499 = any(&v498);
									if v499 {
										'b59: {
											v508 = fla((cx.fp as u64).wrapping_add(12544), 368);
											v509 = fla((cx.fp as u64).wrapping_add(24320), 368);
											v510 = (l64(a0)[first(&v498) & 7] as u64);
											v512 = eq64(a0, splat64(v510 as u64));
											v513 = bic_r(v498, v512);
											v514 = any(&v513);
											if v514 {
												i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, a0, v461);
												v518 = fla((cx.fp as u64).wrapping_add(54784), 368);
												cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(54784), &v498, 368);
												break 'b59;
											} else {
												i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, v510, v461);
												v522 = fla((cx.fp as u64).wrapping_add(54784), 368);
												cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(54784), &v498, 368);
												break 'b59;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v498, 368);
										v526 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, v508);
										(v528, v529, v530, v531, v532) = (v498, v526, v497, v352, v496);
										'l66: loop {
											'b80: {
												v533 = any(&v528);
												if v533 {
													v543 = cne_r(v529, splat(4294967295u32 as u32));
													v544 = and_r(v528, v543);
													v545 = any(&v544);
													if v545 {
														'b97: {
															v548 = i70463958e747ebcf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v544, a0, a1, v50, v461, v529);
															v549 = ceq_r(v548, R([vdupq_n_u32(0); 1]));
															v550 = v549;
															v551 = bic_r(v544, v550);
															v552 = any(&v551);
															if v552 {
																v555 = i42f85475e19006e5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v551, a0, a1, v50, v529, (-1i64 as i32));
																v557 = bsl_r(v551, ceq_r(v555, R([vdupq_n_u32(0); 1])), v549);
																v560 = v557;
																break 'b97;
															} else {
																v560 = v549;
																break 'b97;
															}
														}
														'b116: {
															v561 = v560;
															v562 = and_r(v544, v561);
															v563 = bic_r(v544, v562);
															v564 = bic_r(v563, v530);
															v565 = any(&v564);
															if v565 {
																v567 = i3624b0c66b8d2e56(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v564, a0, a1, v529, v483, a3, a4, v531);
																v568 = bsl_r(v564, v567, v531);
																if a2 {
																	v577 = bsl_r(v564, v567, v532);
																	v578 = orr_r(v530, v564);
																	(v571, v572, v573) = (v578, v568, v577);
																	break 'b116;
																} else {
																	(v571, v572, v573) = (v530, v568, v532);
																	break 'b116;
																}
															} else {
																(v571, v572, v573) = (v530, v531, v532);
																break 'b116;
															}
														}
														v574 = bic_r(v544, v571);
														v575 = any(&v574);
														if v575 {
															v581 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v574, v508);
															v582 = bsl_r(v574, v581, v529);
															(v528, v529, v530, v531, v532) = (v574, v582, v571, v572, v573);
															continue 'l66;
														} else {
															(v535, v536, v537) = (v571, v572, v573);
															break 'b80;
														}
													} else {
														(v535, v536, v537) = (v530, v531, v532);
														break 'b80;
													}
												} else {
													(v535, v536, v537) = (v530, v531, v532);
													break 'b80;
												}
											}
											v538 = bic_r(v498, v535);
											v539 = bsl_r(v538, v536, v537);
											v540 = orr_r(v535, v538);
											(v502, v503, v504) = (v540, v536, v539);
											break 'b48;
										}
									} else {
										(v502, v503, v504) = (v497, v352, v496);
										break 'b48;
									}
								} else {
									(v502, v503, v504) = (v449, v352, v448);
									break 'b48;
								}
							}
							v505 = bic_r(v450, v502);
							v506 = any(&v505);
							if v506 {
								'b67: {
									v585 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v505, a0);
									v586 = v482;
									v587 = and_r(v505, v586);
									v588 = bic_r(v505, v586);
									v589 = any(&v587);
									if v589 {
										v592 = i3bb8809bbe597561(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v587, a0, v468);
										v595 = v592;
										break 'b67;
									} else {
										v595 = splat(v14 as u32);
										break 'b67;
									}
								}
								v596 = bsl_r(v588, v469, v595);
								(v598, v599, v600, v601, v602) = (v505, v469, v502, v503, v504);
								'l74: loop {
									'b91: {
										v603 = any(&v598);
										if v603 {
											v612 = clt_r(v599, v596);
											v613 = and_r(v598, v612);
											v614 = any(&v613);
											if v614 {
												'b108: {
													v618 = ne64(v585, splat64(0u64 as u64));
													v619 = and_r(v613, v618);
													v620 = any(&v619);
													if v620 {
														{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v619); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b126: {
													v627 = id8542f160ffc7613(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v613, a0, v468, v599);
													v628 = ceq_r(v627, R([vdupq_n_u32(0); 1]));
													v629 = v628;
													v630 = bic_r(v613, v629);
													v631 = any(&v630);
													if v631 {
														v633 = i70463958e747ebcf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v630, a0, a1, v50, v468, v599);
														v635 = bsl_r(v630, ceq_r(v633, R([vdupq_n_u32(0); 1])), v628);
														v638 = v635;
														break 'b126;
													} else {
														v638 = v628;
														break 'b126;
													}
												}
												'b137: {
													v639 = v638;
													v640 = bic_r(v613, v639);
													v641 = any(&v640);
													if v641 {
														v643 = i42f85475e19006e5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v640, a0, a1, v50, v599, (1i64 as i32));
														v645 = bsl_r(v640, ceq_r(v643, R([vdupq_n_u32(0); 1])), v638);
														v648 = v645;
														break 'b137;
													} else {
														v648 = v638;
														break 'b137;
													}
												}
												'b151: {
													v649 = v648;
													v650 = and_r(v613, v649);
													v651 = bic_r(v613, v650);
													v652 = bic_r(v651, v600);
													v653 = any(&v652);
													if v653 {
														v655 = i3624b0c66b8d2e56(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v652, a0, a1, v599, v481, a3, a4, v601);
														v656 = bsl_r(v652, v655, v601);
														if a2 {
															v665 = bsl_r(v652, v655, v602);
															v666 = orr_r(v600, v652);
															(v659, v660, v661) = (v666, v656, v665);
															break 'b151;
														} else {
															(v659, v660, v661) = (v600, v656, v602);
															break 'b151;
														}
													} else {
														(v659, v660, v661) = (v600, v601, v602);
														break 'b151;
													}
												}
												v662 = bic_r(v613, v659);
												v663 = any(&v662);
												if v663 {
													v670 = bsl_r(v662, add_r(v599, splat(1u32 as u32)), v599);
													(v598, v599, v600, v601, v602) = (v662, v670, v659, v660, v661);
													continue 'l74;
												} else {
													(v605, v606, v607) = (v659, v660, v661);
													break 'b91;
												}
											} else {
												(v605, v606, v607) = (v600, v601, v602);
												break 'b91;
											}
										} else {
											(v605, v606, v607) = (v600, v601, v602);
											break 'b91;
										}
									}
									v608 = bic_r(v505, v605);
									v609 = any(&v608);
									if v609 {
										v673 = ceq_r(v461, splat(4294967295u32 as u32));
										v676 = orr_r(v673, ceq_r(v484, R([vdupq_n_u32(0); 1])));
										v677 = and_r(v608, v676);
										v678 = bsl_r(v677, v606, v607);
										v679 = orr_r(v605, v677);
										v680 = bic_r(v608, v679);
										v681 = any(&v680);
										if v681 {
											(v686, v687) = (v680, v468);
											'l119: loop {
												'b134: {
													v688 = any(&v686);
													if v688 {
														v695 = cne_r(v687, splat(4294967295u32 as u32));
														v698 = and_r(v695, cne_r(v687, v461));
														v699 = and_r(v686, v698);
														v700 = any(&v699);
														if v700 {
															'b146: {
																v703 = fla((cx.fp as u64).wrapping_add(13056), 80);
																v704 = (l64(a0)[first(&v699) & 7] as u64);
																v706 = eq64(a0, splat64(v704 as u64));
																v707 = bic_r(v699, v706);
																v708 = any(&v707);
																if v708 {
																	if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v699, a0, v687);
																	v712 = fla((cx.fp as u64).wrapping_add(45568), 80);
																	cpyb((cx.fp as u64).wrapping_add(13056), (cx.fp as u64).wrapping_add(45568), &v699, 80);
																	break 'b146;
																} else {
																	ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v699, v704, v687);
																	v716 = fla((cx.fp as u64).wrapping_add(45568), 80);
																	cpyb((cx.fp as u64).wrapping_add(13056), (cx.fp as u64).wrapping_add(45568), &v699, 80);
																	break 'b146;
																}
															}
															v720 = ld_u32(((cx.fp as u64).wrapping_add(13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v721 = bsl_r(v699, v720, v687);
															v722 = bic_r(v699, v679);
															(v686, v687) = (v722, v721);
															continue 'l119;
														} else {
															break 'b134;
														}
													} else {
														break 'b134;
													}
												}
												'b148: {
													v691 = ceq_r(v687, v461);
													v692 = and_r(v680, v691);
													v693 = any(&v692);
													if v693 {
														v724 = bsl_r(v692, v468, v687);
														(v733, v734, v735, v736, v737) = (v692, v724, v679, v606, v678);
														'l147: loop {
															'b160: {
																v738 = any(&v733);
																if v738 {
																	v745 = cne_r(v734, v461);
																	v746 = and_r(v733, v745);
																	v747 = any(&v746);
																	if v747 {
																		'b166: {
																			v750 = fla((cx.fp as u64).wrapping_add(13056), 80);
																			v751 = fla((cx.fp as u64).wrapping_add(15616), 80);
																			v752 = (l64(a0)[first(&v746) & 7] as u64);
																			v754 = eq64(a0, splat64(v752 as u64));
																			v755 = bic_r(v746, v754);
																			v756 = any(&v755);
																			if v756 {
																				if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, a0, v734);
																				v760 = fla((cx.fp as u64).wrapping_add(45568), 80);
																				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(45568), &v746, 80);
																				break 'b166;
																			} else {
																				ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, v752, v734);
																				v764 = fla((cx.fp as u64).wrapping_add(45568), 80);
																				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(45568), &v746, 80);
																				break 'b166;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13056), (cx.fp as u64).wrapping_add(15616), &v746, 80);
																		v768 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, v750);
																		(v770, v771, v772, v773, v774) = (v746, splat(0u32 as u32), v735, v736, v737);
																		'l170: loop {
																			'b178: {
																				v775 = any(&v770);
																				if v775 {
																					v786 = clt_r(v771, v768);
																					v787 = and_r(v770, v786);
																					v788 = any(&v787);
																					if v788 {
																						'b184: {
																							v792 = ne64(v585, splat64(0u64 as u64));
																							v793 = and_r(v787, v792);
																							v794 = any(&v793);
																							if v794 {
																								{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v793); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v801 = iee0bb7b62a824bbc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v787, a0, v750, v771);
																							v802 = ceq_r(v801, splat(4294967295u32 as u32));
																							v804 = orr_r(v802, cge_r(v801, v469));
																							v805 = v804;
																							v806 = bic_r(v787, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = fla((cx.fp as u64).wrapping_add(13108), 80);
																								v810 = ld_u32(((cx.fp as u64).wrapping_add(13108)) as *const u8, iota(0), 80);
																								v811 = id8542f160ffc7613(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v806, a0, v810, v801);
																								v813 = bsl_r(v806, ceq_r(v811, R([vdupq_n_u32(0); 1])), v804);
																								v816 = v813;
																								break 'b190;
																							} else {
																								v816 = v804;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v817 = v816;
																							v818 = bic_r(v787, v817);
																							v819 = any(&v818);
																							if v819 {
																								v821 = i70463958e747ebcf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v818, a0, a1, v50, v461, v801);
																								v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 1])), v816);
																								v826 = v823;
																								break 'b196;
																							} else {
																								v826 = v816;
																								break 'b196;
																							}
																						}
																						'b204: {
																							v827 = v826;
																							v828 = bic_r(v787, v827);
																							v829 = any(&v828);
																							if v829 {
																								v831 = i42f85475e19006e5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v828, a0, a1, v50, v801, (-1i64 as i32));
																								v833 = bsl_r(v828, ceq_r(v831, R([vdupq_n_u32(0); 1])), v826);
																								v836 = v833;
																								break 'b204;
																							} else {
																								v836 = v826;
																								break 'b204;
																							}
																						}
																						'b211: {
																							v837 = v836;
																							v838 = and_r(v787, v837);
																							v839 = bic_r(v787, v838);
																							v840 = bic_r(v839, v772);
																							v841 = any(&v840);
																							if v841 {
																								v843 = i3624b0c66b8d2e56(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v840, a0, a1, v801, v483, a3, a4, v773);
																								v844 = bsl_r(v840, v843, v773);
																								if a2 {
																									v853 = bsl_r(v840, v843, v774);
																									v854 = orr_r(v772, v840);
																									(v847, v848, v849) = (v854, v844, v853);
																									break 'b211;
																								} else {
																									(v847, v848, v849) = (v772, v844, v774);
																									break 'b211;
																								}
																							} else {
																								(v847, v848, v849) = (v772, v773, v774);
																								break 'b211;
																							}
																						}
																						v850 = bic_r(v787, v847);
																						v851 = any(&v850);
																						if v851 {
																							v858 = bsl_r(v850, add_r(v771, splat(1u32 as u32)), v771);
																							(v770, v771, v772, v773, v774) = (v850, v858, v847, v848, v849);
																							continue 'l170;
																						} else {
																							(v777, v778, v779) = (v847, v848, v849);
																							break 'b178;
																						}
																					} else {
																						(v777, v778, v779) = (v772, v773, v774);
																						break 'b178;
																					}
																				} else {
																					(v777, v778, v779) = (v772, v773, v774);
																					break 'b178;
																				}
																			}
																			v780 = bic_r(v746, v777);
																			v781 = fla((cx.fp as u64).wrapping_add(13108), 80);
																			v782 = ld_u32(((cx.fp as u64).wrapping_add(13108)) as *const u8, iota(0), 80);
																			v783 = bsl_r(v780, v782, v734);
																			(v733, v734, v735, v736, v737) = (v780, v783, v777, v778, v779);
																			continue 'l147;
																		}
																	} else {
																		break 'b160;
																	}
																} else {
																	break 'b160;
																}
															}
															v740 = bic_r(v692, v735);
															v741 = bsl_r(v740, v736, v737);
															v742 = orr_r(v735, v740);
															(v727, v728, v729) = (v742, v736, v741);
															break 'b148;
														}
													} else {
														(v727, v728, v729) = (v679, v606, v678);
														break 'b148;
													}
												}
												v730 = bic_r(v680, v727);
												v731 = any(&v730);
												if v731 {
													(v863, v864, v865, v866, v867) = (v730, splat(0u32 as u32), v727, v728, v729);
													'l161: loop {
														'b169: {
															v868 = any(&v863);
															if v868 {
																v877 = clt_r(v864, v469);
																v878 = and_r(v863, v877);
																v879 = any(&v878);
																if v879 {
																	'b175: {
																		v883 = ne64(v585, splat64(0u64 as u64));
																		v884 = and_r(v878, v883);
																		v885 = any(&v884);
																		if v885 {
																			{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v884); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b175;
																		} else {
																			break 'b175;
																		}
																	}
																	'b183: {
																		v892 = id8542f160ffc7613(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v878, a0, v461, v864);
																		v893 = ceq_r(v892, R([vdupq_n_u32(0); 1]));
																		v894 = v893;
																		v895 = bic_r(v878, v894);
																		v896 = any(&v895);
																		if v896 {
																			v898 = id8542f160ffc7613(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v895, a0, v468, v864);
																			v899 = bsl_r(v895, v898, v893);
																			v902 = v899;
																			break 'b183;
																		} else {
																			v902 = v893;
																			break 'b183;
																		}
																	}
																	'b189: {
																		v903 = v902;
																		v904 = bic_r(v878, v903);
																		v905 = any(&v904);
																		if v905 {
																			v907 = i70463958e747ebcf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v904, a0, a1, v50, v461, v864);
																			v909 = bsl_r(v904, ceq_r(v907, R([vdupq_n_u32(0); 1])), v902);
																			v912 = v909;
																			break 'b189;
																		} else {
																			v912 = v902;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v913 = v912;
																		v914 = bic_r(v878, v913);
																		v915 = any(&v914);
																		if v915 {
																			v917 = i42f85475e19006e5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v914, a0, a1, v50, v864, (-1i64 as i32));
																			v919 = bsl_r(v914, ceq_r(v917, R([vdupq_n_u32(0); 1])), v912);
																			v922 = v919;
																			break 'b195;
																		} else {
																			v922 = v912;
																			break 'b195;
																		}
																	}
																	'b203: {
																		v923 = v922;
																		v924 = and_r(v878, v923);
																		v925 = bic_r(v878, v924);
																		v926 = bic_r(v925, v865);
																		v927 = any(&v926);
																		if v927 {
																			v929 = i3624b0c66b8d2e56(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v926, a0, a1, v864, v483, a3, a4, v866);
																			v930 = bsl_r(v926, v929, v866);
																			if a2 {
																				v939 = bsl_r(v926, v929, v867);
																				v940 = orr_r(v865, v926);
																				(v933, v934, v935) = (v940, v930, v939);
																				break 'b203;
																			} else {
																				(v933, v934, v935) = (v865, v930, v867);
																				break 'b203;
																			}
																		} else {
																			(v933, v934, v935) = (v865, v866, v867);
																			break 'b203;
																		}
																	}
																	v936 = bic_r(v878, v933);
																	v937 = any(&v936);
																	if v937 {
																		v944 = bsl_r(v936, add_r(v864, splat(1u32 as u32)), v864);
																		(v863, v864, v865, v866, v867) = (v936, v944, v933, v934, v935);
																		continue 'l161;
																	} else {
																		(v870, v871, v872) = (v933, v934, v935);
																		break 'b169;
																	}
																} else {
																	(v870, v871, v872) = (v865, v866, v867);
																	break 'b169;
																}
															} else {
																(v870, v871, v872) = (v865, v866, v867);
																break 'b169;
															}
														}
														v873 = bic_r(v730, v870);
														v874 = bsl_r(v873, v871, v872);
														v59 = v874;
														break 'b5;
													}
												} else {
													v59 = v729;
													break 'b5;
												}
											}
										} else {
											v59 = v678;
											break 'b5;
										}
									} else {
										v59 = v607;
										break 'b5;
									}
								}
							} else {
								v59 = v504;
								break 'b5;
							}
						} else {
							v59 = v448;
							break 'b5;
						}
					} else {
						v59 = v351;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = ic0608f5ab846fcd9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70037398243ee2a7(cx: Cx) {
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
	ia2f98592ac281a05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

