//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_single`, called.
pub(super) unsafe extern "C" fn idd5a4382a2bdbd0f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v16: bool;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v44: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v188: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = (l64(a1)[first(&v3) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); id60d3efde5605b31(cx, fp.wrapping_add(10752), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
			(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43) = (v3, v28, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v16 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v34);
					if v44 {
						v53 = cne_r(v35, splat(4294967295u32 as u32));
						v54 = and_r(v34, v53);
						v55 = any(&v54);
						if v55 {
							'b12: {
								v58 = add64(a0, splat64(180u64 as u64));
								v59 = lda_u32(v58, v54);
								v60 = ib06a2937320f98ce(cx, fp.wrapping_add(28160), v54[0], v54[1], a0[0], a0[1], a0[2], a0[3], v59[0], v59[1], v35[0], v35[1]);
								v61 = fla((fp as u64).wrapping_add(24832), 80);
								v62 = (l64(a0)[first(&v54) & 7] as u64);
								v64 = eq64(a0, splat64(v62 as u64));
								v65 = bic_r(v54, v64);
								v66 = any(&v65);
								if v66 {
									ib0ec11232fe36986(cx, fp.wrapping_add(28160), v54[0], v54[1], a0[0], a0[1], a0[2], a0[3], v60[0], v60[1]);
									v70 = fla((fp as u64).wrapping_add(36864), 80);
									cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(36864), &v54, 80);
									break 'b12;
								} else {
									icf939e100a32448a(cx, fp.wrapping_add(28160), v54[0], v54[1], v62, v60[0], v60[1]);
									v74 = fla((fp as u64).wrapping_add(36864), 80);
									cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(36864), &v54, 80);
									break 'b12;
								}
							}
							'b15: {
								v77 = { let c0: R<2> = splat(2u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(28160), v54[0], v54[1], v61[0], v61[1], v61[2], v61[3], v35[0], v35[1], c0[0], c0[1]) };
								v78 = bsl_w(v54, v77, v36);
								v79 = lda_u32(v58, v54);
								v80 = ib06a2937320f98ce(cx, fp.wrapping_add(28160), v54[0], v54[1], a0[0], a0[1], a0[2], a0[3], v79[0], v79[1], v35[0], v35[1]);
								if v66 {
									ib0ec11232fe36986(cx, fp.wrapping_add(28160), v54[0], v54[1], a0[0], a0[1], a0[2], a0[3], v80[0], v80[1]);
									v83 = fla((fp as u64).wrapping_add(36864), 80);
									cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(36864), &v54, 80);
									break 'b15;
								} else {
									icf939e100a32448a(cx, fp.wrapping_add(28160), v54[0], v54[1], v62, v80[0], v80[1]);
									v87 = fla((fp as u64).wrapping_add(36864), 80);
									cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(36864), &v54, 80);
									break 'b15;
								}
							}
							'b18: {
								v90 = { let c0: R<2> = splat(3u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(28160), v54[0], v54[1], v61[0], v61[1], v61[2], v61[3], v35[0], v35[1], c0[0], c0[1]) };
								v91 = bsl_w(v54, v90, v37);
								v92 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v38);
								v93 = lda_u32(v58, v54);
								v94 = ib06a2937320f98ce(cx, fp.wrapping_add(20480), v54[0], v54[1], a0[0], a0[1], a0[2], a0[3], v93[0], v93[1], v35[0], v35[1]);
								v95 = fla((fp as u64).wrapping_add(17152), 80);
								if v66 {
									ib0ec11232fe36986(cx, fp.wrapping_add(20480), v54[0], v54[1], a0[0], a0[1], a0[2], a0[3], v94[0], v94[1]);
									v98 = fla((fp as u64).wrapping_add(29184), 80);
									cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(29184), &v54, 80);
									break 'b18;
								} else {
									icf939e100a32448a(cx, fp.wrapping_add(20480), v54[0], v54[1], v62, v94[0], v94[1]);
									v102 = fla((fp as u64).wrapping_add(29184), 80);
									cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(29184), &v54, 80);
									break 'b18;
								}
							}
							'b23: {
								v105 = { let c0: R<2> = splat(4u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(20480), v54[0], v54[1], v95[0], v95[1], v95[2], v95[3], v35[0], v35[1], c0[0], c0[1]) };
								v106 = ie5ca439ba5c105a0(cx, fp.wrapping_add(10752), v54[0], v54[1], a1[0], a1[1], a1[2], a1[3], v105[0], v105[1], v105[2], v105[3]);
								v107 = v106;
								v108 = and_r(v54, v107);
								v109 = bic_r(v54, v108);
								v110 = bic_r(v109, v39);
								v111 = any(&v110);
								if v111 {
									'b24: {
										v113 = lda_u32(v58, v110);
										v114 = ib06a2937320f98ce(cx, fp.wrapping_add(20480), v110[0], v110[1], a0[0], a0[1], a0[2], a0[3], v113[0], v113[1], v35[0], v35[1]);
										v115 = (l64(a0)[first(&v110) & 7] as u64);
										v117 = eq64(a0, splat64(v115 as u64));
										v118 = bic_r(v110, v117);
										v119 = any(&v118);
										if v119 {
											ib0ec11232fe36986(cx, fp.wrapping_add(20480), v110[0], v110[1], a0[0], a0[1], a0[2], a0[3], v114[0], v114[1]);
											v131 = fla((fp as u64).wrapping_add(29184), 80);
											cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(29184), &v110, 80);
											break 'b24;
										} else {
											icf939e100a32448a(cx, fp.wrapping_add(20480), v110[0], v110[1], v115, v114[0], v114[1]);
											v135 = fla((fp as u64).wrapping_add(29184), 80);
											cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(29184), &v110, 80);
											break 'b24;
										}
									}
									v138 = { let c0: R<2> = splat(5u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(20480), v110[0], v110[1], v95[0], v95[1], v95[2], v95[3], v35[0], v35[1], c0[0], c0[1]) };
									v139 = i3acca4e4d51f9ec8(cx, fp.wrapping_add(10752), v110[0], v110[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v78[0], v78[1], v78[2], v78[3], v91[0], v91[1], v91[2], v91[3]);
									v140 = i6e568d29ed083069(cx, fp.wrapping_add(10752), v110[0], v110[1], a1[0], a1[1], a1[2], a1[3], v138[0], v138[1], v138[2], v138[3], v139[0], v139[1]);
									v142 = ceq_r(v140, splat(4294967295u32 as u32));
									v143 = and_r(v110, v142);
									v144 = bsl_r(v143, splat(if false { u32::MAX } else { 0 }), v40);
									v145 = orr_r(v39, v143);
									v146 = bic_r(v110, v108);
									v147 = bic_r(v146, v145);
									v148 = any(&v147);
									if v148 {
										v150 = { let c0: R<4> = splat64((0i64 as i64) as u64); i9127ca981a47fd3e(cx, fp.wrapping_add(10752), v147[0], v147[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v78[0], v78[1], v78[2], v78[3], v91[0], v91[1], v91[2], v91[3], c0[0], c0[1], c0[2], c0[3]) };
										v152 = ceq_r(v150, splat(4294967295u32 as u32));
										v153 = and_r(v147, v152);
										v154 = bsl_r(v153, splat(if false { u32::MAX } else { 0 }), v144);
										v155 = orr_r(v145, v153);
										v156 = bic_r(v147, v108);
										v157 = bic_r(v156, v155);
										v158 = any(&v157);
										if v158 {
											v161 = cat_w(v150, R([vdupq_n_u32(0); 2]));
											v162 = fla((fp as u64).wrapping_add(9728), 8);
											v163 = i45aa6de9d839cc69(cx, fp.wrapping_add(10752), v157[0], v157[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v161[0], v161[1], v161[2], v161[3], v162[0], v162[1], v162[2], v162[3]);
											v165 = cne_r(v163, splat(1u32 as u32));
											v166 = and_r(v157, v165);
											v167 = bsl_r(v166, splat(if false { u32::MAX } else { 0 }), v154);
											v168 = orr_r(v155, v166);
											v169 = bic_r(v157, v108);
											v170 = bic_r(v169, v168);
											v171 = v41;
											v172 = and_r(v170, v171);
											v173 = ld64n((fp as u64).wrapping_add(9728) as u64);
											v176 = and_r(v41, ne64(v42, v173));
											v177 = and_r(v170, v176);
											v178 = bsl_r(v177, splat(if false { u32::MAX } else { 0 }), v167);
											v179 = orr_r(v168, v177);
											v180 = bic_r(v170, v108);
											v181 = bic_r(v180, v179);
											v182 = bsl_r(v181, splat(if true { u32::MAX } else { 0 }), v43);
											v183 = bsl_r(v181, splat(if true { u32::MAX } else { 0 }), v41);
											v184 = ld64n((fp as u64).wrapping_add(9728) as u64);
											v185 = bsl_w(v181, v184, v42);
											(v122, v123, v124, v125, v126) = (v179, v178, v183, v185, v182);
											break 'b23;
										} else {
											(v122, v123, v124, v125, v126) = (v155, v154, v41, v42, v43);
											break 'b23;
										}
									} else {
										(v122, v123, v124, v125, v126) = (v145, v144, v41, v42, v43);
										break 'b23;
									}
								} else {
									(v122, v123, v124, v125, v126) = (v39, v40, v41, v42, v43);
									break 'b23;
								}
							}
							v127 = bic_r(v54, v122);
							v128 = any(&v127);
							if v128 {
								v188 = id60d3efde5605b31(cx, fp.wrapping_add(10752), v127[0], v127[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v92[0], v92[1], v78[0], v78[1], v78[2], v78[3], v91[0], v91[1], v91[2], v91[3]);
								(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43) = (v127, v188, v78, v91, v92, v122, v123, v124, v125, v126);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v122, v126, v123);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v39, v43, v40);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v39, v43, v40);
						break 'b9;
					}
				}
				v49 = bic_r(v3, v46);
				v50 = bsl_r(v49, v47, v48);
				v32 = v50;
				break 'b4;
			}
		} else {
			v30 = i2b04ffe9e68369d2(cx, fp.wrapping_add(0), v3[0], v3[1], v17, v21, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3]);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `sk_count_in`, called.
