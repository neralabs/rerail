//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_given`, called.
pub(super) unsafe extern "C" fn i65ee8263548e7928(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v27: i64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: u32;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: bool;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: u32;
	'b3: {
		v4 = k;
		v12 = 0u32;
		v27 = 0i64;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = add_r(a3, splat(4u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v4, v34), 1);
		v38 = id06194fd876db309(cx, fp.wrapping_add(10752), v4[0], v4[1], v29, v37[0], v37[1]);
		v39 = ceq_r(v38, splat(4294967295u32 as u32));
		v40 = v39;
		v41 = bic_r(v4, v40);
		v42 = any(&v41);
		if v42 {
			v45 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v45 as u32), a1), splat(1u32 as u32))));
			v52 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v41, v49), 1);
			v56 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v52), splat(0u32 as u32))));
			v59 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v41, v56), 1);
			v61 = bsl_r(v41, cne_r(v59, v38), v39);
			v64 = v61;
			break 'b3;
		} else {
			v64 = v39;
			break 'b3;
		}
	}
	'b6: {
		v65 = v64;
		v66 = bic_r(v4, v65);
		v67 = any(&v66);
		if v67 {
			v69 = a0.wrapping_add(200u64);
			v71 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v75 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v71 as u32), a1), splat(1u32 as u32))));
			v78 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v66, v75), 1);
			v79 = id94da424fdd57e45(cx, fp.wrapping_add(10752), v66[0], v66[1], v69, v78[0], v78[1]);
			v81 = bsl_r(v66, ceq_r(v79, R([vdupq_n_u32(0); 2])), v64);
			v84 = v81;
			break 'b6;
		} else {
			v84 = v64;
			break 'b6;
		}
	}
	'b11: {
		v85 = v84;
		v86 = and_r(v4, v85);
		v87 = bic_r(v4, v86);
		v88 = any(&v87);
		if v88 {
			v93 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32))));
			v96 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v87, v93), 1);
			v98 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v102 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v98 as u32), a1), splat(4u32 as u32))));
			v105 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v87, v102), 1);
			v107 = ceq_r(v96, splat(4294967295u32 as u32));
			v108 = and_r(v87, v107);
			v109 = orr_r(v86, v108);
			v110 = bic_r(v87, v109);
			v111 = any(&v110);
			if v111 {
				(v118, v119, v120, v121, v122, v123, v124) = (v110, 0u32, splat(v12 as u32), splat(v12 as u32), splat(if false { u32::MAX } else { 0 }), v109, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v125 = any(&v118);
						if v125 {
							v132 = add_r(a3, splat(8u32 as u32));
							v135 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v118, v132), 1);
							v136 = bsl_r(v118, v135, v120);
							v138 = clt_r(splat(v119 as u32), v136);
							v139 = and_r(v118, v138);
							v140 = any(&v139);
							if v140 {
								'b20: {
									v147 = bsl_r(v139, add_r(a3, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v119))) as u32)), v121);
									v150 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v139, v147), 1);
									v151 = ceq_r(v150, splat(3u32 as u32));
									v152 = v151;
									v153 = and_r(v139, v152);
									v154 = any(&v153);
									if v154 {
										v157 = i314ba5b23c4ff527(cx, fp.wrapping_add(10752), v153[0], v153[1], a0, v29, v38[0], v38[1], v96[0], v96[1], v105[0], v105[1], v119);
										v158 = add_r(v147, splat(4u32 as u32));
										v161 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v153, v158), 1);
										v164 = { let c0: R<2> = and_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)); i41af0e0a66e8d414(cx, fp.wrapping_add(10752), v153[0], v153[1], a0, v29, v38[0], v38[1], v96[0], v96[1], v105[0], v105[1], c0[0], c0[1]) };
										v166 = bsl_r(v153, ne64(v157, v164), v151);
										v169 = v166;
										break 'b20;
									} else {
										v169 = v151;
										break 'b20;
									}
								}
								'b25: {
									v170 = v169;
									v171 = and_r(v139, v170);
									v172 = bsl_r(v171, splat(if false { u32::MAX } else { 0 }), v122);
									v173 = orr_r(v123, v171);
									v174 = bic_r(v139, v173);
									v175 = any(&v174);
									if v175 {
										'b26: {
											v177 = ceq_r(v150, splat(4u32 as u32));
											v179 = orr_r(v177, ceq_r(v150, splat(5u32 as u32)));
											v180 = v179;
											v181 = and_r(v174, v180);
											v182 = any(&v181);
											if v182 {
												v191 = i314ba5b23c4ff527(cx, fp.wrapping_add(10752), v181[0], v181[1], a0, v29, v38[0], v38[1], v96[0], v96[1], v105[0], v105[1], v119);
												v192 = add_r(v147, splat(8u32 as u32));
												v195 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v181, v192), 1);
												v196 = cat_w(v195, R([vdupq_n_u32(0); 2]));
												v197 = add_r(v147, splat(12u32 as u32));
												v200 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v181, v197), 1);
												v205 = bsl_w(v181, orr_r(v196, shl64(cat_w(v200, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v124);
												v207 = bsl_r(v181, ne64(v191, v205), v179);
												(v210, v211) = (v207, v205);
												break 'b26;
											} else {
												(v210, v211) = (v179, v124);
												break 'b26;
											}
										}
										v212 = v210;
										v213 = and_r(v174, v212);
										v214 = bsl_r(v213, splat(if false { u32::MAX } else { 0 }), v172);
										v215 = orr_r(v173, v213);
										(v185, v186, v187) = (v215, v214, v211);
										break 'b25;
									} else {
										(v185, v186, v187) = (v173, v172, v124);
										break 'b25;
									}
								}
								v188 = bic_r(v139, v185);
								v189 = any(&v188);
								if v189 {
									v217 = v119.wrapping_add(1u32);
									(v118, v119, v120, v121, v122, v123, v124) = (v188, v217, v136, v147, v186, v185, v187);
									continue 'l12;
								} else {
									(v127, v128) = (v185, v186);
									break 'b17;
								}
							} else {
								(v127, v128) = (v123, v122);
								break 'b17;
							}
						} else {
							(v127, v128) = (v123, v122);
							break 'b17;
						}
					}
					v129 = bic_r(v110, v127);
					v130 = bsl_r(v129, splat(if true { u32::MAX } else { 0 }), v128);
					v114 = v130;
					break 'b11;
				}
			} else {
				v114 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v114 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v114;
}

