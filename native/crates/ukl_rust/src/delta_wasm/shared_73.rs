//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `room_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie5d7c7fd2ccb4d4c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) {
	let mut v0: R<2>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: R<4>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v70: u64;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: u32;
	v0 = k;
	v65 = fla((fp as u64).wrapping_add(0), 4);
	v66 = (fp as u64).wrapping_add(0);
	v67 = a2.wrapping_sub(v66);
	v68 = add64(v65, splat64(v67 as u64));
	v12 = (fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = i243d8b46747b711b(cx, fp.wrapping_add(3584), v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(splat(v35 as u32), v31);
				v41 = and_r(v38, splat(if ((v35 < 9u32)) { u32::MAX } else { 0 }));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v47 = ((v35 as u64)).wrapping_mul(4u64);
					v70 = v47.wrapping_shl(5u64 as u32);
					v48 = add64(v68, splat64(v70 as u64));
					v49 = add_r(v21, splat(32u32 as u32));
					v50 = 4u32.wrapping_mul(v35);
					v51 = add_r(v49, splat(v50 as u32));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = add_r(v55, v54); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v62 = v35.wrapping_add(1u32);
						(v34, v35) = (v58, v62);
						continue 'l3;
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

/// `po_group_walk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie5d9a3c7269edd03(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v28: R<4>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v49: R<4>;
	let mut v246: u64;
	let mut v51: R<4>;
	let mut v247: u64;
	let mut v53: R<4>;
	let mut v248: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v244: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v121: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v199: R<4>;
	let mut v249: u64;
	let mut v201: R<4>;
	let mut v251: u64;
	let mut v203: R<4>;
	let mut v250: u64;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i9a4e02c770961dfc(cx, fp.wrapping_add(16896), v4, a0, a1, a2);
		v17 = i348bdc4a25e91985(cx, fp.wrapping_add(16896), v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, 0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(splat(v31 as u32), v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((fp as u64).wrapping_add(13312), 4);
								v246 = (fp as u64).wrapping_add(13312);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v51 = fla((fp as u64).wrapping_add(13568), 4);
								v247 = (fp as u64).wrapping_add(13568);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v53 = fla((fp as u64).wrapping_add(13824), 4);
								v248 = (fp as u64).wrapping_add(13824);
								{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = ib73d3ad3ddf8d830(cx, fp.wrapping_add(16896), v62, a0, a1, splat(v31 as u32));
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 2])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = i348bdc4a25e91985(cx, fp.wrapping_add(16896), v73, a0, a1, splat(v31 as u32));
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = ib1fc053df8ccb556(cx, fp.wrapping_add(16896), v82, a0, a1, splat(v31 as u32), v246, v247);
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = ib4e968c10fc391da(cx, fp.wrapping_add(16896), v94, a0, a1, splat(v31 as u32), v25, v248);
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r))));
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(splat(v117 as u32), v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((fp as u64).wrapping_add(14592), 8);
															stj_u64(v132, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(14592)).wrapping_add(j as u64 * 8)) as *mut u8);
															v138 = i0fd46ac84fa53ea8(cx, fp.wrapping_add(16896), v132, a0, a1, a2, v117, v136);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = ld64n((fp as u64).wrapping_add(14592) as u64);
																v146 = ic0c54d01191270a9(cx, fp.wrapping_add(16896), v141, a0, a1, v145, a3);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 2])), v139);
																v151 = v148;
																break 'b41;
															} else {
																v151 = v139;
																break 'b41;
															}
														}
														'b48: {
															v152 = v151;
															v153 = and_r(v132, v152);
															v154 = any(&v153);
															if v154 {
																v156 = ld64n((fp as u64).wrapping_add(14592) as u64);
																v157 = ie6024a973407de2a(cx, fp.wrapping_add(16896), v153, a0, a1, v31, v156);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 2])), v151);
																v162 = v159;
																break 'b48;
															} else {
																v162 = v151;
																break 'b48;
															}
														}
														v163 = v162;
														v164 = and_r(v132, v163);
														v165 = bsl_r(v164, splat(1u32 as u32), v118);
														v166 = bic_r(v132, v19);
														v167 = any(&v166);
														if v167 {
															v169 = v117.wrapping_add(1u32);
															(v116, v117, v118) = (v166, v169, v165);
															continue 'l29;
														} else {
															v121 = v165;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r))));
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r))));
												v178 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r))));
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = ib4e968c10fc391da(cx, fp.wrapping_add(16896), v185, a0, a1, splat(v31 as u32), a3, v248);
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((fp as u64).wrapping_add(14848), 4);
														v249 = (fp as u64).wrapping_add(14848);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v201 = fla((fp as u64).wrapping_add(15104), 4);
														v251 = (fp as u64).wrapping_add(15104);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v203 = fla((fp as u64).wrapping_add(15360), 4);
														v250 = (fp as u64).wrapping_add(15360);
														{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
														v205 = i9a4e02c770961dfc(cx, fp.wrapping_add(16896), v195, a0, a1, splat(v31 as u32));
														v206 = ic5b071c658822ca6(cx, fp.wrapping_add(16896), v195, v205, v189, v249);
														v207 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r))));
														v208 = i5f2c04ba2f99aec8(cx, fp.wrapping_add(16896), v195, a0, v179, v206, v207, v250);
														v209 = i382d290c03f12dec(cx, fp.wrapping_add(16896), v195, a0, v179, splat64(0u64 as u64), splat(0u32 as u32));
														v210 = ieea43e8d0e3f1e6b(cx, fp.wrapping_add(16896), v195, a0, a1, splat(v31 as u32), v179, v189, v209, v251);
														v212 = lt64(v210, v32);
														v213 = and_r(v195, v212);
														v214 = bsl_w(v213, v210, v32);
														v215 = add64(v33, v208);
														v217 = lt64(v215, v33);
														v218 = bic_r(v195, v217);
														v220 = bsl_w(v195, bsl_w(v218, v215, splat64(18446744073709551615u64 as u64)), v33);
														v221 = bsl_r(v195, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v214, v220, v221);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v224 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33, v34) = (v111, v224, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v228 = cne_r(v37, splat(0u32 as u32));
						v229 = and_r(v20, v228);
						v230 = bic_r(v20, v228);
						v231 = any(&v229);
						if v231 {
							v234 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(16896), v229, v39, 65536u64);
							v235 = add64(v38, v234);
							v237 = lt64(v235, v38);
							v238 = bic_r(v229, v237);
							v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
							v242 = v239;
							break 'b19;
						} else {
							v242 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v244 = bsl_w(v20, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
					v28 = v244;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}

/// `span_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie5faa597d617a641(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v29);
	v31 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v31, 1, v0, a3);
	return ;
}