pub(super) unsafe extern "C" fn idd6932912b1d25bf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v4: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v88: R<4>;
	let mut v83: R<4>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v139: R<4>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v142: R<4>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v236: R<2>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v192: R<4>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v15 = fla((fp as u64).wrapping_add(1280), 24);
		stj_u64(v4, a0, |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v17 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v4, a1, |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v19 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v4, a2, |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v23 = if95332dc8d48f442(cx, fp.wrapping_add(4608), v4[0], v4[1], v15[0], v15[1], v15[2], v15[3]);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = if95332dc8d48f442(cx, fp.wrapping_add(4608), v28[0], v28[1], v15[0], v15[1], v15[2], v15[3]);
				v32 = v31;
				v33 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v28[0], v28[1], v15[0], v15[1], v15[2], v15[3]);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = if95332dc8d48f442(cx, fp.wrapping_add(4608), v28[0], v28[1], v15[0], v15[1], v15[2], v15[3]);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v28[0], v28[1], v15[0], v15[1], v15[2], v15[3]);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
									continue 'l14;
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
				} else {
					break 'b15;
				}
			}
			v55 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v28[0], v28[1], v15[0], v15[1], v15[2], v15[3]);
			v56 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v97[0], v97[1], v15[0], v15[1], v15[2], v15[3]);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 4]), and_r(v101, splat64(1u64 as u64))));
									v108 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v97[0], v97[1], v15[0], v15[1], v15[2], v15[3]);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v122[0], v122[1], v15[0], v15[1], v15[2], v15[3]);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 4]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v157[0], v157[1], v15[0], v15[1], v15[2], v15[3]);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v157[0], v157[1], v15[0], v15[1], v15[2], v15[3]);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v206[0], v206[1], v15[0], v15[1], v15[2], v15[3]);
												v211 = v210;
												v212 = i37f125c53ea5f8cc(cx, fp.wrapping_add(4608), v206[0], v206[1], v15[0], v15[1], v15[2], v15[3]);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 2]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						sta_u64_o(a4, v231, v128);
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `clif_bloom_hash`, called.
pub(super) unsafe extern "C" fn idd6f93a639922ac0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `wave_filter_count_inner`, called.
pub(super) unsafe extern "C" fn idd7a88ee6dd428fc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v160: u32;
	let mut v164: R<2>;
	let mut v166: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(25088), v11[0], v11[1]);
	v61 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v11, v105);
			v107 = bic_r(v11, v106);
			v108 = any(&v107);
			if v108 {
				v111 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v112 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v107[0], v107[1], v58, v111);
				v114 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v115 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v107[0], v107[1], v58, v114);
				v116 = v72.wrapping_add(20u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v107[0], v107[1], v58, v117);
				v119 = (((v75 as u64)) as *const u32).read_unaligned();
				v120 = { let c0: R<4> = splat64(v112 as u64); let c1: R<4> = splat64(v115 as u64); i44ef0edeed15b263(cx, fp.wrapping_add(25088), v107[0], v107[1], c0[0], c0[1], c0[2], c0[3], v118, c1[0], c1[1], c1[2], c1[3], v98[0], v98[1], v119, 5u32) };
				v122 = ceq_r(v120, splat(4294967295u32 as u32));
				v123 = and_r(v107, v122);
				v124 = orr_r(v106, v123);
				v125 = bic_r(v107, v124);
				v126 = any(&v125);
				if v126 {
					v129 = (fp as u64).wrapping_add(20736);
					v130 = v72.wrapping_add(24u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v125[0], v125[1], v58, v131);
					v134 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v135 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v125[0], v125[1], v58, v134);
					v137 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v139 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
					v142 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v125[0], v125[1], v58, v141);
					v143 = (fp as u64).wrapping_add(22528);
					i18dec6e21a19207b(cx, fp.wrapping_add(25088), v125[0], v125[1], v72, v132, v135, 8u32, v137, v139, v142);
					v145 = (fp as u64).wrapping_add(28672);
					core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 56);
					core::ptr::copy((v143 as u64) as *const u8, (v129 as u64) as *mut u8, 56);
					v149 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v150 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v125[0], v125[1], v58, v149);
					v152 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v153 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v125[0], v125[1], v58, v152);
					v154 = (((v116 as u64)) as *const u32).read_unaligned();
					v155 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v125[0], v125[1], v58, v154);
					v156 = (((v130 as u64)) as *const u32).read_unaligned();
					v157 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v125[0], v125[1], v58, v156);
					v158 = i77cdada43b0121a8(cx, fp.wrapping_add(25088), v125[0], v125[1], v58, v112, v150, v153, v155, v157, v129, v115, v98[0], v98[1], v120[0], v120[1], 5u32);
					v160 = (((v115.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v164 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v160 as u32), v98), splat(3u32 as u32))));
					v166 = add64(splat64(v115 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v115 as u64))) as *mut u8, v164, 1, v125, orr_r(splat(1342177280u32 as u32), v158));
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

