//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia96c1fed60e3b3c8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v30: i32;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v105: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v191: bool;
	let mut v229: u32;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v226: R<1>;
	v3 = k;
	v13 = 0u32;
	v30 = 0i32;
	v31 = lda_u64(a1, v3);
	v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v34 = 4u32.wrapping_mul(a3);
	v38 = lda_u32(add64(v31, cat_w(add_r(v33, splat(v34 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v39 = lda_u64(a1, v3);
	v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v45 = lda_u32(add64(v39, cat_w(add_r(v41, splat(v34 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (0u32, splat(v30 as u32), splat(v13 as u32), splat(v13 as u32), v38, v45, splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v60 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v47) as u32), a4);
			v62 = clt_r(add_r(splat(v47 as u32), a4), splat(64u32 as u32));
			v63 = v62;
			v64 = and_r(v3, v63);
			v66 = lda_u32(add64(a0, splat64(204u64 as u64)), v64);
			v69 = and_r(v62, clt_r(v60, v66));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v69);
			v72 = lda_u64(a1, v70);
			v74 = lda_u32(add64(a1, splat64(24u64 as u64)), v70);
			v75 = mul_r(splat(4u32 as u32), v60);
			v79 = lda_u32(add64(v72, cat_w(add_r(v74, v75), R([vdupq_n_u32(0); 1]))), v70);
			v81 = bsl_r(v71, splat((0i64 as i32) as u32), bsl_r(v70, v79, v48));
			v82 = fla((cx.fp as u64).wrapping_add(11264), 8);
			v84 = cne_r(v81, splat((0i64 as i32) as u32));
			v85 = and_r(v3, v84);
			v86 = bic_r(v3, v84);
			v88 = bsl_r(v86, splat(0u32 as u32), bsl_r(v85, splat(1u32 as u32), v49));
			v89 = fla((cx.fp as u64).wrapping_add(11520), 8);
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v88, a4, a5, a6);
			v91 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(11520), &v3, 8);
			v94 = fla((cx.fp as u64).wrapping_add(11776), 8);
			v95 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v96 = v95;
			v97 = and_r(v3, v96);
			v98 = bic_r(v3, v96);
			v100 = bsl_r(v98, splat(0u32 as u32), bsl_r(v97, splat(1u32 as u32), v50));
			v101 = fla((cx.fp as u64).wrapping_add(12032), 8);
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v100, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(12032), &v3, 8);
			v105 = any(&v85);
			if v105 {
				'b7: {
					v107 = ld_u32(((cx.fp as u64).wrapping_add(11264)) as *const u8, iota(0), 8);
					v108 = add_r(v51, v107);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(11776)) as *const u8, iota(0), 8);
					v110 = add_r(v52, v109);
					v111 = lda_u64(a1, v85);
					v112 = lda_u64(a1, v85);
					v114 = lda_u32(add64(a1, splat64(16u64 as u64)), v85);
					v116 = lda_u32(add64(a1, splat64(20u64 as u64)), v85);
					v118 = lda_u32(add64(v112, splat64(16u64 as u64)), v85);
					v120 = cne_r(v118, splat(0u32 as u32));
					v121 = and_r(v85, v120);
					v122 = bic_r(v85, v120);
					v124 = bsl_r(v122, v114, bsl_r(v121, v116, v53));
					v125 = bsl_r(v85, v124, v54);
					v129 = lda_u32(add64(v111, cat_w(add_r(v125, v75), R([vdupq_n_u32(0); 1]))), v85);
					v130 = lda_u64(a1, v85);
					v132 = lda_u32(add64(a1, splat64(36u64 as u64)), v85);
					v133 = mul_r(splat(4u32 as u32), v108);
					sta_u32(add64(v130, cat_w(add_r(v132, v133), R([vdupq_n_u32(0); 1]))), v85, v129);
					v138 = lda_u64(a1, v85);
					v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v85);
					v143 = add64(v138, cat_w(add_r(v140, v133), R([vdupq_n_u32(0); 1])));
					v144 = and_r(v85, v96);
					v145 = bic_r(v85, v96);
					v147 = bsl_r(v145, splat(4294967295u32 as u32), bsl_r(v144, splat(1u32 as u32), v55));
					sta_u32(v143, v85, v147);
					v149 = lda_u64(a1, v85);
					v151 = lda_u32(add64(a1, splat64(48u64 as u64)), v85);
					sta_u32(add64(v149, cat_w(add_r(v151, v133), R([vdupq_n_u32(0); 1]))), v85, v110);
					v156 = add64(a0, splat64(184u64 as u64));
					v157 = lda_u64(v156, v144);
					v159 = lda_u32(add64(v157, splat64(12u64 as u64)), v144);
					v162 = and_r(v95, cne_r(v159, splat(0u32 as u32)));
					v163 = and_r(v85, v162);
					v164 = bic_r(v85, v162);
					v165 = any(&v163);
					if v165 {
						v181 = lda_u64(a1, v163);
						v183 = lda_u32(add64(a1, splat64(60u64 as u64)), v163);
						sta_u32(add64(v181, cat_w(add_r(v183, mul_r(splat(4u32 as u32), v110)), R([vdupq_n_u32(0); 1]))), v163, v129);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v191 = any(&v164);
				if v191 {
					v193 = and_r(v164, v96);
					v194 = any(&v193);
					if v194 {
						v197 = lda_u64(v156, v193);
						v199 = lda_u32(add64(v197, splat64(0u64 as u64)), v193);
						v200 = bsl_r(v193, v199, v56);
						(v203, v204, v205) = (v193, splat(0u32 as u32), v57);
						'l18: loop {
							v206 = any(&v203);
							if v206 {
								v209 = clt_r(v204, v200);
								v210 = and_r(v203, v209);
								v211 = any(&v210);
								if v211 {
									v215 = (((a2.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
									v217 = bsl_r(v210, splat(((v215 as u32)) as u32), v205);
									v218 = i669bc75235455443(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v210, a0, v129, v204);
									v219 = add_r(v217, splat(40u32 as u32));
									v220 = v218;
									v221 = (words1(v204)[first(&v210) & 7] as u32);
									v222 = i0ef08973f976084a(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v210, a2, v219, v110, v221, v220);
									if v211 {
										v226 = bsl_r(v210, add_r(v204, splat(1u32 as u32)), v204);
										(v203, v204, v205) = (v210, v226, v217);
										continue 'l18;
									} else {
										(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v217);
										break 'b6;
									}
								} else {
									(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
									break 'b6;
								}
							} else {
								(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
								break 'b6;
							}
						}
					} else {
						(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
						break 'b6;
					}
				} else {
					(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
					break 'b6;
				}
			} else {
				(v168, v169, v170, v171, v172) = (v53, v54, v55, v56, v57);
				break 'b6;
			}
		}
		v173 = fla((cx.fp as u64).wrapping_add(11268), 8);
		v174 = ld_u32(((cx.fp as u64).wrapping_add(11268)) as *const u8, iota(0), 8);
		v175 = add_r(v51, v174);
		v176 = fla((cx.fp as u64).wrapping_add(11780), 8);
		v177 = ld_u32(((cx.fp as u64).wrapping_add(11780)) as *const u8, iota(0), 8);
		v178 = add_r(v52, v177);
		v179 = any(&v3);
		if v179 {
			v229 = v47.wrapping_add(a5);
			if v179 {
				if ((v229 < 64u32)) {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v229, v81, v88, v100, v175, v178, v168, v169, v170, v171, v172);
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

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9898c186307c6bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v25: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v40: bool;
	let mut v49: u32;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v78: bool;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v135: u32;
	let mut v133: u32;
	let mut v147: u32;
	let mut v138: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32, a4);
		v35 = a0.wrapping_add(((v33 as u64)));
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v37 = (v36 == 6u32);
		if v37 {
			v42 = v37;
			break 'b3;
		} else {
			v40 = (v36 == 8u32);
			v42 = v40;
			break 'b3;
		}
	}
	'b6: {
		if ((!v42)) {
			v49 = 4294967295u32;
			break 'b6;
		} else {
			v46 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v46 == 8u32)) {
				v49 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v52 = i35d5aa60148313fb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32);
					if ((v52 == 0u32)) {
						v56 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((v56.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
						v65 = (((a0.wrapping_add(((v61.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v74, v75, v76, v77) = (v2, v65, v13, 4294967295u32);
						break 'b11;
					} else {
						v70 = (((a0.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = i9fd2d26ffd32fd7d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v70);
						if ((v71 == 4294967295u32)) {
							(v74, v75, v76, v77) = (v10, v13, 4294967293u32, v71);
							break 'b11;
						} else {
							v86 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v71).wrapping_add(4u32))) as u64)));
							v87 = (((v86 as u64)) as *const u32).read_unaligned();
							if ((v87 == 4294967295u32)) {
								(v74, v75, v76, v77) = (v10, v13, 4294967293u32, v71);
								break 'b11;
							} else {
								v91 = (((v86 as u64)) as *const u32).read_unaligned();
								(v74, v75, v76, v77) = (v2, v91, v13, v71);
								break 'b11;
							}
						}
					}
				}
				v78 = any(&v74);
				if v78 {
					'b20: {
						if ((v75 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v75.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v78 {
									'b29: {
										if ((v77 != 4294967295u32)) {
											v110 = (((a0.wrapping_add(((v33.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v110 & 16777216u32)) != 0u32)) {
												'b34: {
													v121 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v77).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v121 == 4294967295u32)) {
														v135 = 4294967295u32;
														break 'b34;
													} else {
														v133 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v121).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v135 = v133;
														break 'b34;
													}
												}
												'b37: {
													if ((v135 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v135.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v138 = if any(&v74) { 4294967292u32 } else { v76 };
												v49 = v138;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v78 {
										v147 = if any(&v74) { v75.checked_rem(8u32).unwrap_or(0) } else { v76 };
										v49 = v147;
										break 'b6;
									} else {
										v49 = v76;
										break 'b6;
									}
								} else {
									v49 = v76;
									break 'b6;
								}
							}
						}
					}
					v96 = if any(&v74) { 4294967295u32 } else { v76 };
					v49 = v96;
					break 'b6;
				} else {
					v49 = v76;
					break 'b6;
				}
			}
		}
	}
	return v49;
}

/// `order_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b524a7c1b8b996(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i06ab386eb8c24477(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaa24956cfe34c2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i8d9f17069f7908e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab844ef5ce820fd(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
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
		v24 = (l64(a0)[first(&v8) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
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
							v75 = add64(a0, splat64(300u64 as u64));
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
											v130 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, a0, 0u32);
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
																v174 = (words1(v157)[first(&v170) & 7] as u32);
																v175 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, a0, v174);
																v177 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, 0u64, 0u32, v158, v175);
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
													v163 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v162, 0u64, 0u32, v161, 24301u64);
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
										v148 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, 0u64, 0u32, v145);
										v149 = ic05174aa85cc987e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, v30, v146, v148);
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
			v35 = i88bc9c8f299f0660(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1);
			v37 = v35;
			break 'b4;
		}
	}
	return v37;
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab31ebe262ed3ae5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v17: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v66: i64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<1>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v172: u64;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v228: bool;
	let mut v182: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v230: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v244: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v254: u32;
	let mut v257: u64;
	let mut v259: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v264: u32;
	let mut v269: u32;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v222: R<1>;
	let mut v277: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v279: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v299: R<1>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: u32;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v332: u32;
	let mut v325: u32;
	let mut v335: u32;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v345: u32;
	let mut v347: u32;
	let mut v349: u64;
	let mut v350: u32;
	let mut v359: u32;
	let mut v357: u32;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v365: u32;
	let mut v366: u64;
	let mut v367: u64;
	let mut v368: u64;
	let mut v370: u64;
	let mut v371: u32;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: u32;
	let mut v385: u32;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v400: u64;
	let mut v402: u32;
	let mut v404: R<1>;
	let mut v405: u32;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v433: R<1>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v643: u64;
	let mut v644: u64;
	let mut v456: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v506: u64;
	let mut v507: u64;
	let mut v508: u32;
	let mut v509: R<1>;
	let mut v517: u32;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v574: bool;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<2>;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v525: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v640: u32;
	let mut v595: R<2>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v581: R<1>;
	let mut v585: bool;
	let mut v605: R<1>;
	let mut v608: u32;
	let mut v609: R<1>;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v628: u32;
	v17 = k;
	v50 = 0u32;
	v52 = R([vdupq_n_u32(0); 1]);
	v66 = 0i64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v17, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b19: {
					v154 = (((v90.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v157);
					if v106 {
						(v164, v165, v166, v167, v168) = (v105, splat(0u32 as u32), splat(v50 as u32), splat64(v66 as u64), splat(v50 as u32));
						'l18: loop {
							v169 = any(&v164);
							if v169 {
								v172 = (((v158.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v174 = bsl_r(v164, splat(((v172 as u32)) as u32), v166);
								v176 = clt_r(v165, v174);
								v177 = and_r(v164, v176);
								v178 = any(&v177);
								if v178 {
									'b32: {
										v182 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v165));
										v185 = ld_u64((0u64.wrapping_add((v158 as u64))) as *const u8, ix_on(v177, v182), 1);
										v186 = bsl_w(v177, v185, v167);
										v187 = lo::<1, 2>(v186);
										v188 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v177, 16);
										{ let i = words1(iota(0)); stj_u32(v177, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v191 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v177, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v193 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v177, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v195 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v177, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v197 = i24c969c5b2ad51bc(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v177, v155, v187, 0u32, v188);
										v198 = bsl_r(v177, v197, v168);
										v200 = ceq_r(v198, splat(4294967295u32 as u32));
										v201 = and_r(v177, v200);
										v202 = bic_r(v177, v201);
										v203 = any(&v202);
										if v203 {
											{ let i = words1(v198); stj_u32(v202, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v209 = add_r(v198, splat(8u32 as u32));
											v211 = add64(splat64(v155 as u64), cat_w(v209, R([vdupq_n_u32(0); 1])));
											v212 = v155.wrapping_add(376u64);
											v213 = (((v212 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v209); stj_u32(v202, splat(((v213 as u32)) as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v212 as u64)) as *mut u64).write_unaligned((l64(cat_w(v198, R([vdupq_n_u32(0); 1])))[last(&v202)] as u64));
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v178 {
										v222 = bsl_r(v177, add_r(v165, splat(1u32 as u32)), v165);
										(v164, v165, v166, v167, v168) = (v177, v222, v174, v186, v198);
										continue 'l18;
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
					} else {
						break 'b19;
					}
				}
				(v225, v226, v227) = (v17, 0u32, v52);
				'l22: loop {
					'b31: {
						v228 = any(&v225);
						if v228 {
							v235 = splat(if ((v226 < 8u32)) { u32::MAX } else { 0 });
							v236 = and_r(v225, v235);
							v237 = any(&v236);
							if v237 {
								v244 = (((v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v226)) as u64))) as u64)) as *const u32).read_unaligned();
								v246 = splat(if ((v244 == 4294967295u32)) { u32::MAX } else { 0 });
								v247 = and_r(v236, v246);
								v248 = orr_r(v227, v247);
								v249 = bic_r(v236, v248);
								v250 = any(&v249);
								if v250 {
									v254 = if any(&v249) { v226.wrapping_add(1u32) } else { v226 };
									(v225, v226, v227) = (v249, v254, v248);
									continue 'l22;
								} else {
									v230 = v248;
									break 'b31;
								}
							} else {
								v230 = v227;
								break 'b31;
							}
						} else {
							v230 = v227;
							break 'b31;
						}
					}
					v231 = bic_r(v17, v230);
					v232 = any(&v231);
					if v232 {
						v257 = (cx.fp as u64).wrapping_add(29696);
						core::ptr::copy((v76 as u64) as *const u8, (v257 as u64) as *mut u8, 176);
						v259 = (((v93 as u64)) as *const u64).read_unaligned();
						v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v231, v257, ((v259 as u32)));
						v263 = (((v261.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v264 = (v263 as u32);
						v269 = (((v147.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v264)) as u64))) as u64)) as *const u32).read_unaligned();
						(v272, v273, v274, v275, v276) = (v231, 0u32, splat64(v66 as u64), splat(v50 as u32), 0u32);
						'l39: loop {
							'b44: {
								v277 = any(&v272);
								if v277 {
									v284 = splat(if ((v273 < v264)) { u32::MAX } else { 0 });
									v285 = and_r(v272, v284);
									v286 = any(&v285);
									if v286 {
										'b49: {
											v289 = add_r(splat(v273 as u32), a30);
											v290 = clt_r(v289, splat(v264 as u32));
											v291 = v290;
											v292 = and_r(v285, v291);
											v293 = any(&v292);
											if v293 {
												v299 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v289), splat(0u32 as u32))));
												v302 = ld_u64((0u64.wrapping_add((v261 as u64))) as *const u8, ix_on(v292, v299), 1);
												v304 = bsl_w(v292, v302, v274);
												v306 = i9785759650c89732(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v292, v155, (lo::<1, 2>(v304)));
												v308 = bsl_r(v292, ceq_r(v306, splat(4294967295u32 as u32)), v290);
												(v311, v312) = (v308, v304);
												break 'b49;
											} else {
												(v311, v312) = (v290, v274);
												break 'b49;
											}
										}
										v313 = v311;
										v314 = and_r(v285, v313);
										v315 = bic_r(v285, v313);
										v317 = bsl_r(v315, splat(0u32 as u32), bsl_r(v314, splat(1u32 as u32), v275));
										v318 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v285, v317, a30, a31, a27);
										v320 = if any(&v285) { v276.wrapping_add(v318) } else { v276 };
										v321 = bic_r(v285, v230);
										v322 = any(&v321);
										if v322 {
											v325 = if any(&v321) { v273.wrapping_add(a31) } else { v273 };
											(v272, v273, v274, v275, v276) = (v321, v325, v312, v317, v320);
											continue 'l39;
										} else {
											v279 = v320;
											break 'b44;
										}
									} else {
										v279 = v276;
										break 'b44;
									}
								} else {
									v279 = v276;
									break 'b44;
								}
							}
							'b50: {
								v280 = and_r(v231, v104);
								v281 = any(&v280);
								if v281 {
									(((v118 as u64)) as *mut u32).write_unaligned(v279);
									break 'b50;
								} else {
									break 'b50;
								}
							}
							'b55: {
								v332 = (((v118 as u64)) as *const u32).read_unaligned();
								if v281 {
									v335 = ifec69eacf7d8a035(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v280, v155, v332);
									v336 = bsl_r(v280, splat(v335 as u32), splat(0u32 as u32));
									v339 = v336;
									break 'b55;
								} else {
									v339 = splat(0u32 as u32);
									break 'b55;
								}
							}
							'b58: {
								if v281 {
									(((v118 as u64)) as *mut u32).write_unaligned((words1(v339)[last(&v280)] as u32));
									break 'b58;
								} else {
									break 'b58;
								}
							}
							'b61: {
								v345 = (((v118 as u64)) as *const u32).read_unaligned();
								v347 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v155, v332);
								v349 = (((v155.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
								v350 = (v349 as u32);
								if ((v350 == 0u32)) {
									v359 = 0u32;
									break 'b61;
								} else {
									v357 = (((v155.wrapping_add(((v350.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
									v359 = v357;
									break 'b61;
								}
							}
							'b64: {
								v361 = splat(if ((v347 != v359)) { u32::MAX } else { 0 });
								v362 = bic_r(v231, v361);
								v365 = if any(&v362) { 0u32 } else { 32u32.wrapping_add(4u32.wrapping_mul(v347)) };
								v366 = v155.wrapping_add(352u64);
								v367 = (((v366 as u64)) as *const u64).read_unaligned();
								v368 = 384u64.wrapping_add(v367);
								v370 = v368.wrapping_add(((v365 as u64)));
								v371 = v332.wrapping_sub(v345);
								v375 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v101, 12u32, splat64(v370.wrapping_add((((v371 as u64)).wrapping_mul(64u64))) as u64));
								v376 = v375;
								v377 = bic_r(v231, v376);
								v379 = iffef56060c20f5e2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, bsl_r(v377, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
								if v281 {
									(((v118 as u64)) as *mut u32).write_unaligned(v379);
									break 'b64;
								} else {
									break 'b64;
								}
							}
							v385 = (((v118 as u64)) as *const u32).read_unaligned();
							if ((v385 == 0u32)) {
								return ;
							} else {
								if v232 {
									'b71: {
										v392 = splat(if ((v365 != 0u32)) { u32::MAX } else { 0 });
										v393 = and_r(v231, v392);
										v394 = any(&v393);
										if v394 {
											i2569a053c383b0e1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v393, v155, v347, a30, a31);
											break 'b71;
										} else {
											break 'b71;
										}
									}
									v400 = (((v366 as u64)) as *const u64).read_unaligned();
									v402 = 384u32.wrapping_add(((v400 as u32)));
									(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v231, 0u32, splat64(v66 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
									'l72: loop {
										'b77: {
											v414 = any(&v404);
											if v414 {
												v418 = splat(if ((v405 < v264)) { u32::MAX } else { 0 });
												v419 = and_r(v404, v418);
												v420 = any(&v419);
												if v420 {
													'b82: {
														v423 = add_r(splat(v405 as u32), a30);
														v424 = clt_r(v423, splat(v264 as u32));
														v425 = v424;
														v426 = and_r(v419, v425);
														v427 = any(&v426);
														if v427 {
															v433 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v423), splat(0u32 as u32))));
															v436 = ld_u64((0u64.wrapping_add((v261 as u64))) as *const u8, ix_on(v426, v433), 1);
															v438 = bsl_w(v426, v436, v406);
															v440 = bsl_r(v426, (lo::<1, 2>(v438)), splat(0u32 as u32));
															v441 = i9785759650c89732(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v426, v155, v440);
															v442 = bsl_r(v426, v441, splat(4294967295u32 as u32));
															v444 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v423));
															v447 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v426, v444), 1);
															v448 = bsl_r(v426, v447, splat(0u32 as u32));
															(v451, v452, v453, v454) = (v442, v448, v440, v438);
															break 'b82;
														} else {
															(v451, v452, v453, v454) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v406);
															break 'b82;
														}
													}
													'b88: {
														v456 = and_r(v424, ceq_r(v451, splat(4294967295u32 as u32)));
														v457 = fla((cx.fp as u64).wrapping_add(26624), 8);
														v458 = v456;
														v459 = and_r(v419, v458);
														v460 = bic_r(v419, v458);
														v462 = bsl_r(v460, splat(0u32 as u32), bsl_r(v459, splat(1u32 as u32), v407));
														v463 = fla((cx.fp as u64).wrapping_add(26880), 8);
														ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v419, v462, a30, a31, a27);
														v465 = fla((cx.fp as u64).wrapping_add(32768), 8);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v419, 8);
														cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v419, 8);
														v468 = fla((cx.fp as u64).wrapping_add(27136), 8);
														v469 = fla((cx.fp as u64).wrapping_add(27392), 8);
														ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v419, v452, a30, a31, a27);
														cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v419, 8);
														cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v419, 8);
														v474 = clt_r(v408, splat(v345 as u32));
														v475 = and_r(v419, v474);
														v476 = bic_r(v419, v474);
														v477 = sub_r(splat(v345 as u32), v408);
														v478 = fla((cx.fp as u64).wrapping_add(26628), 8);
														v479 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v481 = clt_r(v477, v479);
														v482 = and_r(v475, v481);
														v483 = bic_r(v475, v481);
														v484 = bsl_r(v482, v477, v409);
														v485 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v486 = bsl_r(v483, v485, v484);
														v488 = bsl_r(v476, splat(0u32 as u32), bsl_r(v475, v486, v410));
														v489 = and_r(v419, v104);
														v490 = any(&v489);
														if v490 {
															(v496, v497) = (v489, splat(0u32 as u32));
															'l87: loop {
																v498 = any(&v496);
																if v498 {
																	v501 = clt_r(v497, v488);
																	v502 = and_r(v496, v501);
																	v503 = any(&v502);
																	if v503 {
																		v506 = v155.wrapping_add(376u64);
																		v507 = (((v506 as u64)) as *const u64).read_unaligned();
																		v508 = (v507 as u32);
																		v509 = add_r(splat(1u32 as u32), v497);
																		{ let i = words1(v509); stj_u32(v502, splat(v508 as u32), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		v517 = (((v155.wrapping_add(((v508.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		(((v506 as u64)) as *mut u64).write_unaligned(((v517 as u64)));
																		v520 = bic_r(v502, v230);
																		v521 = any(&v520);
																		if v521 {
																			v525 = bsl_r(v520, add_r(v497, splat(1u32 as u32)), v497);
																			(v496, v497) = (v520, v525);
																			continue 'l87;
																		} else {
																			break 'b88;
																		}
																	} else {
																		break 'b88;
																	}
																} else {
																	break 'b88;
																}
															}
														} else {
															break 'b88;
														}
													}
													'b96: {
														if v427 {
															v528 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v529 = add_r(v408, v528);
															v531 = cne_r(v451, splat(4294967295u32 as u32));
															v532 = and_r(v426, v531);
															v533 = bic_r(v426, v531);
															v534 = bsl_r(v532, v451, v411);
															v536 = clt_r(v529, splat(v345 as u32));
															v537 = and_r(v533, v536);
															v538 = bic_r(v533, v536);
															v539 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v540 = add_r(splat(1u32 as u32), v539);
															v544 = ld_u32(base_on(&v537, 0u64.wrapping_add((a28 as u64))), ix_on(v537, v540), 4);
															v545 = bsl_r(v537, v544, v412);
															v549 = bsl_r(v538, add_r(splat(v402 as u32), mul_r(sub_r(v529, splat(v345 as u32)), splat(64u32 as u32))), v545);
															v550 = bsl_r(v533, v549, v534);
															v551 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v552 = add_r(v413, v551);
															v553 = add_r(v550, splat(4u32 as u32));
															{ let i = words1(v553); stj_u32(v426, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v572, v573) = (v426, splat(0u32 as u32));
															'l95: loop {
																'b105: {
																	v574 = any(&v572);
																	if v574 {
																		v588 = clt_r(v573, splat(4u32 as u32));
																		v589 = and_r(v572, v588);
																		v590 = any(&v589);
																		if v590 {
																			v595 = add64(add64(splat64(v155 as u64), cat_w(v550, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																			sta_u16(add64(v595, cat_w(mul_r(splat(2u32 as u32), v573), R([vdupq_n_u32(0); 1]))), v589, splat(0u16 as u32));
																			v600 = bic_r(v589, v230);
																			v601 = any(&v600);
																			if v601 {
																				v605 = bsl_r(v600, add_r(v573, splat(1u32 as u32)), v573);
																				(v572, v573) = (v600, v605);
																				continue 'l95;
																			} else {
																				break 'b105;
																			}
																		} else {
																			break 'b105;
																		}
																	} else {
																		break 'b105;
																	}
																}
																'b111: {
																	v576 = bic_r(v426, v230);
																	v577 = add_r(v550, splat(24u32 as u32));
																	{ let i = words1(v577); stj_u32(v576, splat(8u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v581 = add_r(v550, splat(28u32 as u32));
																	{ let i = words1(v581); stj_u32(v576, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v585 = any(&v576);
																	if v585 {
																		v608 = 0u32;
																		'l110: loop {
																			v609 = add_r(v550, splat(32u32 as u32));
																			v610 = 4u32.wrapping_mul(v608);
																			v611 = add_r(v609, splat(v610 as u32));
																			v613 = add64(splat64(v155 as u64), cat_w(v611, R([vdupq_n_u32(0); 1])));
																			v615 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v576, v147, v264, v269, add_r(v552, v452), v608);
																			v616 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v576, v147, v264, v269, v552, v608);
																			{ let i = words1(v611); stj_u32(v576, sub_r(v615, v616), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			if v585 {
																				v628 = v608.wrapping_add(1u32);
																				if v585 {
																					if ((v628 < 8u32)) {
																						v608 = v628;
																						continue 'l110;
																					} else {
																						break 'b111;
																					}
																				} else {
																					break 'b111;
																				}
																			} else {
																				break 'b111;
																			}
																		}
																	} else {
																		break 'b111;
																	}
																}
																{ let i = words1(v550); stj_u32(v576, v453, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v623 = and_r(v576, v458);
																v624 = any(&v623);
																if v624 {
																	i7d3efce96ccc74dc(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v623, v155, v550);
																	(v559, v560) = (v550, v549);
																	break 'b96;
																} else {
																	(v559, v560) = (v550, v549);
																	break 'b96;
																}
															}
														} else {
															(v559, v560) = (v411, v412);
															break 'b96;
														}
													}
													v561 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v563 = bsl_r(v419, add_r(v408, v561), v408);
													v564 = fla((cx.fp as u64).wrapping_add(27140), 8);
													v565 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
													v567 = bsl_r(v419, add_r(v413, v565), v413);
													v569 = bic_r(v419, v230);
													v570 = any(&v569);
													if v570 {
														v640 = if any(&v569) { v405.wrapping_add(a31) } else { v405 };
														(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v569, v640, v454, v462, v563, v486, v488, v559, v560, v567);
														continue 'l72;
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
										if v281 {
											v643 = v155.wrapping_add(368u64);
											v644 = (((v643 as u64)) as *const u64).read_unaligned();
											(((v643 as u64)) as *mut u64).write_unaligned(v644.wrapping_add(((v332 as u64))));
											if ((v332 > v345)) {
												(((v366 as u64)) as *mut u64).write_unaligned(((v402.wrapping_add(v371.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
						}
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab65542abdcfce9c(cx: Cx) {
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
	i65039a399c21aaba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab86a3d8f4a6e1c3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v50: R<2>;
	let mut v58: bool;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v84: R<1>;
	'b5: {
		v2 = k;
		v10 = 0u32;
		v15 = (l64(a0)[first(&v2) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v27 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v31 = lda_u32(add64(a1, cat_w(add_r(v27, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v32 = add_r(v27, splat(8u32 as u32));
				v36 = lda_u8(add64(a1, cat_w(add_r(v32, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v38 = i6daa17e88e9a596a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v36);
				v40 = cgt_r(v31, splat(1u32 as u32));
				v41 = and_r(v2, v40);
				v42 = any(&v41);
				if v42 {
					(v54, v55, v56, v57) = (v41, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
					'l6: loop {
						'b12: {
							v58 = any(&v54);
							if v58 {
								v66 = clt_r(v55, v31);
								v67 = and_r(v54, v66);
								v68 = any(&v67);
								if v68 {
									v74 = lda_u8(add64(a1, cat_w(add_r(v32, v55), R([vdupq_n_u32(0); 1]))), v67);
									v76 = bsl_r(v67, v74, v57);
									v77 = i6daa17e88e9a596a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, a0, a3, v76);
									v79 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, 0u64, 0u32, v56, v77);
									v80 = bsl_w(v67, v79, v56);
									if v68 {
										v84 = bsl_r(v67, add_r(v55, splat(1u32 as u32)), v55);
										(v54, v55, v56, v57) = (v67, v84, v80, v76);
										continue 'l6;
									} else {
										v60 = v80;
										break 'b12;
									}
								} else {
									v60 = v56;
									break 'b12;
								}
							} else {
								v60 = v56;
								break 'b12;
							}
						}
						v61 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, 0u64, 0u32, v60, 24301u64);
						v63 = bsl_w(v41, v61, v38);
						v50 = v63;
						break 'b7;
					}
				} else {
					v50 = v38;
					break 'b7;
				}
			}
			v52 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v50);
			v46 = v52;
			break 'b5;
		} else {
			v44 = i11d945cd3fd94dbd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, a2, a3);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabbf93630aa422a3(cx: Cx, k: R<1>, a0: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = add_r(v8, splat(v18.wrapping_sub(v7) as u32));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v12;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabe9aee5fa842d7a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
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
					v24 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v25 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v20, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v20, 80);
					v30 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v31 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v33 = cge_r(a2, v31);
					v34 = and_r(v20, v33);
					v35 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v38 = clt_r(a2, v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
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

/// `semi_flipped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac06d2786aa79967(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: bool, a4: R<1>, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: i64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v53: i64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b3: {
		v1 = k;
		v10 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v15 = v10;
			break 'b3;
		} else {
			v15 = v11;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v19 = v11;
			break 'b6;
		} else {
			v19 = v10;
			break 'b6;
		}
	}
	'b9: {
		v20 = i28c92255c5c155d2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v15, a4);
		v21 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v22 = v21;
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i28c92255c5c155d2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v23, a0, v19, a4);
			v27 = bsl_r(v23, v26, v21);
			v30 = v27;
			break 'b9;
		} else {
			v30 = v21;
			break 'b9;
		}
	}
	'b14: {
		v31 = v30;
		v32 = and_r(v1, v31);
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			'b15: {
				v36 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v33, a0, v15, a4);
				v37 = fla((cx.fp as u64).wrapping_add(14592), 80);
				i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v33, a0, v36);
				v39 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v33, 80);
				v41 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v33, v37, a4, splat(a2 as u32));
				(((a5 as u64)) as *mut i64).write_unaligned((l64(v41)[last(&v33)] as i64));
				v43 = (((a5 as u64)) as *const i64).read_unaligned();
				v44 = i258881d0398d89fd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v33, a0, v19, a2, v43);
				v45 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v46 = v45;
				v47 = and_r(v33, v46);
				v48 = any(&v47);
				if v48 {
					v53 = (((a5 as u64)) as *const i64).read_unaligned();
					v54 = fla((cx.fp as u64).wrapping_add(14592), 352);
					v55 = fla((cx.fp as u64).wrapping_add(25856), 352);
					i033f944387d2f914(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v47, a0, v15, a2, v53);
					v57 = (cx.fp as u64).wrapping_add(67072);
					cpy(at((cx.fp as u64).wrapping_add(25856), iota(0), 352), [(v57 as u64); 8], &v47, 352);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v47, 352);
					v60 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v47, v54);
					v62 = bsl_r(v47, ceq_r(v60, a4), v45);
					v65 = v62;
					break 'b15;
				} else {
					v65 = v45;
					break 'b15;
				}
			}
			v66 = bsl_r(v33, v65, splat(if false { u32::MAX } else { 0 }));
			v51 = v66;
			break 'b14;
		} else {
			v51 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v51;
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac1c94b2c252a71a(cx: Cx) {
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
	i55344e931e19f061(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac57038af6566934(cx: Cx) {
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
	i4ecdee2ab75c3aa1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac5b4383e2424b67(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) {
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
		v7 = fla((cx.fp as u64).wrapping_add(6912), 352);
		v8 = fla((cx.fp as u64).wrapping_add(18176), 352);
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
			v16 = fla((cx.fp as u64).wrapping_add(58368), 352);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(58368), &v0, 352);
			break 'b3;
		} else {
			i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, v9, a1);
			v20 = fla((cx.fp as u64).wrapping_add(58368), 352);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(58368), &v0, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v0, 352);
	v24 = fla((cx.fp as u64).wrapping_add(7212), 352);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v26 = fla((cx.fp as u64).wrapping_add(7088), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(7208), 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(7192), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(7200), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(29696), 352);
	cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(6912), &v0, 352);
	return ;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac6b67682fd9a05a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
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
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac88c3aa6f090ec4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i0e3d3111de9edd0c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i7b7a5ed09e499b69(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i519bfd0472bfaef3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacba4a62b21f3e37(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	iab31ebe262ed3ae5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacdd1a8efdef76c4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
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
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacea445cc975a6cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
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
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacf2a98d995d8097(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v67: u32;
	let mut v68: u64;
	let mut v71: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v79: u32;
	let mut v80: u64;
	let mut v84: u32;
	let mut v85: u64;
	let mut v87: u64;
	v1 = k;
	v8 = (cx.fp as u64).wrapping_add(512);
	v9 = (!63u32);
	(((v8 as u64)) as *mut u64).write_unaligned(a0.wrapping_add(((((623u32 & v9)) as u64))));
	v14 = (cx.fp as u64).wrapping_add(520);
	(((v14 as u64)) as *mut u32).write_unaligned(a1);
	v16 = (cx.fp as u64).wrapping_add(524);
	(((v16 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	v21 = (cx.fp as u64).wrapping_add(528);
	(((v21 as u64)) as *mut u32).write_unaligned(64u32);
	v23 = 4u32.wrapping_mul(a1);
	v26 = (64u32.wrapping_add(v23).wrapping_add(63u32) & v9);
	v27 = (cx.fp as u64).wrapping_add(532);
	(((v27 as u64)) as *mut u32).write_unaligned(v26);
	v31 = (v26.wrapping_add(v23).wrapping_add(63u32) & v9);
	v32 = (cx.fp as u64).wrapping_add(536);
	(((v32 as u64)) as *mut u32).write_unaligned(v31);
	v36 = (v31.wrapping_add(v23).wrapping_add(63u32) & v9);
	v37 = (cx.fp as u64).wrapping_add(540);
	(((v37 as u64)) as *mut u32).write_unaligned(v36);
	v39 = (((v16 as u64)) as *const u32).read_unaligned();
	v44 = (v36.wrapping_add(4u32.wrapping_mul(v39.wrapping_add(1u32))).wrapping_add(63u32) & v9);
	v45 = (cx.fp as u64).wrapping_add(544);
	(((v45 as u64)) as *mut u32).write_unaligned(v44);
	v47 = (((v16 as u64)) as *const u32).read_unaligned();
	v52 = (v44.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))).wrapping_add(63u32) & v9);
	v53 = (cx.fp as u64).wrapping_add(548);
	(((v53 as u64)) as *mut u32).write_unaligned(v52);
	v57 = (v52.wrapping_add(v23).wrapping_add(63u32) & v9);
	v58 = (cx.fp as u64).wrapping_add(552);
	(((v58 as u64)) as *mut u32).write_unaligned(v57);
	v62 = (v57.wrapping_add(v23).wrapping_add(63u32) & v9);
	v63 = (cx.fp as u64).wrapping_add(556);
	(((v63 as u64)) as *mut u32).write_unaligned(v62);
	v67 = (v62.wrapping_add(v23).wrapping_add(63u32) & v9);
	v68 = (cx.fp as u64).wrapping_add(560);
	(((v68 as u64)) as *mut u32).write_unaligned(v67);
	v71 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v74 = (v67.wrapping_add(v71).wrapping_add(63u32) & v9);
	v75 = (cx.fp as u64).wrapping_add(564);
	(((v75 as u64)) as *mut u32).write_unaligned(v74);
	v79 = (v74.wrapping_add(v23).wrapping_add(63u32) & v9);
	v80 = (cx.fp as u64).wrapping_add(568);
	(((v80 as u64)) as *mut u32).write_unaligned(v79);
	v84 = (v79.wrapping_add(v71).wrapping_add(63u32) & v9);
	v85 = (cx.fp as u64).wrapping_add(572);
	(((v85 as u64)) as *mut u32).write_unaligned(v84);
	v87 = (cx.fp as u64).wrapping_add(3072);
	core::ptr::copy((v8 as u64) as *const u8, (v87 as u64) as *mut u8, 64);
	return ;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacfc045aa9345c87(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			idaf8d52a5a81b6da(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v14, v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v14, v29);
								i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = ia838795fe488b94f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							v71 = bsl_r(v37, v70, v29);
							(v28, v29, v30, v31, v32) = (v37, v71, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