/// `po_holds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie6024a973407de2a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v22: R<2>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	v12 = i9a4e02c770961dfc(cx, fp.wrapping_add(12800), v3, a0, a1, splat(a2 as u32));
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(12032), 8);
					stj_u64(v27, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(12032)).wrapping_add(j as u64 * 8)) as *mut u8);
					v33 = i0fd46ac84fa53ea8(cx, fp.wrapping_add(12800), v27, a0, a1, splat(a2 as u32), v15, v31);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = ld64n((fp as u64).wrapping_add(12032) as u64);
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `wave_map_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie64a486f4a858539(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie64f519a97fa5d83(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, splat(a1 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					i7f2369e7e182d623(cx, fp.wrapping_add(12288), v25, a0, v12);
					v31 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `layer_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie66f2434bb413f5e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v6: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = ib0cdc86cb028c362(cx, fp.wrapping_add(1536), v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie69d0f861af38ca4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v66: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v68: R<2>;
	let mut v98: u32;
	'b4: {
		v1 = k;
		v19 = (l64(a0)[first(&v1) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a1)[first(&v1) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v1) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v1) & 7] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v1, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v1) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v1) & 7] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v1, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v1) & 7] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v1, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v55 = eor_r(splat(2654435769u32 as u32), a9);
			(v61, v62, v63) = (v1, 0u32, v55);
			'l3: loop {
				'b9: {
					v64 = any(&v61);
					if v64 {
						v73 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
						v74 = if4ab3b18e55a5a24(cx, fp.wrapping_add(11776), v61, a1, a8);
						v75 = v74;
						v76 = bic_r(v61, v75);
						v80 = clt_r(splat(v62 as u32), sub_r(v73, bsl_r(v76, splat(0u32 as u32), splat(1u32 as u32))));
						v81 = and_r(v61, v80);
						v82 = any(&v81);
						if v82 {
							v85 = i45bd650a5cef596c(cx, fp.wrapping_add(10752), v81, a0, a1, a2, a3, a4, a5, a6, a7, a8, splat(v62 as u32));
							v86 = v85;
							v90 = bsl_r(v81, mul_r(eor_r(v63, (lo::<2, 4>(v86))), splat(2246822519u32 as u32)), v63);
							v95 = bsl_r(v81, mul_r(eor_r(v90, (lo::<2, 4>(shr64(v86, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v63);
							if v82 {
								v98 = v62.wrapping_add(1u32);
								(v61, v62, v63) = (v81, v98, v95);
								continue 'l3;
							} else {
								v66 = v95;
								break 'b9;
							}
						} else {
							v66 = v63;
							break 'b9;
						}
					} else {
						v66 = v63;
						break 'b9;
					}
				}
				v68 = eor_r(v66, R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v59 = v68;
				break 'b4;
			}
		} else {
			v57 = i957b704965041bf1(cx, fp.wrapping_add(0), v1, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v59 = v57;
			break 'b4;
		}
	}
	return v59;
}

/// `fx_hi`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie6ecf062b3af6037(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	v0 = k;
	v14 = add64(a0, splat64(8u64 as u64));
	v15 = lda_u64(v14, v0);
	v21 = lda_u32_o(add64(v15, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
	v24 = ceq_r(v23, splat(2u32 as u32));
	v25 = v24;
	v26 = and_r(v0, v25);
	v28 = lda_u32(add64(a0, splat64(44u64 as u64)), v26);
	v30 = and_r(v24, ceq_r(v28, splat(1u32 as u32)));
	v31 = v30;
	v32 = and_r(v0, v31);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v32);
	v37 = and_r(v30, cne_r(v34, splat(0u32 as u32)));
	v38 = and_r(v0, v37);
	v39 = bic_r(v0, v37);
	v40 = lda_u64(v14, v38);
	v45 = lda_u32_o(add64(v40, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v38);
	return sub_r(v21, bsl_r(v39, splat(0u32 as u32), v45));
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie709fa1d5c11dd10(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v80, 1, v51, a6);
		return ;
	} else {
		return ;
	}
}

/// `k0_free_count`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie7123bfc6196b6a4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie78733260cf63178(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v45: R<2>;
	let mut v50: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v110: bool;
	let mut v99: u32;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v112: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v129: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v170: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: u32;
	'b4: {
		v2 = k;
		v185 = fla((fp as u64).wrapping_add(0), 4);
		v186 = (fp as u64).wrapping_add(0);
		v187 = a3.wrapping_sub(v186);
		v188 = add64(v185, splat64(v187 as u64));
		v24 = lda_u64(add64(a0, splat64(216u64 as u64)), v2);
		v26 = lda_u32_o(add64(v24, splat64(360u64 as u64)), v2);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u64(add64(a0, splat64(224u64 as u64)), v30);
			v35 = add64(a0, splat64(176u64 as u64));
			v36 = lda_u64(v35, v30);
			v37 = ifd21b99daa111633(cx, fp.wrapping_add(12288), v30, v36, a1);
			v39 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v26));
			v42 = lda_u32_o(add64(v34, cat_w(v39, R([vdupq_n_u32(0); 2]))), v30);
			(v47, v48, v49) = (v30, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v50 = any(&v47);
					if v50 {
						v60 = clt_r(splat(v48 as u32), v42);
						v63 = and_r(v60, ceq_r(v49, splat(4294967295u32 as u32)));
						v64 = and_r(v47, v63);
						v65 = any(&v64);
						if v65 {
							'b14: {
								v68 = add_r(v39, splat(4u32 as u32));
								v69 = 5u32.wrapping_mul(v48);
								v75 = lda_u32(add64(v34, cat_w(add_r(v68, splat(4u32.wrapping_mul(v69.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v64);
								v76 = ceq_r(v75, a2);
								v77 = v76;
								v78 = and_r(v64, v77);
								v79 = any(&v78);
								if v79 {
									v87 = lda_u32(add64(v34, cat_w(add_r(v68, splat(4u32.wrapping_mul(v69.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v78);
									v89 = bsl_r(v78, ceq_r(v87, v37), v76);
									v92 = v89;
									break 'b14;
								} else {
									v92 = v76;
									break 'b14;
								}
							}
							v93 = v92;
							v94 = and_r(v64, v93);
							v95 = bsl_r(v94, splat(v48 as u32), v49);
							v96 = bic_r(v64, v29);
							v97 = any(&v96);
							if v97 {
								v99 = v48.wrapping_add(1u32);
								(v47, v48, v49) = (v96, v99, v95);
								continue 'l3;
							} else {
								v52 = v95;
								break 'b9;
							}
						} else {
							v52 = v49;
							break 'b9;
						}
					} else {
						v52 = v49;
						break 'b9;
					}
				}
				v54 = ceq_r(v52, splat(4294967295u32 as u32));
				v55 = and_r(v30, v54);
				v56 = orr_r(v29, v55);
				v57 = bic_r(v30, v56);
				v58 = any(&v57);
				if v58 {
					v104 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v107, v108, v109) = (v57, 0u32, v104);
					'l15: loop {
						'b22: {
							v110 = any(&v107);
							if v110 {
								v142 = lda_u64(v35, v107);
								v146 = lda_u32(add64(v142, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
								v148 = clt_r(splat(v108 as u32), v146);
								v149 = and_r(v107, v148);
								v150 = any(&v149);
								if v150 {
									'b25: {
										v156 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v108 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v157 = and_r(v149, v156);
										v158 = any(&v157);
										if v158 {
											v165 = ia81d889aef8b2ec5(cx, fp.wrapping_add(12288), v157, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v108))) as u32)));
											v166 = v165;
											v170 = bsl_r(v157, mul_r(eor_r(v109, (lo::<2, 4>(v166))), splat(2246822519u32 as u32)), v109);
											v175 = bsl_r(v157, mul_r(eor_r(v170, (lo::<2, 4>(shr64(v166, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v109);
											v178 = v175;
											break 'b25;
										} else {
											v178 = v109;
											break 'b25;
										}
									}
									v179 = bic_r(v149, v56);
									v180 = any(&v179);
									if v180 {
										v182 = v108.wrapping_add(1u32);
										(v107, v108, v109) = (v179, v182, v178);
										continue 'l15;
									} else {
										v112 = v178;
										break 'b22;
									}
								} else {
									v112 = v109;
									break 'b22;
								}
							} else {
								v112 = v109;
								break 'b22;
							}
						}
						v114 = eor_r(v112, R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v115 = add_r(v39, splat(4u32 as u32));
						v116 = mul_r(splat(5u32 as u32), v52);
						v122 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						{ let v = v122; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v57, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v129 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						v135 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						v140 = bsl_r(v57, add_r(v129, mul_r(splat(4u32 as u32), and_r(v114, sub_r(v135, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v45 = v140;
						break 'b4;
					}
				} else {
					v45 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v45 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v45;
}

/// `cache_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie7cc1f6abb289822(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u32, a2: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<2, 4>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `sk_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie7dca987b0db485d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: R<2>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v122: u64;
	let mut v131: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v230: bool;
	let mut v139: u32;
	let mut v232: i64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: i64;
	let mut v179: u32;
	let mut v236: u32;
	let mut v158: u64;
	let mut v159: i64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u8;
	let mut v187: u64;
	let mut v238: u64;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v246: u32;
	let mut v256: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v169: u32;
	let mut v273: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v309: R<2>;
	let mut v296: u32;
	let mut v281: i64;
	let mut v312: bool;
	let mut v287: bool;
	let mut v315: i64;
	let mut v290: i64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u8;
	let mut v326: u64;
	let mut v334: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = i5af791bfa370d0fd(cx, fp.wrapping_add(4096), v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<2, 4>(shr64(v40, (56u64 as u32) % 64));
		v44 = orr_r(shl64(v40, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v46, v47, v48) = (v11, v44, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v49 = any(&v46);
				if v49 {
					v64 = eq64(and_r(v47, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v65 = and_r(v46, v64);
					v66 = any(&v65);
					if v66 {
						v70 = bsl_w(v65, shl64(v47, (1u64 as u32) % 64), v47);
						v72 = bsl_r(v65, add_r(v48, splat(1u32 as u32)), v48);
						(v46, v47, v48) = (v65, v70, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v51 = add_r(v48, splat(1u32 as u32));
				v52 = a0.wrapping_add(80u64);
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 2])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words2(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v80 == 3u64)) {
					v83 = a0.wrapping_add(51536u64);
					v84 = mul_r(v42, splat(32u32 as u32));
					v86 = clt_r(v51, splat(32u32 as u32));
					v87 = bic_r(v11, v86);
					v90 = sub_r(add_r(v84, bsl_r(v87, splat(32u32 as u32), v51)), splat(1u32 as u32));
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = ld_u32((0u64.wrapping_add((v83 as u64))) as *const u8, ix_on(v11, v90), 4);
					{ let i = words2(v90); stj_u32(v11, add_r(v95, splat(v94 as u32)), |j| ((0u64.wrapping_add((v83 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			i4141ae286833ff9b(cx, fp.wrapping_add(3072), v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = ib547c256d356d71f(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
				v109 = v108;
				v110 = and_r(v11, v109);
				v111 = bic_r(v11, v110);
				v112 = any(&v111);
				if v112 {
					'b28: {
						v117 = (a0 as i64);
						if v112 {
							v120 = 0u32;
							'l27: loop {
								v122 = ((v117 as u64)).wrapping_add(51536u64);
								(((v122.wrapping_add((((v120 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v112 {
									v131 = v120.wrapping_add(1u32);
									if v112 {
										if ((v131 < 8192u32)) {
											v120 = v131;
											continue 'l27;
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
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v112 {
							v150 = a0.wrapping_add(48u64);
							v151 = (((v150 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v151)) {
								v139 = 0u32;
								'l47: loop {
									'b62: {
										v140 = a0.wrapping_add(18768u64);
										v143 = v140.wrapping_add((((v139 as u64)).wrapping_mul(16u64)));
										v144 = v143.wrapping_add(0u64);
										v145 = (((v144 as u64)) as *const i64).read_unaligned();
										if ((v145 != (-1i64 as i64))) {
											v158 = v143.wrapping_add(8u64);
											v159 = (((v158 as u64)) as *const i64).read_unaligned();
											if ((v159 > (0i64 as i64))) {
												v163 = (((v144 as u64)) as *const i64).read_unaligned();
												v164 = (((v158 as u64)) as *const i64).read_unaligned();
												ic7d83aa20fab171b(cx, fp.wrapping_add(3072), v111, a0, v163, ((v164 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v112 {
										v169 = v139.wrapping_add(1u32);
										if v112 {
											v172 = (v169 as u64);
											v173 = (((v150 as u64)) as *const u64).read_unaligned();
											if ((v172 < v173)) {
												v139 = v169;
												continue 'l47;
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
					'b56: {
						i506bb8e45218801c(cx, fp.wrapping_add(3072), v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = i8e1358a9c0d3aa36(cx, fp.wrapping_add(4096), v111, v180, v179);
								(((v183 as u64)) as *mut u8).write_unaligned(v184);
								if v112 {
									v195 = v179.wrapping_add(1u32);
									if v112 {
										if ((v195 < 256u32)) {
											v179 = v195;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					v187 = (v117 as u64);
					(((v187.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
					(((v187.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v114 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v114 == 1u64)) {
					v203 = i86ec611f0b80de44(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
					v204 = v203;
					v205 = and_r(v11, v204);
					v206 = bic_r(v11, v205);
					v207 = any(&v206);
					if v207 {
						'b37: {
							v212 = ge64s(a1, splat64((0i64 as i64) as u64));
							v214 = and_r(v212, lt64(v37, splat64(4294967296u64 as u64)));
							v215 = v214;
							v216 = and_r(v206, v215);
							v218 = (((base_on(&v216, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v221 = and_r(v214, splat(if ((v218 < 1024u64)) { u32::MAX } else { 0 }));
							v222 = and_r(v206, v221);
							v223 = bic_r(v206, v221);
							v224 = any(&v222);
							if v224 {
								ie4f57b4c7c9eb137(cx, fp.wrapping_add(3072), v222, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v230 = any(&v223);
							if v230 {
								v232 = (a0 as i64);
								if v230 {
									v236 = 0u32;
									'l57: loop {
										v238 = ((v232 as u64)).wrapping_add(51536u64);
										(((v238.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v230 {
											v246 = v236.wrapping_add(1u32);
											if v230 {
												if ((v246 < 8192u32)) {
													v236 = v246;
													continue 'l57;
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
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v207 {
								(v254, v255) = (v206, 0u32);
								'l67: loop {
									'b85: {
										v256 = a0.wrapping_add(2384u64);
										v260 = (((base_on(&v254, (v256.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v261 = (v260 as u64);
										if ((v261 == 0u64)) {
											break 'b85;
										} else {
											v273 = any(&v254);
											if v273 {
												'b99: {
													v275 = and_r(v254, v221);
													v276 = bic_r(v254, v221);
													v277 = any(&v275);
													if v277 {
														v281 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														i0ca0d278053a0189(cx, fp.wrapping_add(3072), v275, a0, v281.wrapping_add(((v255 as i64))), v261);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v287 = any(&v276);
												if v287 {
													v290 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													ic7d83aa20fab171b(cx, fp.wrapping_add(3072), v276, a0, v290.wrapping_add(((v255 as i64))), v261);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v269 = bic_r(v254, v205);
									v270 = any(&v269);
									if v270 {
										v296 = v255.wrapping_add(1u32);
										if v270 {
											if ((v296 < 4096u32)) {
												(v254, v255) = (v269, v296);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v264 = bic_r(v206, v205);
						v265 = any(&v264);
						if v265 {
							'b96: {
								v304 = and_r(v264, v221);
								v305 = bic_r(v264, v221);
								v306 = any(&v304);
								if v306 {
									v309 = ib547c256d356d71f(cx, fp.wrapping_add(3072), v304, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v312 = any(&v305);
							if v312 {
								'b109: {
									i506bb8e45218801c(cx, fp.wrapping_add(3072), v305, a0, a1, a2);
									v315 = (a0 as i64);
									if v312 {
										v318 = 0u32;
										'l108: loop {
											v319 = (v315 as u64);
											v320 = v319.wrapping_add(80u64);
											v322 = v320.wrapping_add(((v318 as u64)));
											v323 = i8e1358a9c0d3aa36(cx, fp.wrapping_add(4096), v305, v319, v318);
											(((v322 as u64)) as *mut u8).write_unaligned(v323);
											if v312 {
												v334 = v318.wrapping_add(1u32);
												if v312 {
													if ((v334 < 256u32)) {
														v318 = v334;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								v326 = (v315 as u64);
								(((v326.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
								(((v326.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v209 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((v209 == 0u64)) {
						v342 = i454b72c6baeefa7e(cx, fp.wrapping_add(3072), v11, a0, a1, v100);
						v344 = ceq_r(v342, R([vdupq_n_u32(0); 2]));
						v345 = and_r(v11, v344);
						v346 = any(&v345);
						if v346 {
							i167cf2c3b9e4698c(cx, fp.wrapping_add(3072), v345, a0, a1, a2);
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
	}
}

/// `cache_is_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie7e55bebe01a7070(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `k0_lit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie7fbffa4d83bb06b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: u64, a7: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v14: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: i64;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v110: i64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: i64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v221: R<4>;
	let mut v223: i64;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v401: u64;
	let mut v402: i64;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v407: i64;
	let mut v408: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v267: bool;
	let mut v427: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v280: i64;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v285: i64;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v389: i64;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: i64;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v325: u64;
	let mut v326: i64;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v331: i64;
	let mut v332: R<4>;
	let mut v443: i64;
	let mut v444: i64;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v460: u32;
	let mut v346: u32;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v363: i64;
	let mut v364: i64;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v380: u32;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v43 = i16be3bd6569fe594(cx, fp.wrapping_add(6656), v0, a0, a5);
		v44 = and_r(v43, splat(65535u32 as u32));
		(((a6 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v47 = ceq_r(v44, splat(25u32 as u32));
		v48 = and_r(v0, v47);
		v49 = any(&v48);
		if v49 {
			v52 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v53 = i4d0d4ac18c807b59(cx, fp.wrapping_add(5632), v48, a0, a1, a2, a3, a4, splat64(v52 as u64), a5, a7);
			(v56, v57) = (v48, v53);
			break 'b3;
		} else {
			(v56, v57) = (v9, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v58 = bic_r(v0, v56);
		v59 = any(&v58);
		if v59 {
			'b11: {
				v62 = ceq_r(v44, splat(26u32 as u32));
				v63 = and_r(v58, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v69 = i0edf9f2234daf9f7(cx, fp.wrapping_add(5632), v63, a0, a5, 33u32);
						v71 = ceq_r(v69, splat(4294967295u32 as u32));
						v72 = and_r(v63, v71);
						v73 = any(&v72);
						if v73 {
							(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v72)] as u32));
							v82 = bsl_r(v72, splat(9u32 as u32), v57);
							v83 = orr_r(v56, v72);
							(v86, v87) = (v83, v82);
							break 'b12;
						} else {
							(v86, v87) = (v56, v57);
							break 'b12;
						}
					}
					v88 = bic_r(v63, v86);
					v89 = any(&v88);
					if v89 {
						'b22: {
							v91 = i16be3bd6569fe594(cx, fp.wrapping_add(6656), v88, a0, v69);
							v94 = cne_r(and_r(v91, splat(65535u32 as u32)), splat(25u32 as u32));
							v95 = and_r(v88, v94);
							v96 = any(&v95);
							if v96 {
								(((a7 as u64)) as *mut u32).write_unaligned((words2(v69)[last(&v95)] as u32));
								v100 = bsl_r(v95, splat(10u32 as u32), v87);
								v101 = orr_r(v86, v95);
								(v104, v105) = (v101, v100);
								break 'b22;
							} else {
								(v104, v105) = (v86, v87);
								break 'b22;
							}
						}
						v106 = bic_r(v88, v104);
						v107 = any(&v106);
						if v107 {
							v110 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
							v111 = i4d0d4ac18c807b59(cx, fp.wrapping_add(5632), v106, a0, a1, a2, a3, a4, splat64(v110 as u64), v69, a7);
							v112 = bsl_r(v106, v111, v105);
							v113 = orr_r(v104, v106);
							(v76, v77) = (v113, v112);
							break 'b11;
						} else {
							(v76, v77) = (v104, v105);
							break 'b11;
						}
					} else {
						(v76, v77) = (v86, v87);
						break 'b11;
					}
				} else {
					(v76, v77) = (v56, v57);
					break 'b11;
				}
			}
			v78 = bic_r(v58, v76);
			v79 = any(&v78);
			if v79 {
				'b21: {
					v117 = cne_r(v44, splat(27u32 as u32));
					v118 = and_r(v78, v117);
					v119 = any(&v118);
					if v119 {
						(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v118)] as u32));
						v123 = bsl_r(v118, splat(13u32 as u32), v77);
						v124 = orr_r(v76, v118);
						(v127, v128) = (v124, v123);
						break 'b21;
					} else {
						(v127, v128) = (v76, v77);
						break 'b21;
					}
				}
				v129 = bic_r(v78, v127);
				v130 = any(&v129);
				if v130 {
					'b29: {
						v132 = i0edf9f2234daf9f7(cx, fp.wrapping_add(5632), v129, a0, a5, 35u32);
						v134 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v129, v134);
						v136 = any(&v135);
						if v136 {
							(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v135)] as u32));
							v140 = bsl_r(v135, splat(11u32 as u32), v128);
							v141 = orr_r(v127, v135);
							(v144, v145) = (v141, v140);
							break 'b29;
						} else {
							(v144, v145) = (v127, v128);
							break 'b29;
						}
					}
					v146 = bic_r(v129, v144);
					v147 = any(&v146);
					if v147 {
						'b34: {
							v149 = i0edf9f2234daf9f7(cx, fp.wrapping_add(5632), v146, a0, a5, 34u32);
							v150 = i0edf9f2234daf9f7(cx, fp.wrapping_add(5632), v146, a0, a5, 36u32);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v146, v152);
							v154 = any(&v153);
							if v154 {
								v157 = i16be3bd6569fe594(cx, fp.wrapping_add(6656), v153, a0, v150);
								v159 = bsl_r(v153, and_r(v157, splat(65535u32 as u32)), splat(0u32 as u32));
								v162 = v159;
								break 'b34;
							} else {
								v162 = splat(0u32 as u32);
								break 'b34;
							}
						}
						'b37: {
							v164 = ceq_r(v149, splat(4294967295u32 as u32));
							v165 = bic_r(v146, v164);
							v166 = any(&v165);
							if v166 {
								v168 = i16be3bd6569fe594(cx, fp.wrapping_add(6656), v165, a0, v149);
								v170 = bsl_r(v165, and_r(v168, splat(65535u32 as u32)), splat(0u32 as u32));
								v173 = v170;
								break 'b37;
							} else {
								v173 = splat(0u32 as u32);
								break 'b37;
							}
						}
						'b42: {
							v174 = ceq_r(v162, splat(35u32 as u32));
							v177 = orr_r(v174, ceq_r(v173, splat(35u32 as u32)));
							v178 = and_r(v146, v177);
							v179 = any(&v178);
							if v179 {
								'b43: {
									v181 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(5632), v178, a0, v132);
									v183 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
									v185 = ne64(v181, splat64(v183 as u64));
									v186 = and_r(v178, v185);
									v187 = any(&v186);
									if v187 {
										v195 = v174;
										v196 = bic_r(v186, v195);
										(((a7 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v196, v149, v150))[last(&v186)] as u32));
										v199 = bsl_r(v186, splat(20u32 as u32), v145);
										v200 = orr_r(v144, v186);
										(v203, v204) = (v200, v199);
										break 'b43;
									} else {
										(v203, v204) = (v144, v145);
										break 'b43;
									}
								}
								v205 = bic_r(v178, v203);
								v206 = any(&v205);
								if v206 {
									(((a6 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v205)] as u32));
									v209 = bsl_r(v205, splat(4294967295u32 as u32), v204);
									v210 = orr_r(v203, v205);
									(v190, v191) = (v210, v209);
									break 'b42;
								} else {
									(v190, v191) = (v203, v204);
									break 'b42;
								}
							} else {
								(v190, v191) = (v144, v145);
								break 'b42;
							}
						}
						v192 = bic_r(v146, v190);
						v193 = any(&v192);
						if v193 {
							'b50: {
								v213 = ceq_r(v162, splat(31u32 as u32));
								v215 = orr_r(v213, ceq_r(v162, splat(32u32 as u32)));
								v216 = v215;
								v217 = and_r(v192, v216);
								v218 = any(&v217);
								if v218 {
									v221 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(5632), v217, a0, v132);
									v223 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
									v225 = bsl_r(v217, eq64(v221, splat64(v223 as u64)), v215);
									v228 = v225;
									break 'b50;
								} else {
									v228 = v215;
									break 'b50;
								}
							}
							'b55: {
								v229 = v228;
								v230 = and_r(v192, v229);
								v231 = any(&v230);
								if v231 {
									'b56: {
										v233 = and_r(v230, v164);
										v234 = any(&v233);
										if v234 {
											(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v233)] as u32));
											v243 = bsl_r(v233, splat(12u32 as u32), v191);
											v244 = orr_r(v190, v233);
											(v247, v248) = (v244, v243);
											break 'b56;
										} else {
											(v247, v248) = (v190, v191);
											break 'b56;
										}
									}
									v249 = bic_r(v230, v247);
									v250 = any(&v249);
									if v250 {
										'b69: {
											v252 = v213;
											v253 = and_r(v249, v252);
											v254 = bic_r(v249, v252);
											v255 = any(&v253);
											if v255 {
												'b72: {
													v258 = i0edf9f2234daf9f7(cx, fp.wrapping_add(5632), v253, a0, v150, 39u32);
													v260 = ceq_r(v258, splat(4294967295u32 as u32));
													v261 = and_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v261)] as u32));
														v270 = bsl_r(v261, splat(16u32 as u32), v248);
														v271 = orr_r(v247, v261);
														(v274, v275) = (v271, v270);
														break 'b72;
													} else {
														(v274, v275) = (v247, v248);
														break 'b72;
													}
												}
												v276 = bic_r(v253, v274);
												v277 = any(&v276);
												if v277 {
													v280 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
													v281 = cat_w(a2, R([vdupq_n_u32(0); 2]));
													v282 = sx64(a3);
													v283 = sx64(a4);
													v285 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
													v286 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(5632), v276, a0, v258);
													i6610ecd0b0546cd3(cx, fp.wrapping_add(5632), v276, a1, 1u32, splat64(v280 as u64), v281, v282, v283, splat64(v285 as u64), v286);
													v288 = i0edf9f2234daf9f7(cx, fp.wrapping_add(5632), v276, a0, v150, 30u32);
													v290 = cne_r(v288, splat(4294967295u32 as u32));
													v291 = and_r(v276, v290);
													v292 = any(&v291);
													if v292 {
														v295 = ie42fda9fb7814773(cx, fp.wrapping_add(5632), v291, a0, a1, a2, a3, a4, v288, a7);
														v297 = cne_r(v295, splat(4294967295u32 as u32));
														v298 = and_r(v291, v297);
														v299 = bsl_r(v298, v295, v275);
														v300 = orr_r(v274, v298);
														(v265, v266) = (v299, v300);
														break 'b69;
													} else {
														(v265, v266) = (v275, v274);
														break 'b69;
													}
												} else {
													(v265, v266) = (v275, v274);
													break 'b69;
												}
											} else {
												(v265, v266) = (v248, v247);
												break 'b69;
											}
										}
										'b80: {
											v267 = any(&v254);
											if v267 {
												'b85: {
													v303 = i0edf9f2234daf9f7(cx, fp.wrapping_add(5632), v254, a0, v150, 35u32);
													v305 = ceq_r(v303, splat(4294967295u32 as u32));
													v306 = and_r(v254, v305);
													v307 = any(&v306);
													if v307 {
														(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v306)] as u32));
														v316 = bsl_r(v306, splat(17u32 as u32), v265);
														v317 = orr_r(v266, v306);
														(v320, v321) = (v317, v316);
														break 'b85;
													} else {
														(v320, v321) = (v266, v265);
														break 'b85;
													}
												}
												v322 = bic_r(v254, v320);
												v323 = any(&v322);
												if v323 {
													v325 = a0.wrapping_add(176u64);
													v326 = (((v325 as u64)) as *const i64).read_unaligned();
													v327 = cat_w(a2, R([vdupq_n_u32(0); 2]));
													v328 = sx64(a3);
													v329 = sx64(a4);
													v331 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
													v332 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(5632), v322, a0, v303);
													i6610ecd0b0546cd3(cx, fp.wrapping_add(5632), v322, a1, 1u32, splat64(v326 as u64), v327, v328, v329, splat64(v331 as u64), v332);
													if v323 {
														(v336, v337, v338, v339) = (v322, 0u32, v321, v320);
														'l96: loop {
															'b103: {
																if ((v337 == 0u32)) {
																	v346 = 34u32;
																	break 'b103;
																} else {
																	v346 = 36u32;
																	break 'b103;
																}
															}
															'b108: {
																v347 = i0edf9f2234daf9f7(cx, fp.wrapping_add(5632), v336, a0, v150, v346);
																v349 = ceq_r(v347, splat(4294967295u32 as u32));
																v350 = and_r(v336, v349);
																v351 = any(&v350);
																if v351 {
																	(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v350)] as u32));
																	v354 = bsl_r(v350, splat(18u32 as u32), v338);
																	v355 = orr_r(v339, v350);
																	(v358, v359) = (v355, v354);
																	break 'b108;
																} else {
																	(v358, v359) = (v339, v338);
																	break 'b108;
																}
															}
															'b111: {
																v360 = bic_r(v336, v358);
																v361 = any(&v360);
																if v361 {
																	v363 = (((v325 as u64)) as *const i64).read_unaligned();
																	v364 = (v337 as i64);
																	i6610ecd0b0546cd3(cx, fp.wrapping_add(5632), v360, a1, 2u32, splat64(v363 as u64), v327, v328, v329, splat64(v364 as u64), cat_w(v347, R([vdupq_n_u32(0); 2])));
																	v367 = ifaa3964a451bff97(cx, fp.wrapping_add(5632), v360, a0, a1, v347, a7);
																	v369 = cne_r(v367, splat(4294967295u32 as u32));
																	v370 = and_r(v360, v369);
																	v371 = bsl_r(v370, v367, v359);
																	v372 = orr_r(v358, v370);
																	(v375, v376) = (v372, v371);
																	break 'b111;
																} else {
																	(v375, v376) = (v358, v359);
																	break 'b111;
																}
															}
															v377 = bic_r(v336, v375);
															v378 = any(&v377);
															if v378 {
																v380 = v337.wrapping_add(1u32);
																if v378 {
																	if ((v380 < 2u32)) {
																		(v336, v337, v338, v339) = (v377, v380, v376, v375);
																		continue 'l96;
																	} else {
																		(v310, v311) = (v375, v376);
																		break 'b80;
																	}
																} else {
																	(v310, v311) = (v375, v376);
																	break 'b80;
																}
															} else {
																(v310, v311) = (v375, v376);
																break 'b80;
															}
														}
													} else {
														(v310, v311) = (v320, v321);
														break 'b80;
													}
												} else {
													(v310, v311) = (v320, v321);
													break 'b80;
												}
											} else {
												(v310, v311) = (v266, v265);
												break 'b80;
											}
										}
										v312 = bic_r(v249, v310);
										v313 = any(&v312);
										if v313 {
											v389 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
											v390 = cat_w(a2, R([vdupq_n_u32(0); 2]));
											v391 = sx64(a3);
											v392 = sx64(a4);
											v393 = ((-1i64 as i32) as i64);
											i6610ecd0b0546cd3(cx, fp.wrapping_add(5632), v312, a1, 2u32, splat64(v389 as u64), v390, v391, v392, splat64(v393 as u64), cat_w(v149, R([vdupq_n_u32(0); 2])));
											v396 = ifaa3964a451bff97(cx, fp.wrapping_add(5632), v312, a0, a1, v149, a7);
											v397 = bsl_r(v312, v396, v311);
											v398 = orr_r(v310, v312);
											(v237, v238) = (v398, v397);
											break 'b55;
										} else {
											(v237, v238) = (v310, v311);
											break 'b55;
										}
									} else {
										(v237, v238) = (v247, v248);
										break 'b55;
									}
								} else {
									(v237, v238) = (v190, v191);
									break 'b55;
								}
							}
							v239 = bic_r(v192, v237);
							v240 = any(&v239);
							if v240 {
								'b66: {
									v401 = a0.wrapping_add(176u64);
									v402 = (((v401 as u64)) as *const i64).read_unaligned();
									v403 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v404 = sx64(a3);
									v405 = sx64(a4);
									v407 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
									v408 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(5632), v239, a0, v132);
									i6610ecd0b0546cd3(cx, fp.wrapping_add(5632), v239, a1, 1u32, splat64(v402 as u64), v403, v404, v405, splat64(v407 as u64), v408);
									if v240 {
										(v412, v413, v414, v415) = (v239, 0u32, v238, v237);
										'l65: loop {
											'b75: {
												if ((v413 == 0u32)) {
													v427 = v149;
													break 'b75;
												} else {
													v427 = v150;
													break 'b75;
												}
											}
											'b88: {
												v429 = ceq_r(v427, splat(4294967295u32 as u32));
												v430 = and_r(v412, v429);
												v431 = any(&v430);
												if v431 {
													(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v430)] as u32));
													v434 = bsl_r(v430, splat(12u32 as u32), v414);
													v435 = orr_r(v415, v430);
													(v438, v439) = (v435, v434);
													break 'b88;
												} else {
													(v438, v439) = (v415, v414);
													break 'b88;
												}
											}
											'b95: {
												v440 = bic_r(v412, v438);
												v441 = any(&v440);
												if v441 {
													v443 = (((v401 as u64)) as *const i64).read_unaligned();
													v444 = (v413 as i64);
													i6610ecd0b0546cd3(cx, fp.wrapping_add(5632), v440, a1, 2u32, splat64(v443 as u64), v403, v404, v405, splat64(v444 as u64), cat_w(v427, R([vdupq_n_u32(0); 2])));
													v447 = ifaa3964a451bff97(cx, fp.wrapping_add(5632), v440, a0, a1, v427, a7);
													v449 = cne_r(v447, splat(4294967295u32 as u32));
													v450 = and_r(v440, v449);
													v451 = bsl_r(v450, v447, v439);
													v452 = orr_r(v438, v450);
													(v455, v456) = (v452, v451);
													break 'b95;
												} else {
													(v455, v456) = (v438, v439);
													break 'b95;
												}
											}
											v457 = bic_r(v412, v455);
											v458 = any(&v457);
											if v458 {
												v460 = v413.wrapping_add(1u32);
												if v458 {
													if ((v460 < 2u32)) {
														(v412, v413, v414, v415) = (v457, v460, v456, v455);
														continue 'l65;
													} else {
														(v418, v419) = (v455, v456);
														break 'b66;
													}
												} else {
													(v418, v419) = (v455, v456);
													break 'b66;
												}
											} else {
												(v418, v419) = (v455, v456);
												break 'b66;
											}
										}
									} else {
										(v418, v419) = (v237, v238);
										break 'b66;
									}
								}
								v420 = bic_r(v239, v418);
								v421 = bsl_r(v420, splat(4294967295u32 as u32), v419);
								v67 = v421;
								break 'b8;
							} else {
								v67 = v238;
								break 'b8;
							}
						} else {
							v67 = v191;
							break 'b8;
						}
					} else {
						v67 = v145;
						break 'b8;
					}
				} else {
					v67 = v128;
					break 'b8;
				}
			} else {
				v67 = v77;
				break 'b8;
			}
		} else {
			v67 = v57;
			break 'b8;
		}
	}
	return v67;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie86b9a480c4ed17b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = ie64f519a97fa5d83(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	i7f2369e7e182d623(cx, fp.wrapping_add(9728), v0, a0, v5);
	v8 = fla((fp as u64).wrapping_add(18432), 80);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i0e3adb03cd4f352b(cx, fp.wrapping_add(9728), v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `intern_hash_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie8931a194834c6c2(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: R<4>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = a2.wrapping_add(((v82.wrapping_mul(v51) as u64)));
								v143 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v143 as u64) as *mut u8, 176);
								v145 = fla((fp as u64).wrapping_add(27904), 32);
								cpy(at((fp as u64).wrapping_add(27904), iota(0), 32), [(v142 as u64); 8], &v112, 32);
								v148 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v149 = if4efe24dd03617c6(cx, fp.wrapping_add(29696), v112, v143, v148);
								v150 = fla((fp as u64).wrapping_add(27920), 32);
								v151 = ld_u64(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 32);
								v152 = (((fp as u64).wrapping_add(27920).wrapping_add(first(&v112) as u64 * 32)) as *const u64).read_unaligned();
								v156 = (((v149.wrapping_add(((v152 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v159 = v156;
								break 'b25;
							} else {
								v159 = v44;
								break 'b25;
							}
						}
						v161 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v159 as u32)))[first(&v61) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v61, v89, v161);
						if v62 {
							v164 = v82.wrapping_add(1u32);
							if v62 {
								if ((v164 < v47)) {
									v82 = v164;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie8e4a9b4493208d5(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i0e89f88ca055ea1f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie8ea7127cde58a16(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = ifb73ca8896a8b95f(cx, fp.wrapping_add(3072), v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ifc06e1ae9b5982a0(cx, fp.wrapping_add(2048), v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i1ff423f41c5c82a7(cx, fp.wrapping_add(2048), v34, a0, a1, v17);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `probe_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie8f48420da6e021b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: i64;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v38: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: u64;
	let mut v76: R<4>;
	let mut v77: R<4>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64_o(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 2]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = ic8c47fa31c466659(cx, fp.wrapping_add(1024), v63, v66, v68, and_r((lo::<2, 4>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = i68d48602704be2a7(cx, fp.wrapping_add(0), v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `probe_of_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie910367c6c691d18(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v16: R<4>;
	let mut v31: u64;
	let mut v36: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v39: u32;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v26 = clt_r(splat(v12 as u32), a4);
				v27 = and_r(v11, v26);
				v28 = any(&v27);
				if v28 {
					v31 = (v12 as u64);
					v36 = bsl_w(v27, orr_r(v13, splat64(v31.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v28 {
						v39 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v27, v39, v36);
						continue 'l1;
					} else {
						v16 = v36;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((fp as u64).wrapping_add(38144), 376);
			v18 = fla((fp as u64).wrapping_add(50176), 376);
			v19 = (l64(a0)[first(&v1) & 7] as u64);
			v21 = eq64(a0, splat64(v19 as u64));
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				i89c8144a56c242b0(cx, fp.wrapping_add(74752), v1, a0, a1);
				v43 = fla((fp as u64).wrapping_add(92672), 376);
				cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v1, 376);
				break 'b11;
			} else {
				id424d5854681d2d9(cx, fp.wrapping_add(74752), v1, v19, a1);
				v47 = fla((fp as u64).wrapping_add(92672), 376);
				cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v1, 376);
				break 'b11;
			}
		}
		cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v1, 376);
		v51 = fla((fp as u64).wrapping_add(38448), 376);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 376)) as *mut u8);
		v53 = fla((fp as u64).wrapping_add(38320), 376);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(38320)).wrapping_add(j as u64 * 376)) as *mut u8);
		v55 = fla((fp as u64).wrapping_add(38440), 376);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38440)).wrapping_add(j as u64 * 376)) as *mut u8);
		v57 = fla((fp as u64).wrapping_add(38424), 376);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 376)) as *mut u8);
		v59 = fla((fp as u64).wrapping_add(38432), 376);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38432)).wrapping_add(j as u64 * 376)) as *mut u8);
		v61 = fla((fp as u64).wrapping_add(62464), 376);
		cpyb((fp as u64).wrapping_add(62464), (fp as u64).wrapping_add(38144), &v1, 376);
		v63 = fla((fp as u64).wrapping_add(6912), 376);
		cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(62464), &v1, 376);
		v65 = fla((fp as u64).wrapping_add(18944), 376);
		cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(6912), &v1, 376);
		return ;
	}
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9253be96135818e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = if4efe24dd03617c6(cx, fp.wrapping_add(9216), v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = if4efe24dd03617c6(cx, fp.wrapping_add(15872), v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = if4efe24dd03617c6(cx, fp.wrapping_add(9216), v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