/// `consolidate_encruns_inner`, called.
pub(super) unsafe extern "C" fn iddbb125c937191d7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(56832), v5[0], v5[1]);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v5[0], v5[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v5[0], v5[1], v54);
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
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				i1feb2da086cea5a7(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ie1a04c412fb097b9(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i2ce91dbc5485a937(cx, fp.wrapping_add(56832), v97[0], v97[1], v111, v107[0], v107[1]);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ie1a04c412fb097b9(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = ie1a04c412fb097b9(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				{ let c0: R<4> = splat64(v122 as u64); i3eb6b9a96c79df94(cx, fp.wrapping_add(56832), v97[0], v97[1], c0[0], c0[1], c0[2], c0[3], v100[0], v100[1], v100[2], v100[3], v127[0], v127[1]) };
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				{ let c0: R<4> = splat64(v118 as u64); iafe7bff90f2cb267(cx, fp.wrapping_add(56832), v97[0], v97[1], v100[0], v100[1], v100[2], v100[3], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v119[0], v119[1], v119[2], v119[3]) };
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				if410534ecc86fd6d(cx, fp.wrapping_add(56832), v97[0], v97[1], v133[0], v133[1], v133[2], v133[3], v88[0], v88[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `po_key_order`, called.
pub(super) unsafe extern "C" fn ide25f6e30bb81073(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words2(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words2(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
					continue 'l1;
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

/// `rr_child`, called.
pub(super) unsafe extern "C" fn ide585a7fc58fd899(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v21: u32;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u32;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = a0.wrapping_add(8u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = a0.wrapping_add(40u64);
		v14 = (((v11 as u64)) as *const u64).read_unaligned();
		v15 = ieffd8820d6e0c1cb(cx, fp.wrapping_add(2560), v0[0], v0[1], v12, v13, v14, a1);
		if ((v15 != 4294967295u32)) {
			(v18, v19, v20) = (v15, v4, v10);
			'l3: loop {
				'b7: {
					v21 = i615f7ac37c6a6c2e(cx, fp.wrapping_add(2560), v0[0], v0[1], a0, v18);
					if (((((v21 & ((!2147483648u32)))).wrapping_shr(16u32 as u32)) == a2)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, v18);
						break 'b7;
					} else {
						(v37, v38) = (v19, v20);
						break 'b7;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = i542c22d9a60b4784(cx, fp.wrapping_add(1536), v39[0], v39[1], a0, a1, v18);
					if v40 {
						if ((v42 != 4294967295u32)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l3;
						} else {
							(v27, v28) = (v37, v38);
							break 'b4;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b4;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v4, v10);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `atoms_place`, called.
pub(super) unsafe extern "C" fn ide66375f73fed603(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `wv_val`, called.
pub(super) unsafe extern "C" fn ide96e6792f79930e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = lda_u32_o(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v25 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v26 = iac5291c695f5c8ba(cx, fp.wrapping_add(2048), v18[0], v18[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v25[0], v25[1]);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v35 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 2]));
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `drop_part`, called.
pub(super) unsafe extern "C" fn ided7669ac708e89a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: i32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v69: bool;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v87: R<2>;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v237: u64;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v239: u64;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: bool;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v57: u32;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v241: u64;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v243: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v180: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: bool;
	let mut v199: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v205: R<2>;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v231: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v20 = (0u32 < a1);
		if v20 {
			v22 = 0u32;
			'l3: loop {
				'b9: {
					v23 = fla((fp as u64).wrapping_add(18944), 4);
					v24 = (v22 as u64);
					v26 = add64(a0, splat64(v24.wrapping_mul(80u64) as u64));
					v27 = fla((fp as u64).wrapping_add(19200), 4);
					v28 = (l64(v26)[first(&v3) & 7] as u64);
					v30 = eq64(v26, splat64(v28 as u64));
					v31 = bic_r(v3, v30);
					v32 = any(&v31);
					if v32 {
						if474ce58f2f16400(cx, fp.wrapping_add(20480), v3[0], v3[1], v26[0], v26[1], v26[2], v26[3], a2[0], a2[1], a2[2], a2[3]);
						v37 = fla((fp as u64).wrapping_add(24064), 4);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(24064), &v3, 8);
						break 'b9;
					} else {
						icf2dde1f4ddc9b0b(cx, fp.wrapping_add(20480), v3[0], v3[1], v28, a2[0], a2[1], a2[2], a2[3]);
						v41 = fla((fp as u64).wrapping_add(24064), 4);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(24064), &v3, 8);
						break 'b9;
					}
				}
				cpyw((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(19200), &v3, 8);
				v45 = fla((fp as u64).wrapping_add(1536), 4);
				v46 = v24.wrapping_mul(4u64);
				v237 = v46.wrapping_shl(5u64 as u32);
				v47 = add64(v45, splat64(v237 as u64));
				v48 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let v = v48; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v237 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v237 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v50 = fla((fp as u64).wrapping_add(9984), 4);
				v239 = v46.wrapping_shl(5u64 as u32);
				v51 = add64(v50, splat64(v239 as u64));
				v52 = fla((fp as u64).wrapping_add(19072), 4);
				v53 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19072)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let v = v53; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v239 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v239 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v55 = any(&v3);
				if v55 {
					v57 = v22.wrapping_add(1u32);
					if v55 {
						if ((v57 < a1)) {
							v22 = v57;
							continue 'l3;
						} else {
							(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			v69 = any(&v65);
			if v69 {
				if v20 {
					(v71, v72, v73) = (v65, 0u32, splat(4294967295u32 as u32));
					'l15: loop {
						'b29: {
							v74 = fla((fp as u64).wrapping_add(1536), 4);
							v75 = (v72 as u64);
							v76 = v75.wrapping_mul(4u64);
							v241 = v76.wrapping_shl(5u64 as u32);
							v77 = add64(v74, splat64(v241 as u64));
							v78 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
							v79 = fla((fp as u64).wrapping_add(9984), 4);
							v243 = v76.wrapping_shl(5u64 as u32);
							v81 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v243 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
							v82 = clt_r(v78, v81);
							v83 = v82;
							v84 = and_r(v71, v83);
							v85 = any(&v84);
							if v85 {
								'b35: {
									v101 = ceq_r(v73, splat(4294967295u32 as u32));
									v102 = v101;
									v103 = bic_r(v84, v102);
									v104 = any(&v103);
									if v104 {
										v115 = add64(a0, splat64(v75.wrapping_mul(80u64) as u64));
										v116 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
										v117 = cat_w(v73, R([vdupq_n_u32(0); 2]));
										v119 = add64(a0, mul64(v117, splat64(80u64 as u64)));
										v120 = mul64(v117, splat64(4u64 as u64));
										v122 = lda_u32(add64(v74, shl64(v120, (5u64 as u32) % 64)), v103);
										v123 = ifea2b08a9aa10af0(cx, fp.wrapping_add(20480), v103[0], v103[1], v115[0], v115[1], v115[2], v115[3], v116[0], v116[1], v119[0], v119[1], v119[2], v119[3], v122[0], v122[1]);
										v124 = bsl_r(v103, v123, v101);
										v127 = v124;
										break 'b35;
									} else {
										v127 = v101;
										break 'b35;
									}
								}
								v128 = bsl_r(v84, v127, v82);
								v107 = v128;
								break 'b29;
							} else {
								v107 = v82;
								break 'b29;
							}
						}
						v108 = v107;
						v109 = and_r(v71, v108);
						v110 = bsl_r(v109, splat(v72 as u32), v73);
						v111 = bic_r(v71, v66);
						v112 = any(&v111);
						if v112 {
							v130 = v72.wrapping_add(1u32);
							if v112 {
								if ((v130 < a1)) {
									(v71, v72, v73) = (v111, v130, v110);
									continue 'l15;
								} else {
									v87 = v110;
									break 'b12;
								}
							} else {
								v87 = v110;
								break 'b12;
							}
						} else {
							v87 = v110;
							break 'b12;
						}
					}
				} else {
					v87 = splat(4294967295u32 as u32);
					break 'b12;
				}
			} else {
				v87 = splat(4294967295u32 as u32);
				break 'b12;
			}
		}
		'b24: {
			v88 = bic_r(v65, v66);
			v90 = ceq_r(v87, splat(4294967295u32 as u32));
			v91 = and_r(v88, v90);
			v92 = bsl_r(v91, v67, v68);
			v93 = orr_r(v66, v91);
			v94 = bic_r(v88, v93);
			v95 = any(&v94);
			if v95 {
				'b32: {
					v138 = fla((fp as u64).wrapping_add(1536), 4);
					v139 = cat_w(v87, R([vdupq_n_u32(0); 2]));
					v140 = mul64(v139, splat64(4u64 as u64));
					v141 = add64(v138, shl64(v140, (5u64 as u32) % 64));
					v142 = lda_u32(v141, v94);
					{ let v = add_r(v142, splat(1u32 as u32)); sta_u32(v141, v94, v); }
					v146 = add64(a0, mul64(v139, splat64(80u64 as u64)));
					v148 = cne_r(lda_u8(add64(v146, splat64(64u64 as u64)), v94), R([vdupq_n_u32(0); 2]));
					v149 = v148;
					v150 = and_r(v94, v149);
					v151 = any(&v150);
					if v151 {
						'b38: {
							v158 = fla((fp as u64).wrapping_add(20480), 80);
							cpy(at((fp as u64).wrapping_add(20480), iota(0), 80), l64(v146), &v150, 80);
							v160 = fla((fp as u64).wrapping_add(20540), 80);
							v161 = ld_u32(((fp as u64).wrapping_add(20540)) as *const u8, iota(0), 80);
							v163 = ceq_r(v161, splat(4294967295u32 as u32));
							v164 = bic_r(v150, v163);
							v165 = any(&v164);
							if v165 {
								v175 = ld_u32(((fp as u64).wrapping_add(20540)) as *const u8, iota(0), 80);
								v176 = iab9d6c1d01a90345(cx, fp.wrapping_add(24064), v164[0], v164[1], v158[0], v158[1], v158[2], v158[3], v142[0], v142[1], v175[0], v175[1]);
								v177 = bsl_w(v164, v176, splat64((0i64 as i64) as u64));
								v180 = v177;
								break 'b38;
							} else {
								v180 = splat64((0i64 as i64) as u64);
								break 'b38;
							}
						}
						v182 = bsl_r(v150, ne64(v180, a2), v148);
						v168 = v182;
						break 'b32;
					} else {
						v168 = v148;
						break 'b32;
					}
				}
				v169 = v168;
				v170 = and_r(v94, v169);
				v171 = bic_r(v94, v170);
				v172 = bic_r(v171, v93);
				v173 = any(&v172);
				if v173 {
					v184 = i869ad2b4293cba1f(cx, fp.wrapping_add(20480), v172[0], v172[1], a0[0], a0[1], a0[2], a0[3], v87[0], v87[1], a2[0], a2[1], a2[2], a2[3], v142[0], v142[1]);
					v185 = v184;
					v186 = and_r(v172, v185);
					v187 = orr_r(v170, v186);
					v188 = bic_r(v172, v187);
					v189 = bic_r(v188, v93);
					v190 = any(&v189);
					if v190 {
						'b50: {
							if ((a3 != 0u64)) {
								(v201, v202) = (v189, 0u32);
								'l49: loop {
									'b55: {
										v203 = any(&v201);
										if v203 {
											v217 = lda_u32(add64(v146, splat64(56u64 as u64)), v201);
											v219 = clt_r(splat(v202 as u32), v217);
											v220 = and_r(v201, v219);
											v221 = any(&v220);
											if v221 {
												v224 = add_r(a4, v67);
												v225 = { let c0: R<2> = splat(v202 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(20480), v220[0], v220[1], v146[0], v146[1], v146[2], v146[3], v142[0], v142[1], c0[0], c0[1]) };
												i66de3f004b0ce84b(cx, fp.wrapping_add(20480), v220[0], v220[1], a3, v224[0], v224[1], v202, v225[0], v225[1], v225[2], v225[3]);
												v227 = bic_r(v220, v93);
												v228 = any(&v227);
												if v228 {
													v231 = v202.wrapping_add(1u32);
													(v201, v202) = (v227, v231);
													continue 'l49;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										} else {
											break 'b55;
										}
									}
									v205 = add_r(a4, v67);
									v207 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v208 = mul_r(splat(4u32 as u32), v205);
									{ let i = words2(v208); stj_u32(v189, splat(a5 as u32), |j| ((0u64.wrapping_add((v207 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i77808aaab1edf3d4(cx, fp.wrapping_add(22016), v189[0], v189[1], a3, v205[0], v205[1], a5);
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						v199 = bsl_r(v189, add_r(v67, splat(1u32 as u32)), v67);
						v154 = v199;
						break 'b24;
					} else {
						v154 = v67;
						break 'b24;
					}
				} else {
					v154 = v67;
					break 'b24;
				}
			} else {
				v154 = v67;
				break 'b24;
			}
		}
		v155 = bic_r(v65, v93);
		v156 = any(&v155);
		if v156 {
			(v65, v66, v67, v68) = (v155, v93, v154, v92);
			continue 'l4;
		} else {
			return v92;
		}
	}
}

/// `wave_retract_write`'s chunk of every lane.
pub(super) unsafe fn idf15c6aa5ad34879(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ib83205339526e250(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `runs_index`, called.
pub(super) unsafe extern "C" fn idf38c984799d146b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: i32) {
	let k = R([k_0, k_1]);
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v173: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v136: u64;
	let mut v137: i64;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v209: u32;
	let mut v292: u64;
	let mut v294: R<2>;
	let mut v161: u32;
	let mut v210: i64;
	let mut v211: u64;
	let mut v215: u8;
	let mut v217: bool;
	let mut v218: i64;
	let mut v220: u64;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: u64;
	let mut v311: R<2>;
	let mut v228: u32;
	let mut v234: u32;
	let mut v232: u32;
	let mut v237: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u64;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v251: R<2>;
	let mut v254: u64;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v264: u64;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v274: u64;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v281: R<2>;
	let mut v284: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = i3af415ece6fee9e6(cx, fp.wrapping_add(4608), v18[0], v18[1], a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = (((v38 as u32)) & v44);
	(v48, v49, v50, v51) = (v18, splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = { let c0: R<2> = sub_r(v77, splat(1u32 as u32)); id0dc15b06d58c606(cx, fp.wrapping_add(4608), v80[0], v80[1], a0, c0[0], c0[1], a1) };
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v104 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words2(v96)[last(&v18)] as u32));
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v136 = a0.wrapping_add(((v124 as u64)));
											v137 = i02046eb0ff24ad87(cx, fp.wrapping_add(4608), v110[0], v110[1], a0, a1, v119);
											v145 = v136.wrapping_add((((((((((((v137 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v44)) as u64)).wrapping_mul(4u64)));
											v147 = { let a = [(v145 as u64); 8]; let xs = words2(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											(((a0.wrapping_add(((v124.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words2(v147)[last(&v110)] as u32));
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v161 = v119.wrapping_add(1u32);
									if v111 {
										if ((v161 < v114)) {
											v119 = v161;
											continue 'l19;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v173 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v173)) {
								v209 = 0u32;
								'l36: loop {
									'b44: {
										v210 = i02046eb0ff24ad87(cx, fp.wrapping_add(4608), v18[0], v18[1], a0, a1, v209);
										v211 = (v210 as u64);
										v215 = (((a0.wrapping_add(((376u32.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
										v217 = (((v215 as u32)) == 1u32);
										v218 = (v211 as i64);
										v220 = (((v218 as u64)) ^ 9223372036854775808u64);
										if v217 {
											v228 = (v220 as u32);
											v234 = v228;
											break 'b44;
										} else {
											v232 = (((((v218 as i32)) as u32)) ^ 2147483648u32);
											v234 = v232;
											break 'b44;
										}
									}
									'b47: {
										if v217 {
											v237 = (v220.wrapping_shr(32u64 as u32) as u32);
											v240 = v237;
											break 'b47;
										} else {
											v240 = 0u32;
											break 'b47;
										}
									}
									'b50: {
										v241 = a0.wrapping_add(776u64);
										v244 = v241.wrapping_add(((16u32.wrapping_mul(v209) as u64)));
										v245 = { let a = [(v244 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v247 = clt_r(splat(v234 as u32), v245);
										v248 = and_r(v18, v247);
										v249 = any(&v248);
										if v249 {
											{ let b = bits(&v248); let xs = words2(splat(v234 as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v244 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v254 = v244.wrapping_add(4u64);
										v255 = { let a = [(v254 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v257 = cgt_r(splat(v234 as u32), v255);
										v258 = and_r(v18, v257);
										v259 = any(&v258);
										if v259 {
											{ let b = bits(&v258); let xs = words2(splat(v234 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v254 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v264 = v244.wrapping_add(8u64);
										v265 = { let a = [(v264 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v267 = clt_r(splat(v240 as u32), v265);
										v268 = and_r(v18, v267);
										v269 = any(&v268);
										if v269 {
											{ let b = bits(&v268); let xs = words2(splat(v240 as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v264 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v274 = v244.wrapping_add(12u64);
										v275 = { let a = [(v274 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v277 = cgt_r(splat(v240 as u32), v275);
										v278 = and_r(v18, v277);
										v279 = any(&v278);
										if v279 {
											{ let b = bits(&v278); let xs = words2(splat(v240 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v274 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v284 = v209.wrapping_add(1u32);
										if v117 {
											if ((v284 < v173)) {
												v209 = v284;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v177 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v179 = a0.wrapping_add(((v177 as u64)));
					v182 = add64(splat64(v179 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v184 = { let a = at(0u64.wrapping_add((v179 as u64)), v96, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v187 = v184;
					v188 = ceq_r(v187, splat((0i64 as i32) as u32));
					v191 = and_r(v188, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v192 = bic_r(v18, v191);
					v193 = bsl_r(v192, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v194 = cne_r(v187, splat((0i64 as i32) as u32));
					v198 = and_r(v194, ceq_r(add_r(v187, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v199 = bic_r(v18, v198);
					v203 = sub_r(v193, bsl_r(v199, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v205 = cne_r(v203, splat((0i64 as i32) as u32));
					v206 = and_r(v18, v205);
					v207 = any(&v206);
					if v207 {
						v292 = a0.wrapping_add(644u64);
						{ let a = [(v292 as u64); 8]; let xs = words2(v203); let ys = [0; 8]; let b = bits(&v206); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v298 = v38.wrapping_mul(((a2 as u64)));
				v299 = a0.wrapping_add(636u64);
				v300 = (v298 as u32);
				v301 = { let b = bits(&v18); let x = (v300 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v299 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v304 = clt_r(add_r(v301, splat(v300 as u32)), v301);
				v305 = bic_r(v18, v304);
				v306 = bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32));
				v307 = a0.wrapping_add(640u64);
				{ let a = [(v307 as u64); 8]; let xs = words2(add_r(splat(((v298.wrapping_shr(32u64 as u32) as u32)) as u32), v306)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_ranges_inner`, called.
pub(super) unsafe extern "C" fn idf56fef7d191c840(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(83968), v6[0], v6[1]);
	v56 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(83968), v6[0], v6[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(83968), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					i1feb2da086cea5a7(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v67, v70, false);
					v108 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i2ce91dbc5485a937(cx, fp.wrapping_add(83968), v102[0], v102[1], v116, v112[0], v112[1]);
					v119 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v124);
					v126 = fla((fp as u64).wrapping_add(38144), 104);
					v128 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v128);
					v130 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v102);
					v135 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v129 as u64); i3eb6b9a96c79df94(cx, fp.wrapping_add(83968), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], v105[0], v105[1], v105[2], v105[3], v134[0], v134[1]) };
					v137 = fla((fp as u64).wrapping_add(110080), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110080), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v102, 104);
					v141 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v144 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v102, 216);
					v146 = fla((fp as u64).wrapping_add(84152), 216);
					v147 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v149 = lda_u32_o(add64(v147, splat64(0u64 as u64)), v102);
					v152 = clt_r(v93, add_r(v149, splat(8u32 as u32)));
					v153 = and_r(v102, v152);
					v154 = any(&v153);
					if v154 {
						v157 = fla((fp as u64).wrapping_add(44800), 288);
						{ let c0: R<4> = splat64(v125 as u64); i536cde39205724f1(cx, fp.wrapping_add(83968), v153[0], v153[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
						v159 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v153, 288);
						{ let c0: R<4> = splat64(v125 as u64); i03f6a07e8b7e96c8(cx, fp.wrapping_add(83968), v153[0], v153[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v157[0], v157[1], v157[2], v157[3], v93[0], v93[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(83968), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				v166 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v102, 216);
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v169 = fla((fp as u64).wrapping_add(60928), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(83968), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(99840), &v102, 216);
				v173 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
				v176 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v178 = lda_u32_o(add64(v176, splat64(4u64 as u64)), v102);
				v181 = clt_r(v93, mul_r(v174, v178));
				v182 = and_r(v102, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((fp as u64).wrapping_add(67840), 480);
					{ let c0: R<4> = splat64(v125 as u64); i96f6b10470755b5d(cx, fp.wrapping_add(83968), v182[0], v182[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
					v187 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v182, 480);
					v190 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v182);
					v192 = cne_r(v190, splat(0u32 as u32));
					v193 = bic_r(v182, v192);
					{ let c0: R<4> = splat64(v125 as u64); let c1: R<2> = bsl_r(v193, v141, v143); i96dea997893b57be(cx, fp.wrapping_add(83968), v182[0], v182[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v185[0], v185[1], v185[2], v185[3], c1[0], c1[1], v93[0], v93[1]) };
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

/// `merge_digests_items_n`, called.
pub(super) unsafe extern "C" fn idf62b9897b5025bb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		i74b7b1a1f67c88e7(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ie1a04c412fb097b9(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(26112), v3[0], v3[1], v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = ie1a04c412fb097b9(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `ch_is_test`, called.
pub(super) unsafe extern "C" fn idf8f083fbf1de21e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a9_2: uint32x4_t, a9_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1, a9_2, a9_3]);
	let mut v5: R<2>;
	let mut v16: R<2>;
	let mut v22: bool;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<4>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v280: u64;
	let mut v104: R<4>;
	let mut v281: u64;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v282: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v208: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<2>;
	let mut v253: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v262: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v271: R<2>;
	let mut v278: R<2>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v27 = (l64(a0)[first(&v5) & 7] as u64);
		v29 = eq64(a0, splat64(v27 as u64));
		v30 = bic_r(v5, v29);
		v31 = (l64(a1)[first(&v5) & 7] as u64);
		v33 = eq64(a1, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = add64(a0, splat64(180u64 as u64));
				v39 = lda_u32(v38, v5);
				v40 = ib06a2937320f98ce(cx, fp.wrapping_add(30208), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v39[0], v39[1], a6[0], a6[1]);
				v41 = fla((fp as u64).wrapping_add(26880), 80);
				v42 = any(&v30);
				if v42 {
					ib0ec11232fe36986(cx, fp.wrapping_add(30208), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v40[0], v40[1]);
					v49 = fla((fp as u64).wrapping_add(38912), 80);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
					break 'b6;
				} else {
					icf939e100a32448a(cx, fp.wrapping_add(30208), v5[0], v5[1], v27, v40[0], v40[1]);
					v53 = fla((fp as u64).wrapping_add(38912), 80);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
					break 'b6;
				}
			}
			'b9: {
				v56 = { let c0: R<2> = splat(2u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(30208), v5[0], v5[1], v41[0], v41[1], v41[2], v41[3], a6[0], a6[1], c0[0], c0[1]) };
				v57 = lda_u32(v38, v5);
				v58 = ib06a2937320f98ce(cx, fp.wrapping_add(30208), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v57[0], v57[1], a6[0], a6[1]);
				if v42 {
					ib0ec11232fe36986(cx, fp.wrapping_add(30208), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v58[0], v58[1]);
					v61 = fla((fp as u64).wrapping_add(38912), 80);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
					break 'b9;
				} else {
					icf939e100a32448a(cx, fp.wrapping_add(30208), v5[0], v5[1], v27, v58[0], v58[1]);
					v65 = fla((fp as u64).wrapping_add(38912), 80);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
					break 'b9;
				}
			}
			'b12: {
				v68 = { let c0: R<2> = splat(3u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(30208), v5[0], v5[1], v41[0], v41[1], v41[2], v41[3], a6[0], a6[1], c0[0], c0[1]) };
				v69 = lda_u32(v38, v5);
				v70 = ib06a2937320f98ce(cx, fp.wrapping_add(22528), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v69[0], v69[1], a6[0], a6[1]);
				v71 = fla((fp as u64).wrapping_add(19200), 80);
				if v42 {
					ib0ec11232fe36986(cx, fp.wrapping_add(22528), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v70[0], v70[1]);
					v74 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
					break 'b12;
				} else {
					icf939e100a32448a(cx, fp.wrapping_add(22528), v5[0], v5[1], v27, v70[0], v70[1]);
					v78 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
					break 'b12;
				}
			}
			'b15: {
				v81 = { let c0: R<2> = splat(4u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(22528), v5[0], v5[1], v71[0], v71[1], v71[2], v71[3], a6[0], a6[1], c0[0], c0[1]) };
				v82 = lda_u32(v38, v5);
				v83 = ib06a2937320f98ce(cx, fp.wrapping_add(22528), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v82[0], v82[1], a6[0], a6[1]);
				if v42 {
					ib0ec11232fe36986(cx, fp.wrapping_add(22528), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v83[0], v83[1]);
					v86 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
					break 'b15;
				} else {
					icf939e100a32448a(cx, fp.wrapping_add(22528), v5[0], v5[1], v27, v83[0], v83[1]);
					v90 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
					break 'b15;
				}
			}
			'b20: {
				v93 = { let c0: R<2> = splat(5u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(22528), v5[0], v5[1], v71[0], v71[1], v71[2], v71[3], a6[0], a6[1], c0[0], c0[1]) };
				v95 = lda_u32(add64(a1, splat64(440u64 as u64)), v5);
				v98 = eq64(v81, cat_w(v95, R([vdupq_n_u32(0); 2])));
				v99 = and_r(v5, v98);
				v100 = any(&v99);
				if v100 {
					v102 = i3acca4e4d51f9ec8(cx, fp.wrapping_add(12800), v99[0], v99[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v56[0], v56[1], v56[2], v56[3], v68[0], v68[1], v68[2], v68[3]);
					v103 = fla((fp as u64).wrapping_add(10496), 4);
					v280 = (fp as u64).wrapping_add(10496);
					v104 = fla((fp as u64).wrapping_add(10752), 4);
					v281 = (fp as u64).wrapping_add(10752);
					v105 = i8bf88bc2cdf90a73(cx, fp.wrapping_add(12800), v99[0], v99[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], v102[0], v102[1], v280, v281);
					v107 = ceq_r(v105, R([vdupq_n_u32(0); 2]));
					v108 = and_r(v99, v107);
					v109 = bic_r(v99, v108);
					v110 = any(&v109);
					if v110 {
						v118 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
						v119 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
						v120 = fla((fp as u64).wrapping_add(11008), 4);
						v282 = (fp as u64).wrapping_add(11008);
						v121 = i676f2fffda6c0da6(cx, fp.wrapping_add(12800), v109[0], v109[1], a1[0], a1[1], a1[2], a1[3], v93[0], v93[1], v93[2], v93[3], v102[0], v102[1], v118[0], v118[1], v119[0], v119[1], v282);
						v123 = bsl_r(v109, cne_r(v121, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
						v124 = orr_r(v108, v109);
						(v113, v114) = (v124, v123);
						break 'b20;
					} else {
						(v113, v114) = (v108, splat(if false { u32::MAX } else { 0 }));
						break 'b20;
					}
				} else {
					(v113, v114) = (v16, splat(if v22 { u32::MAX } else { 0 }));
					break 'b20;
				}
			}
			v115 = bic_r(v5, v113);
			v116 = any(&v115);
			if v116 {
				v127 = fla((fp as u64).wrapping_add(10752), 4);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v115, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v129 = fla((fp as u64).wrapping_add(11008), 4);
				v130 = i3acca4e4d51f9ec8(cx, fp.wrapping_add(12800), v115[0], v115[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v56[0], v56[1], v56[2], v56[3], v68[0], v68[1], v68[2], v68[3]);
				{ let v = v130; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v115, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				(v134, v135, v136, v137, v138) = (v115, v114, v113, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				'l23: loop {
					'b28: {
						v139 = any(&v134);
						if v139 {
							v148 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
							v149 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r))));
							v151 = clt_r(v148, v149);
							v152 = and_r(v134, v151);
							v153 = any(&v152);
							if v153 {
								'b35: {
									v156 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
									v158 = { let c0: R<4> = cat_w(v156, R([vdupq_n_u32(0); 2])); i9127ca981a47fd3e(cx, fp.wrapping_add(12800), v152[0], v152[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v56[0], v56[1], v56[2], v56[3], v68[0], v68[1], v68[2], v68[3], c0[0], c0[1], c0[2], c0[3]) };
									v160 = ceq_r(v158, splat(4294967295u32 as u32));
									v161 = and_r(v152, v160);
									v162 = bsl_r(v161, splat(if false { u32::MAX } else { 0 }), v135);
									v163 = orr_r(v136, v161);
									v164 = bic_r(v152, v163);
									v165 = any(&v164);
									if v165 {
										v168 = cat_w(v158, R([vdupq_n_u32(0); 2]));
										v169 = fla((fp as u64).wrapping_add(11520), 8);
										v170 = i45aa6de9d839cc69(cx, fp.wrapping_add(12800), v164[0], v164[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], v168[0], v168[1], v168[2], v168[3], v169[0], v169[1], v169[2], v169[3]);
										v172 = ceq_r(v170, splat(0u32 as u32));
										v173 = and_r(v164, v172);
										v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v162);
										v175 = orr_r(v163, v173);
										v176 = bic_r(v164, v175);
										v177 = any(&v176);
										if v177 {
											'b44: {
												v187 = ceq_r(v170, splat(1u32 as u32));
												v188 = v187;
												v189 = and_r(v176, v188);
												v190 = any(&v189);
												if v190 {
													v193 = ld64n((fp as u64).wrapping_add(11520) as u64);
													v194 = ibbca0afe255ad777(cx, fp.wrapping_add(12800), v189[0], v189[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], v193[0], v193[1], v193[2], v193[3]);
													v196 = bsl_r(v189, ceq_r(v194, splat(4294967295u32 as u32)), v187);
													v199 = v196;
													break 'b44;
												} else {
													v199 = v187;
													break 'b44;
												}
											}
											v200 = v199;
											v201 = and_r(v176, v200);
											v202 = bsl_r(v201, splat(if true { u32::MAX } else { 0 }), v137);
											v204 = ceq_r(v170, splat(6u32 as u32));
											v205 = and_r(v176, v204);
											v206 = bsl_r(v205, splat(if true { u32::MAX } else { 0 }), v138);
											(v180, v181, v182, v183) = (v175, v174, v202, v206);
											break 'b35;
										} else {
											(v180, v181, v182, v183) = (v175, v174, v137, v138);
											break 'b35;
										}
									} else {
										(v180, v181, v182, v183) = (v163, v162, v137, v138);
										break 'b35;
									}
								}
								v184 = bic_r(v152, v180);
								v185 = any(&v184);
								if v185 {
									v208 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
									{ let v = add_r(v208, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v184, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v134, v135, v136, v137, v138) = (v184, v181, v180, v182, v183);
									continue 'l23;
								} else {
									(v141, v142, v143, v144) = (v180, v182, v181, v183);
									break 'b28;
								}
							} else {
								(v141, v142, v143, v144) = (v136, v137, v135, v138);
								break 'b28;
							}
						} else {
							(v141, v142, v143, v144) = (v136, v137, v135, v138);
							break 'b28;
						}
					}
					v145 = bic_r(v115, v141);
					v146 = any(&v145);
					if v146 {
						v213 = v142;
						v214 = and_r(v145, v213);
						v215 = bsl_r(v214, splat(if false { u32::MAX } else { 0 }), v143);
						v216 = orr_r(v141, v214);
						v217 = bic_r(v145, v216);
						v218 = any(&v217);
						if v218 {
							v222 = lda_u32(add64(a1, splat64(436u64 as u64)), v217);
							v225 = eq64(v81, cat_w(v222, R([vdupq_n_u32(0); 2])));
							v226 = and_r(v217, v225);
							v228 = bsl_r(v226, ceq_r(v144, R([vdupq_n_u32(0); 2])), v215);
							v229 = orr_r(v216, v226);
							v230 = bic_r(v217, v229);
							v231 = any(&v230);
							if v231 {
								'b49: {
									v235 = lda_u32(add64(a1, splat64(432u64 as u64)), v230);
									v237 = eq64(v81, cat_w(v235, R([vdupq_n_u32(0); 2])));
									v238 = v237;
									v239 = bic_r(v230, v238);
									v240 = any(&v239);
									if v240 {
										'b52: {
											v243 = ceq_r(a7, R([vdupq_n_u32(0); 2]));
											v244 = and_r(v144, v243);
											v246 = and_r(v244, ceq_r(a8, R([vdupq_n_u32(0); 2])));
											v247 = v246;
											v248 = bic_r(v239, v247);
											v249 = any(&v248);
											if v249 {
												'b55: {
													v255 = v243;
													v256 = and_r(v248, v255);
													v257 = any(&v256);
													if v257 {
														'b56: {
															v264 = eq64(v93, a9);
															v265 = v264;
															v266 = bic_r(v256, v265);
															v267 = any(&v266);
															if v267 {
																v273 = ibdbf9c82f472ec2b(cx, fp.wrapping_add(12800), v266[0], v266[1], a0[0], a0[1], a0[2], a0[3], v93[0], v93[1], v93[2], v93[3]);
																v274 = bsl_r(v266, v273, v264);
																v277 = v274;
																break 'b56;
															} else {
																v277 = v264;
																break 'b56;
															}
														}
														v278 = bsl_r(v256, v277, v243);
														v270 = v278;
														break 'b55;
													} else {
														v270 = v243;
														break 'b55;
													}
												}
												v271 = bsl_r(v248, v270, v246);
												v260 = v271;
												break 'b52;
											} else {
												v260 = v246;
												break 'b52;
											}
										}
										v262 = bsl_r(v239, ceq_r(v260, R([vdupq_n_u32(0); 2])), v237);
										v252 = v262;
										break 'b49;
									} else {
										v252 = v237;
										break 'b49;
									}
								}
								v253 = bsl_r(v230, v252, v228);
								v46 = v253;
								break 'b5;
							} else {
								v46 = v228;
								break 'b5;
							}
						} else {
							v46 = v215;
							break 'b5;
						}
					} else {
						v46 = v143;
						break 'b5;
					}
				}
			} else {
				v46 = v114;
				break 'b5;
			}
		} else {
			v44 = i82d3a2fddf1dc9fb(cx, fp.wrapping_add(0), v5[0], v5[1], v27, v31, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a7[0], a7[1], a8[0], a8[1], a9[0], a9[1], a9[2], a9[3]);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn idfe3e20cc9cdb634(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = { let c0: R<2> = add_r(v101, splat(40u32 as u32)); ifba6021e176b9b2e(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, c0[0], c0[1], v108[0], v108[1], a3) };
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i4d5732c772e7d889(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1.wrapping_add(40u32), v31[0], v31[1], a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