/// `k0_doc`, called.
pub(super) unsafe extern "C" fn i664ac53cc8d24bee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a3);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = { let c0: R<2> = (lo::<2, 4>(v20)); i5d43ccd5fd22b4ad(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, c0[0], c0[1]) };
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = { let c0: R<2> = (lo::<2, 4>(v34)); i5d43ccd5fd22b4ad(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, c0[0], c0[1]) };
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = { let c0: R<2> = (lo::<2, 4>(v54)); i5d43ccd5fd22b4ad(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, c0[0], c0[1]) };
	v57 = fla((fp as u64).wrapping_add(19200), 168);
	stj_u64(v0, add64(v22, v28), |j| (((fp as u64).wrapping_add(19200)).wrapping_add(j as u64 * 168)) as *mut u8);
	v61 = fla((fp as u64).wrapping_add(19208), 168);
	stj_u64(v0, add64(v36, v42), |j| (((fp as u64).wrapping_add(19208)).wrapping_add(j as u64 * 168)) as *mut u8);
	v65 = fla((fp as u64).wrapping_add(19216), 168);
	stj_u64(v0, v56, |j| (((fp as u64).wrapping_add(19216)).wrapping_add(j as u64 * 168)) as *mut u8);
	v67 = fla((fp as u64).wrapping_add(19224), 168);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19224)).wrapping_add(j as u64 * 168)) as *mut u8);
	v69 = ld_u64(((fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	{ let c0: R<4> = add64(v57, splat64(32u64 as u64)); i2ff36f7880f49ce7(cx, fp.wrapping_add(30208), v0[0], v0[1], v69[0], v69[1], v69[2], v69[3], v48[0], v48[1], v48[2], v48[3], c0[0], c0[1], c0[2], c0[3]) };
	v72 = fla((fp as u64).wrapping_add(24576), 168);
	cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((fp as u64).wrapping_add(6400), 168);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((fp as u64).wrapping_add(11776), 168);
	cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `span_set`, called.
pub(super) unsafe extern "C" fn i66a3fe06ce5647df(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u32) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `house_probe`'s chunk of every lane.
pub(super) unsafe fn i66d1b51c8b8d6322(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i1158db7671e194b1(cx, fp.wrapping_add(8192), v1[0], v1[1], v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn i66de3f004b0ce84b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v33: R<4>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		stg_u64_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v22, 1, v0, a3);
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 2]))));
		stg_u32_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v29, 1, v0, (lo::<2, 4>(a3)));
		return ;
	}
}

/// `clif_rows_put`, called.
pub(super) unsafe extern "C" fn i670118167ac123d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v46: bool;
	let mut v56: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b5: {
		v3 = k;
		v12 = add_r(a1, splat(4u32 as u32));
		v15 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v12), 1);
		v16 = add_r(a1, splat(20u32 as u32));
		v19 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
		v21 = and_r(clt_r(a2, v15), splat(1));
		v28 = cne_r(and_r(and_r(v21, and_r(clt_r(splat(a3 as u32), v19), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = ie60e3bf03e7bf1e4(cx, fp.wrapping_add(6144), v29[0], v29[1], a0, a1[0], a1[1], a2[0], a2[1], a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = i7363a7cb2ce4dfaf(cx, fp.wrapping_add(6144), v29[0], v29[1], a0, a1[0], a1[1], a3);
				v39 = cne_r(and_r(ceq_r(v35, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v40 = and_r(v29, v39);
				v41 = bic_r(v29, v39);
				v42 = any(&v40);
				if v42 {
					v48 = lo::<2, 4>(a4);
					v49 = cat_w(v34, R([vdupq_n_u32(0); 2]));
					{ let c0: R<4> = cat_w(v48, R([vdupq_n_u32(0); 2])); ibf4d4eba4e05e1fa(cx, fp.wrapping_add(6144), v40[0], v40[1], a0, v49[0], v49[1], v49[2], v49[3], c0[0], c0[1], c0[2], c0[3]) };
					v52 = bsl_r(v40, splat(1u32 as u32), splat(0u32 as u32));
					v55 = v52;
					break 'b6;
				} else {
					v55 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b12: {
				v56 = any(&v41);
				if v56 {
					{ let c0: R<4> = cat_w(v34, R([vdupq_n_u32(0); 2])); i1c5215ffc2074d3e(cx, fp.wrapping_add(6144), v41[0], v41[1], a0, c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], a4[2], a4[3]) };
					v60 = bsl_r(v41, splat(1u32 as u32), v55);
					v63 = v60;
					break 'b12;
				} else {
					v63 = v55;
					break 'b12;
				}
			}
			v64 = bsl_r(v29, v63, splat(0u32 as u32));
			v45 = v64;
			break 'b5;
		} else {
			v45 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v46 = any(&v30);
		if v46 {
			v68 = { let c0: R<4> = cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])); i10658e5ecb872d02(cx, fp.wrapping_add(6144), v30[0], v30[1], a0, c0[0], c0[1], c0[2], c0[3], 1u32) };
			v69 = bsl_r(v30, splat(0u32 as u32), v45);
			v72 = v69;
			break 'b11;
		} else {
			v72 = v45;
			break 'b11;
		}
	}
	return v72;
}

/// `refs_header_inner`, called.
pub(super) unsafe extern "C" fn i671bf632fa38d1b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let mut v5: R<2>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(20480), v5[0], v5[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i386f64506821c5ba(cx, fp.wrapping_add(20480), v5[0], v5[1], a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(20480), v5[0], v5[1], a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v102 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v97[0], v97[1], v48, v101);
				i4cb43fe64da248f5(cx, fp.wrapping_add(20480), v97[0], v97[1], v102, v65.wrapping_add(0u64), 30u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_first`, called.
pub(super) unsafe extern "C" fn i6738e1fec6c959cb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}

/// `own_row`, called.
pub(super) unsafe extern "C" fn i673ae315145f7b08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v8: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v53: bool;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: i64;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v77: R<2>;
	let mut v119: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<4>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v121: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v191: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v231: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v239: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v181: R<2>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i9688b29dabaf7586(cx, fp.wrapping_add(11776), v64[0], v64[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v50[0], v50[1], a2[0], a2[1]);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<2, 4>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = iff06ca1a26d8577a(cx, fp.wrapping_add(11776), v99[0], v99[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v105[0], v105[1]);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = R(core::array::from_fn(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
										v131 = ia3cb574f3a84b9d7(cx, fp.wrapping_add(11776), v125[0], v125[1], a1[0], a1[1], a1[2], a1[3], v130[0], v130[1], v105[0], v105[1]);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = ia3cb574f3a84b9d7(cx, fp.wrapping_add(11776), v157[0], v157[1], a1[0], a1[1], a1[2], a1[3], v143[0], v143[1], v105[0], v105[1]);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = i9688b29dabaf7586(cx, fp.wrapping_add(11776), v168[0], v168[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v143[0], v143[1], a2[0], a2[1]);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = iff06ca1a26d8577a(cx, fp.wrapping_add(11776), v198[0], v198[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v207[0], v207[1]);
									v211 = i999a02521d33d465(cx, fp.wrapping_add(11776), v198[0], v198[1], v202[0], v202[1], v202[2], v202[3], 0u32, v188[0], v188[1], v188[2], v188[3], v209[0], v209[1], v209[2], v209[3]);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = i22e0a49e3de5955c(cx, fp.wrapping_add(11776), v113[0], v113[1], v192[0], v192[1], v192[2], v192[3], 0u32, 0u32, v191[0], v191[1], v191[2], v191[3]);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<2, 4>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = { let c0: R<2> = splat(0u32 as u32); let c1: R<2> = add_r((lo::<2, 4>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)); iaeede52f6f082738(cx, fp.wrapping_add(11776), v235[0], v235[1], v239[0], v239[1], v239[2], v239[3], 0u32, c0[0], c0[1], c1[0], c1[1]) };
										v244 = i9688b29dabaf7586(cx, fp.wrapping_add(11776), v235[0], v235[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v243[0], v243[1], a2[0], a2[1]);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `text_hex`, called.
pub(super) unsafe extern "C" fn i6759dc84873e70ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<2>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<2>;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 2]);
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
					(v38, v39, v40, v41) = (v30, v11, v12, 0u64);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v40, v4);
								(v76, v77, v78) = (v69, 4294967295u32, v41);
								break 'b20;
							} else {
								v71 = v41.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v40, v4);
									(v76, v77, v78) = (v82, 4294967295u32, v73);
									break 'b20;
								} else {
									(v76, v77, v78) = (v40, v39, v73);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v77, v76, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v78, v77);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v78, v77);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v78, v77);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v12, 0u64, v11);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `enc_run_start`, called.
pub(super) unsafe extern "C" fn i680e244202ea536a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v16: i64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: bool;
	let mut v97: R<2>;
	let mut v125: R<2>;
	v1 = k;
	v7 = 0u32;
	v11 = R([vdupq_n_u32(0); 2]);
	v16 = 0i64;
	v18 = lda_u64_o(add64(a0, splat64(240u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1))));
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32_o(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = { let c0: R<2> = sub_r(v30, splat(1u32 as u32)); id6ad3b41eaf029e6(cx, fp.wrapping_add(15360), v49[0], v49[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v7 as u32), v11);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = id6ad3b41eaf029e6(cx, fp.wrapping_add(15360), v102[0], v102[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v88[0], v88[1]);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v125 = add_r(v88, splat(1u32 as u32));
							(v87, v88, v89, v90, v91, v92) = (v120, v125, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `wv_wave`, called.
pub(super) unsafe extern "C" fn i6840ccdfc504c9be(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `chains_finish_items`'s chunk of every lane.
pub(super) unsafe fn i685090b37b841524(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i486ec5c8c611b8d6(cx, fp.wrapping_add(8192), v1[0], v1[1], v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64[0], v64[1]);
	return;
}

/// `consolidate_header_items`'s chunk of every lane.
pub(super) unsafe fn i68c152b2170f1ab4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ic7d271b460cfe9f7(cx, fp.wrapping_add(8192), v1[0], v1[1], v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64[0], v64[1]);
	return;
}

/// `runs_same`, called.
pub(super) unsafe extern "C" fn i68d7264aa26c5a66(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = ie1691c7da75cbff1(cx, fp.wrapping_add(2048), v15[0], v15[1], a0, a1[0], a1[1], v16);
				v20 = ie1691c7da75cbff1(cx, fp.wrapping_add(2048), v15[0], v15[1], a0, a2[0], a2[1], v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `sk_atomic_register`, called.
pub(super) unsafe extern "C" fn i68d8bd09e7f35861(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	v0 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(80u64);
	v12 = and_r(a1, splat(((!3u32)) as u32));
	v14 = add64(splat64(v10 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
	v16 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v17 = ldg_u32_o((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v12), 1);
	(v19, v20, v21, v22) = (v0, v17, v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v26 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v27 = and_r(v19, v26);
			v28 = orr_r(v21, v27);
			v29 = bic_r(v19, v28);
			v30 = any(&v29);
			if v30 {
				v34 = and_r(v20, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))));
				v37 = { let a = at(0u64.wrapping_add((v10 as u64)), v12, 1); let xs = words2(v20); let ys = words2(orr_r(v34, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))))); let b = bits(&v29); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v38 = bsl_r(v29, v37, v22);
				v40 = ceq_r(v38, v20);
				v41 = and_r(v29, v40);
				v42 = orr_r(v28, v41);
				v43 = bic_r(v29, v42);
				v44 = bsl_r(v43, v38, v20);
				(v47, v48, v49) = (v42, v44, v38);
				break 'b4;
			} else {
				(v47, v48, v49) = (v28, v20, v22);
				break 'b4;
			}
		}
		v50 = bic_r(v19, v47);
		v51 = any(&v50);
		if v51 {
			(v19, v20, v21, v22) = (v50, v48, v47, v49);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `wave_join_count_inner`, called.
pub(super) unsafe extern "C" fn i68faf93ee2451bb2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<2>;
	let mut v156: u32;
	let mut v160: R<2>;
	let mut v162: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(24576), v10[0], v10[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i386f64506821c5ba(cx, fp.wrapping_add(24576), v10[0], v10[1], a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(24576), v10[0], v10[1], a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v95 = (fp as u64).wrapping_add(19712);
			v96 = v71.wrapping_add(24u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v10[0], v10[1], v57, v97);
			v100 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v10[0], v10[1], v57, v100);
			v103 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v106 = (fp as u64).wrapping_add(21248);
			i93a820c1c2c08525(cx, fp.wrapping_add(24576), v10[0], v10[1], v71, v98, v101, 8u32, v103, v105);
			v108 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 48);
			core::ptr::copy((v106 as u64) as *const u8, (v95 as u64) as *mut u8, 48);
			v113 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v118 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v10, v120);
			v122 = bic_r(v10, v121);
			v123 = any(&v122);
			if v123 {
				v126 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v122[0], v122[1], v57, v126);
				v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v130 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v122[0], v122[1], v57, v129);
				v131 = v71.wrapping_add(20u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v122[0], v122[1], v57, v132);
				v134 = (((v74 as u64)) as *const u32).read_unaligned();
				v135 = ibbb3d4af87395426(cx, fp.wrapping_add(24576), v122[0], v122[1], v127, v133, v130, v113[0], v113[1], v134, 2u32);
				v137 = ceq_r(v135, splat(4294967295u32 as u32));
				v138 = and_r(v122, v137);
				v139 = orr_r(v121, v138);
				v140 = bic_r(v122, v139);
				v141 = any(&v140);
				if v141 {
					v145 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v145);
					v148 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v149 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v148);
					v150 = (((v131 as u64)) as *const u32).read_unaligned();
					v151 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v150);
					v152 = (((v96 as u64)) as *const u32).read_unaligned();
					v153 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v152);
					v154 = if270b3bcc9a4122b(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v127, v146, v149, v151, v153, v95, v130, v113[0], v113[1], v135[0], v135[1], 2u32, 0u64, 0u32);
					v156 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v113), splat(3u32 as u32))));
					v162 = add64(splat64(v130 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v160, 1, v140, orr_r(splat(536870912u32 as u32), v154));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `sk_group_emit`, called.
pub(super) unsafe extern "C" fn i691a685a233cbf63(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v9: R<2>;
	let mut v17: u32;
	let mut v25: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v107: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v142: R<2>;
	let mut v153: bool;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v155: R<2>;
	let mut v174: R<2>;
	let mut v165: R<2>;
	let mut v156: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v169: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v190: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v344: u64;
	let mut v345: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v347: bool;
	let mut v208: u32;
	let mut v211: bool;
	let mut v353: bool;
	let mut v545: u64;
	let mut v549: u64;
	let mut v547: u64;
	let mut v215: u64;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v238: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v355: R<2>;
	let mut v225: u64;
	let mut v228: u64;
	let mut v230: i64;
	let mut v232: i64;
	let mut v233: i64;
	let mut v236: u64;
	let mut v364: u64;
	let mut v367: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v356: u32;
	let mut v553: u32;
	let mut v246: u32;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v242: u32;
	let mut v243: u64;
	let mut v248: i64;
	let mut v249: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v559: bool;
	let mut v244: u32;
	let mut v268: u32;
	let mut v302: R<2>;
	let mut v397: R<2>;
	let mut v399: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v561: R<2>;
	let mut v256: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v270: R<2>;
	let mut v305: R<2>;
	let mut v341: R<2>;
	let mut v402: u64;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v562: u32;
	let mut v266: u32;
	let mut v285: u32;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v309: R<4>;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v277: u64;
	let mut v310: u64;
	let mut v313: u64;
	let mut v315: i64;
	let mut v317: i64;
	let mut v318: i64;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v325: i64;
	let mut v327: R<2>;
	let mut v407: u32;
	let mut v410: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v333: u32;
	let mut v415: u64;
	let mut v423: u32;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: u64;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v604: i64;
	let mut v606: i64;
	let mut v607: i64;
	let mut v611: R<2>;
	let mut v600: u64;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v470: bool;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v616: u32;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v472: R<2>;
	let mut v517: R<2>;
	let mut v622: u64;
	let mut v631: i64;
	let mut v633: i64;
	let mut v634: i64;
	let mut v637: u64;
	let mut v641: u32;
	let mut v484: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v491: R<2>;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v647: u32;
	let mut v648: u64;
	let mut v644: u32;
	let mut v645: R<2>;
	let mut v488: R<4>;
	let mut v494: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<2>;
	let mut v649: u32;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v496: R<2>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v653: u64;
	let mut v508: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v537: u32;
	let mut v512: R<4>;
	'b4: {
		v9 = k;
		v17 = 0u32;
		v25 = 0u64;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i0815ca63a67e0b8b(cx, fp.wrapping_add(4608), v65[0], v65[1], a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 2])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words2(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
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
		} else {
			break 'b20;
		}
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111, v112, v113) = (0u32, splat64(v25 as u64), splat(v17 as u32), splat(v84 as u32));
	'l23: loop {
		'b30: {
			v114 = add_r(splat(v110 as u32), a3);
			v115 = clt_r(v114, splat(256u32 as u32));
			v116 = v115;
			v117 = and_r(v9, v116);
			v118 = bic_r(v9, v116);
			v119 = any(&v117);
			if v119 {
				v123 = a0.wrapping_add(336u64);
				v127 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v117, v114), 4);
				v128 = sx64(v127);
				v129 = shl64(v128, ((1i64 as i64) as u32) % 64);
				v133 = bsl_w(v117, eor_r(v129, sar64(v128, ((63i64 as i64) as u32) % 64)), v111);
				v136 = v133;
				break 'b30;
			} else {
				v136 = v111;
				break 'b30;
			}
		}
		'b34: {
			v137 = bsl_w(v118, splat64(0u64 as u64), v136);
			v138 = fla((fp as u64).wrapping_add(2816), 8);
			if v119 {
				(v150, v151, v152) = (v117, v137, splat(1u32 as u32));
				'l33: loop {
					'b41: {
						v153 = any(&v150);
						if v153 {
							v159 = ge64(v151, splat64(128u64 as u64));
							v160 = and_r(v150, v159);
							v161 = any(&v160);
							if v161 {
								v165 = bsl_r(v160, add_r(v152, splat(1u32 as u32)), v152);
								if v161 {
									v169 = bsl_w(v160, shr64(v151, (7u64 as u32) % 64), v151);
									(v150, v151, v152) = (v160, v169, v165);
									continue 'l33;
								} else {
									v155 = v165;
									break 'b41;
								}
							} else {
								v155 = v152;
								break 'b41;
							}
						} else {
							v155 = v152;
							break 'b41;
						}
					}
					v156 = bsl_r(v117, v155, v112);
					v142 = v156;
					break 'b34;
				}
			} else {
				v142 = v112;
				break 'b34;
			}
		}
		'b42: {
			v143 = bsl_r(v118, splat(0u32 as u32), v142);
			v144 = fla((fp as u64).wrapping_add(3072), 8);
			i2b9c99b53d268848(cx, fp.wrapping_add(4608), v9[0], v9[1], v143[0], v143[1], a3[0], a3[1], a4, a5);
			v146 = fla((fp as u64).wrapping_add(7680), 8);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v174 = v115;
				break 'b42;
			} else {
				v174 = splat(if v48 { u32::MAX } else { 0 });
				break 'b42;
			}
		}
		'b47: {
			v175 = v174;
			v176 = and_r(v9, v175);
			v177 = any(&v176);
			if v177 {
				v179 = add_r(splat(a2 as u32), v113);
				v180 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v182 = { let c0: R<2> = add_r(v179, v180); i97c8c2f78560987a(cx, fp.wrapping_add(4608), v176[0], v176[1], a1, c0[0], c0[1], v137[0], v137[1], v137[2], v137[3]) };
				break 'b47;
			} else {
				break 'b47;
			}
		}
		'b52: {
			v185 = fla((fp as u64).wrapping_add(2820), 8);
			v186 = ld_u32(((fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v187 = add_r(v113, v186);
			v188 = any(&v9);
			if v188 {
				v190 = v110.wrapping_add(a4);
				if v188 {
					if ((v190 < 256u32)) {
						(v110, v111, v112, v113) = (v190, v137, v143, v187);
						continue 'l23;
					} else {
						break 'b52;
					}
				} else {
					break 'b52;
				}
			} else {
				break 'b52;
			}
		}
		'b127: {
			if ((v37 == 0u32)) {
				'b62: {
					v199 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v200 = (v199 as u32);
					v201 = (v200 as u64);
					if ((v201 >= 128u64)) {
						(v206, v207) = (1u32, v201);
						'l61: loop {
							v208 = v206.wrapping_add(1u32);
							if v188 {
								v215 = v207.wrapping_shr(7u64 as u32);
								if v188 {
									if ((v215 >= 128u64)) {
										(v206, v207) = (v208, v215);
										continue 'l61;
									} else {
										v210 = v208;
										break 'b62;
									}
								} else {
									v210 = v208;
									break 'b62;
								}
							} else {
								v210 = v208;
								break 'b62;
							}
						}
					} else {
						v210 = 1u32;
						break 'b62;
					}
				}
				'b76: {
					v211 = (0u32 < v200);
					if v211 {
						(v223, v224) = (0u32, splat(v210 as u32));
						'l75: loop {
							'b95: {
								v225 = a0.wrapping_add(1360u64);
								v228 = v225.wrapping_add((((v223 as u64)).wrapping_mul(16u64)));
								v230 = (((v228.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v232 = (((v230 as u64)) as i64);
								v233 = v232.wrapping_shl((1i64 as i64) as u32);
								v236 = (((v233 ^ v232.wrapping_shr((63i64 as i64) as u32))) as u64);
								if v188 {
									if ((v236 >= 128u64)) {
										(v242, v243) = (1u32, v236);
										'l99: loop {
											v244 = v242.wrapping_add(1u32);
											if v188 {
												v256 = v243.wrapping_shr(7u64 as u32);
												if v188 {
													if ((v256 >= 128u64)) {
														(v242, v243) = (v244, v256);
														continue 'l99;
													} else {
														v246 = v244;
														break 'b95;
													}
												} else {
													v246 = v244;
													break 'b95;
												}
											} else {
												v246 = v244;
												break 'b95;
											}
										}
									} else {
										v246 = 1u32;
										break 'b95;
									}
								} else {
									v246 = 1u32;
									break 'b95;
								}
							}
							'b112: {
								v248 = (((v228.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v249 = (v248 as u64);
								if v188 {
									if ((v249 >= 128u64)) {
										(v264, v265) = (1u32, v249);
										'l122: loop {
											v266 = v264.wrapping_add(1u32);
											if v188 {
												v277 = v265.wrapping_shr(7u64 as u32);
												if v188 {
													if ((v277 >= 128u64)) {
														(v264, v265) = (v266, v277);
														continue 'l122;
													} else {
														v268 = v266;
														break 'b112;
													}
												} else {
													v268 = v266;
													break 'b112;
												}
											} else {
												v268 = v266;
												break 'b112;
											}
										}
									} else {
										v268 = 1u32;
										break 'b112;
									}
								} else {
									v268 = 1u32;
									break 'b112;
								}
							}
							v270 = add_r(v224, splat(v246.wrapping_add(v268) as u32));
							if v188 {
								v285 = v223.wrapping_add(1u32);
								if v188 {
									if ((v285 < v200)) {
										(v223, v224) = (v285, v270);
										continue 'l75;
									} else {
										v238 = v270;
										break 'b76;
									}
								} else {
									v238 = v270;
									break 'b76;
								}
							} else {
								v238 = v270;
								break 'b76;
							}
						}
					} else {
						v238 = splat(v210 as u32);
						break 'b76;
					}
				}
				'b96: {
					if v48 {
						v293 = ceq_r(a3, splat(0u32 as u32));
						v296 = v293;
						break 'b96;
					} else {
						v296 = splat(if v48 { u32::MAX } else { 0 });
						break 'b96;
					}
				}
				'b115: {
					v297 = v296;
					v298 = and_r(v9, v297);
					v299 = any(&v298);
					if v299 {
						v302 = { let c0: R<2> = add_r(splat(a2 as u32), v187); let c1: R<4> = splat64(v201 as u64); i97c8c2f78560987a(cx, fp.wrapping_add(4608), v298[0], v298[1], a1, c0[0], c0[1], c1[0], c1[1], c1[2], c1[3]) };
						if v299 {
							if v211 {
								(v307, v308, v309) = (v302, 0u32, splat64(v25 as u64));
								'l140: loop {
									v310 = a0.wrapping_add(1360u64);
									v313 = v310.wrapping_add((((v308 as u64)).wrapping_mul(16u64)));
									v315 = (((v313.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v317 = (((v315 as u64)) as i64);
									v318 = v317.wrapping_shl((1i64 as i64) as u32);
									v322 = bsl_w(v298, splat64(((((v318 ^ v317.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64), v309);
									v323 = i97c8c2f78560987a(cx, fp.wrapping_add(4608), v298[0], v298[1], a1, v307[0], v307[1], v322[0], v322[1], v322[2], v322[3]);
									v325 = (((v313.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v327 = { let c0: R<4> = splat64(((v325 as u64)) as u64); i97c8c2f78560987a(cx, fp.wrapping_add(4608), v298[0], v298[1], a1, v323[0], v323[1], c0[0], c0[1], c0[2], c0[3]) };
									if v299 {
										v333 = v308.wrapping_add(1u32);
										if v299 {
											if ((v333 < v200)) {
												(v307, v308, v309) = (v327, v333, v322);
												continue 'l140;
											} else {
												break 'b115;
											}
										} else {
											break 'b115;
										}
									} else {
										break 'b115;
									}
								}
							} else {
								break 'b115;
							}
						} else {
							break 'b115;
						}
					} else {
						break 'b115;
					}
				}
				v305 = add_r(v187, v238);
				v341 = v305;
				break 'b127;
			} else {
				if ((v37 == 2u32)) {
					v344 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v345 = (v344 as u32);
					(v349, v350, v351, v352) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l63: loop {
						'b79: {
							v353 = any(&v349);
							if v353 {
								v359 = clt_r(v350, splat(v345 as u32));
								v360 = and_r(v349, v359);
								v361 = any(&v360);
								if v361 {
									v364 = a0.wrapping_add(18768u64);
									v367 = add64(splat64(v364 as u64), mul64(cat_w(v350, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v369 = ld_u64((0u64.wrapping_add((v364 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v360, v350), 16);
									v370 = ne64(v369, splat64((-1i64 as i64) as u64));
									v371 = v370;
									v372 = and_r(v360, v371);
									v374 = ld_u64(base_on(&v372, 0u64.wrapping_add((v364 as u64)).wrapping_add(8u64)), ix_on(v372, v350), 16);
									v377 = and_r(v370, lt64s(splat64((0i64 as i64) as u64), v374));
									v378 = and_r(v360, v377);
									v379 = bic_r(v360, v377);
									v381 = bsl_r(v379, splat(0u32 as u32), bsl_r(v378, splat(1u32 as u32), v351));
									v383 = bsl_r(v360, add_r(v352, v381), v352);
									if v361 {
										v386 = add_r(v350, splat(a4 as u32));
										(v349, v350, v351, v352) = (v360, v386, v381, v383);
										continue 'l63;
									} else {
										v355 = v383;
										break 'b79;
									}
								} else {
									v355 = v352;
									break 'b79;
								}
							} else {
								v355 = v352;
								break 'b79;
							}
						}
						'b97: {
							v356 = iff6d1abd5b5387bc(cx, fp.wrapping_add(4608), v9[0], v9[1], v355[0], v355[1], a3[0], a3[1], a4, a5);
							if v48 {
								v389 = ceq_r(a3, splat(0u32 as u32));
								v392 = v389;
								break 'b97;
							} else {
								v392 = splat(if v48 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b116: {
							v393 = v392;
							v394 = and_r(v9, v393);
							v395 = any(&v394);
							if v395 {
								v397 = add_r(splat(a2 as u32), v187);
								v399 = { let c0: R<4> = splat64(((v356 as u64)) as u64); i97c8c2f78560987a(cx, fp.wrapping_add(4608), v394[0], v394[1], a1, v397[0], v397[1], c0[0], c0[1], c0[2], c0[3]) };
								break 'b116;
							} else {
								break 'b116;
							}
						}
						'b142: {
							v402 = (v356 as u64);
							if ((v402 >= 128u64)) {
								(v405, v406) = (1u32, v402);
								'l141: loop {
									v407 = v405.wrapping_add(1u32);
									if v188 {
										v415 = v406.wrapping_shr(7u64 as u32);
										if v188 {
											if ((v415 >= 128u64)) {
												(v405, v406) = (v407, v415);
												continue 'l141;
											} else {
												v409 = v407;
												break 'b142;
											}
										} else {
											v409 = v407;
											break 'b142;
										}
									} else {
										v409 = v407;
										break 'b142;
									}
								}
							} else {
								v409 = 1u32;
								break 'b142;
							}
						}
						v410 = add_r(v187, splat(v409 as u32));
						if ((0u32 < v345)) {
							(v423, v424, v425, v426, v427) = (0u32, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), v410);
							'l162: loop {
								'b175: {
									v428 = add_r(splat(v423 as u32), a3);
									v429 = clt_r(v428, splat(v345 as u32));
									v430 = v429;
									v431 = and_r(v9, v430);
									v432 = a0.wrapping_add(18768u64);
									v435 = add64(splat64(v432 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v436 = add64(v435, splat64(0u64 as u64));
									v437 = ld_u64(base_on(&v431, 0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)), ix_on(v431, v428), 16);
									v439 = and_r(v429, ne64(v437, splat64((-1i64 as i64) as u64)));
									v440 = v439;
									v441 = and_r(v9, v440);
									v442 = add64(v435, splat64(8u64 as u64));
									v443 = ld_u64(base_on(&v441, 0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)), ix_on(v441, v428), 16);
									v445 = and_r(v439, lt64s(splat64((0i64 as i64) as u64), v443));
									v446 = fla((fp as u64).wrapping_add(3328), 8);
									v447 = v445;
									v448 = and_r(v9, v447);
									v449 = bic_r(v9, v447);
									v450 = any(&v448);
									if v450 {
										v454 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v448, v428), 16);
										v455 = v454;
										(v467, v468, v469) = (v448, v455, splat(1u32 as u32));
										'l174: loop {
											'b188: {
												v470 = any(&v467);
												if v470 {
													v478 = ge64(v468, splat64(128u64 as u64));
													v479 = and_r(v467, v478);
													v480 = any(&v479);
													if v480 {
														v484 = bsl_r(v479, add_r(v469, splat(1u32 as u32)), v469);
														if v480 {
															v488 = bsl_w(v479, shr64(v468, (7u64 as u32) % 64), v468);
															(v467, v468, v469) = (v479, v488, v484);
															continue 'l174;
														} else {
															v472 = v484;
															break 'b188;
														}
													} else {
														v472 = v469;
														break 'b188;
													}
												} else {
													v472 = v469;
													break 'b188;
												}
											}
											v473 = bsl_r(v448, v472, v424);
											v474 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v448, v428), 16);
											v475 = v474;
											(v491, v492, v493) = (v448, v475, splat(1u32 as u32));
											'l197: loop {
												'b210: {
													v494 = any(&v491);
													if v494 {
														v502 = ge64(v492, splat64(128u64 as u64));
														v503 = and_r(v491, v502);
														v504 = any(&v503);
														if v504 {
															v508 = bsl_r(v503, add_r(v493, splat(1u32 as u32)), v493);
															if v504 {
																v512 = bsl_w(v503, shr64(v492, (7u64 as u32) % 64), v492);
																(v491, v492, v493) = (v503, v512, v508);
																continue 'l197;
															} else {
																v496 = v508;
																break 'b210;
															}
														} else {
															v496 = v493;
															break 'b210;
														}
													} else {
														v496 = v493;
														break 'b210;
													}
												}
												v497 = bsl_r(v448, v496, v425);
												v499 = bsl_r(v448, add_r(v473, v497), v426);
												(v458, v459, v460) = (v499, v473, v497);
												break 'b175;
											}
										}
									} else {
										(v458, v459, v460) = (v426, v424, v425);
										break 'b175;
									}
								}
								'b189: {
									v461 = bsl_r(v449, splat(0u32 as u32), v458);
									v462 = fla((fp as u64).wrapping_add(3584), 8);
									i2b9c99b53d268848(cx, fp.wrapping_add(4608), v9[0], v9[1], v461[0], v461[1], a3[0], a3[1], a4, a5);
									cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v517 = v445;
										break 'b189;
									} else {
										v517 = splat(if v48 { u32::MAX } else { 0 });
										break 'b189;
									}
								}
								'b205: {
									v518 = v517;
									v519 = and_r(v9, v518);
									v520 = any(&v519);
									if v520 {
										v522 = add_r(splat(a2 as u32), v427);
										v523 = ld_u32(((fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v524 = add_r(v522, v523);
										v525 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v519, v428), 16);
										v527 = i97c8c2f78560987a(cx, fp.wrapping_add(4608), v519[0], v519[1], a1, v524[0], v524[1], v525[0], v525[1], v525[2], v525[3]);
										v528 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v519, v428), 16);
										v530 = i97c8c2f78560987a(cx, fp.wrapping_add(4608), v519[0], v519[1], a1, v527[0], v527[1], v528[0], v528[1], v528[2], v528[3]);
										break 'b205;
									} else {
										break 'b205;
									}
								}
								v533 = fla((fp as u64).wrapping_add(3332), 8);
								v534 = ld_u32(((fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v535 = add_r(v427, v534);
								if v188 {
									v537 = v423.wrapping_add(a4);
									if v188 {
										if ((v537 < v345)) {
											(v423, v424, v425, v426, v427) = (v537, v459, v460, v461, v535);
											continue 'l162;
										} else {
											v341 = v535;
											break 'b127;
										}
									} else {
										v341 = v535;
										break 'b127;
									}
								} else {
									v341 = v535;
									break 'b127;
								}
							}
						} else {
							v341 = v410;
							break 'b127;
						}
					}
				} else {
					'b72: {
						v347 = (v37 == 1u32);
						if v347 {
							v545 = a0.wrapping_add(2384u64);
							v549 = v545;
							break 'b72;
						} else {
							v547 = a0.wrapping_add(51536u64);
							v549 = v547;
							break 'b72;
						}
					}
					'b92: {
						if v347 {
							v553 = 4096u32;
							break 'b92;
						} else {
							v553 = 8192u32;
							break 'b92;
						}
					}
					(v555, v556, v557, v558) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l98: loop {
						'b119: {
							v559 = any(&v555);
							if v559 {
								v565 = clt_r(v556, splat(v553 as u32));
								v566 = and_r(v555, v565);
								v567 = any(&v566);
								if v567 {
									v573 = ld_u32((0u64.wrapping_add((v549 as u64))) as *const u8, ix_on(v566, v556), 4);
									v575 = cne_r(v573, splat(0u32 as u32));
									v576 = and_r(v566, v575);
									v577 = bic_r(v566, v575);
									v579 = bsl_r(v577, splat(0u32 as u32), bsl_r(v576, splat(1u32 as u32), v557));
									v581 = bsl_r(v566, add_r(v558, v579), v558);
									if v567 {
										v584 = add_r(v556, splat(a4 as u32));
										(v555, v556, v557, v558) = (v566, v584, v579, v581);
										continue 'l98;
									} else {
										v561 = v581;
										break 'b119;
									}
								} else {
									v561 = v558;
									break 'b119;
								}
							} else {
								v561 = v558;
								break 'b119;
							}
						}
						'b143: {
							v562 = iff6d1abd5b5387bc(cx, fp.wrapping_add(4608), v9[0], v9[1], v561[0], v561[1], a3[0], a3[1], a4, a5);
							if v48 {
								v587 = ceq_r(a3, splat(0u32 as u32));
								v590 = v587;
								break 'b143;
							} else {
								v590 = splat(if v48 { u32::MAX } else { 0 });
								break 'b143;
							}
						}
						'b165: {
							v591 = v590;
							v592 = and_r(v9, v591);
							v593 = any(&v592);
							if v593 {
								v595 = add_r(splat(a2 as u32), v187);
								v597 = { let c0: R<4> = splat64(((v562 as u64)) as u64); i97c8c2f78560987a(cx, fp.wrapping_add(4608), v592[0], v592[1], a1, v595[0], v595[1], c0[0], c0[1], c0[2], c0[3]) };
								if v347 {
									v604 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v606 = (((v604 as u64)) as i64);
									v607 = v606.wrapping_shl((1i64 as i64) as u32);
									v611 = { let c0: R<4> = splat64(((((v607 ^ v606.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64); i97c8c2f78560987a(cx, fp.wrapping_add(4608), v592[0], v592[1], a1, v597[0], v597[1], c0[0], c0[1], c0[2], c0[3]) };
									break 'b165;
								} else {
									break 'b165;
								}
							} else {
								break 'b165;
							}
						}
						'b177: {
							v600 = (v562 as u64);
							if ((v600 >= 128u64)) {
								(v614, v615) = (1u32, v600);
								'l176: loop {
									v616 = v614.wrapping_add(1u32);
									if v188 {
										v622 = v615.wrapping_shr(7u64 as u32);
										if v188 {
											if ((v622 >= 128u64)) {
												(v614, v615) = (v616, v622);
												continue 'l176;
											} else {
												v618 = v616;
												break 'b177;
											}
										} else {
											v618 = v616;
											break 'b177;
										}
									} else {
										v618 = v616;
										break 'b177;
									}
								}
							} else {
								v618 = 1u32;
								break 'b177;
							}
						}
						'b194: {
							if v347 {
								v631 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v633 = (((v631 as u64)) as i64);
								v634 = v633.wrapping_shl((1i64 as i64) as u32);
								v637 = (((v634 ^ v633.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v637 >= 128u64)) {
									(v647, v648) = (1u32, v637);
									'l202: loop {
										v649 = v647.wrapping_add(1u32);
										if v188 {
											v653 = v648.wrapping_shr(7u64 as u32);
											if v188 {
												if ((v653 >= 128u64)) {
													(v647, v648) = (v649, v653);
													continue 'l202;
												} else {
													v641 = v649;
													break 'b194;
												}
											} else {
												v641 = v649;
												break 'b194;
											}
										} else {
											v641 = v649;
											break 'b194;
										}
									}
								} else {
									v641 = 1u32;
									break 'b194;
								}
							} else {
								v641 = 0u32;
								break 'b194;
							}
						}
						v644 = (words2(add_r(v187, splat(v618.wrapping_add(v641) as u32)))[first(&v9) & 7] as u32);
						v645 = ic65e2e82b1069443(cx, fp.wrapping_add(4608), v9[0], v9[1], v549, v553, a1, a2, v644, a3[0], a3[1], a4, a5);
						v341 = v645;
						break 'b127;
					}
				}
			}
		}
		return v341;
	}
}

/// `wave_filter_count_items_inner`, called.
pub(super) unsafe extern "C" fn i69b63993c99e3bf0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(20480), v7[0], v7[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words2(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ie1a04c412fb097b9(cx, fp.wrapping_add(28672), v108[0], v108[1], v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words2(v152)[first(&v58) & 7] as u32);
						i251bb5003ad8bb42(cx, fp.wrapping_add(20480), v58[0], v58[1], v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i335d7c3eecba3de1(cx, fp.wrapping_add(20480), v58[0], v58[1], a5, a3);
		return ;
	} else {
		return ;
	}
}

