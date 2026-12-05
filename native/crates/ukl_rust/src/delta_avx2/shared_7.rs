//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f8142bf2fc058b3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v21: i64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v21 = 0i64;
		v24 = (l64(a0)[first(&v1) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = and_r(a1, splat(255u32 as u32));
				v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v33 = add64(a0, splat64(176u64 as u64));
				v34 = lda_u64(v33, v1);
				v35 = add64(a0, splat64(192u64 as u64));
				v36 = lda_u64(v35, v1);
				v37 = lda_u64(v35, v1);
				v38 = add64(a0, splat64(200u64 as u64));
				v39 = lda_u32(v38, v1);
				v41 = lda_u32(add64(v37, splat64(324u64 as u64)), v1);
				v48 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, v39), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v49 = i675235bcc561f8c1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v34, v48, v30);
				v50 = add64(a0, splat64(184u64 as u64));
				v51 = lda_u64(v50, v1);
				v52 = lda_u64(v33, v1);
				v56 = lda_u32(add64(v52, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
				v57 = i1d72faa53618a710(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v51, v56);
				v58 = lda_u64(v33, v1);
				v60 = cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v62 = lda_u32(add64(v58, v60), v1);
				v66 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v1, v66);
				v68 = bic_r(v1, v66);
				v69 = any(&v67);
				if v69 {
					v75 = lda_u64(v50, v67);
					v77 = i84d8b44f11017cc8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v67, v75, add64(a0, splat64(208u64 as u64)), v57);
					v80 = v77;
					break 'b6;
				} else {
					v80 = splat(v6 as u32);
					break 'b6;
				}
			}
			'b9: {
				v81 = bsl_r(v68, splat(4294967295u32 as u32), v80);
				v83 = cne_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v1, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = fla((cx.fp as u64).wrapping_add(16896), 48);
					cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v87), &v84, 48);
					v90 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
					v91 = fla((cx.fp as u64).wrapping_add(16920), 48);
					v92 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
					v97 = lda_u32(add64(v90, mul64(cat_w(add_r(v92, v81), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v84);
					v98 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v84, a0, v97);
					v99 = lda_u64(v35, v84);
					v100 = lda_u64(v35, v84);
					v101 = lda_u32(v38, v84);
					v102 = add_r(splat(4u32 as u32), v30);
					v104 = lda_u32(add64(v100, splat64(324u64 as u64)), v84);
					v111 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, v101), v102))), R([vdupq_n_u32(0); 1]))), v84);
					v112 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v84, v98, v111, v32);
					(v115, v116) = (v84, v112);
					break 'b9;
				} else {
					(v115, v116) = (v4, splat64(v21 as u64));
					break 'b9;
				}
			}
			v117 = bic_r(v1, v115);
			v118 = any(&v117);
			if v118 {
				'b14: {
					v120 = lda_u64(v35, v117);
					v121 = lda_u64(v35, v117);
					v122 = lda_u32(v38, v117);
					v124 = lda_u32(add64(v121, splat64(324u64 as u64)), v117);
					v131 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v117);
					v132 = v131;
					v133 = lda_u64(v33, v117);
					v135 = lda_u32(add64(v133, v60), v117);
					v138 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v139 = v138;
					v140 = and_r(v117, v139);
					v141 = any(&v140);
					if v141 {
						v144 = lda_u64(v33, v140);
						v146 = lda_u32(add64(v144, v60), v140);
						v150 = bsl_r(v140, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v138);
						v153 = v150;
						break 'b14;
					} else {
						v153 = v138;
						break 'b14;
					}
				}
				'b17: {
					v154 = v153;
					v155 = and_r(v117, v154);
					v157 = bsl_r(v155, sub_r(R([vdupq_n_u32(0); 1]), v132), v132);
					v158 = lda_u64(v35, v117);
					v159 = lda_u64(v35, v117);
					v160 = lda_u32(v38, v117);
					v161 = add_r(splat(4u32 as u32), v30);
					v163 = lda_u32(add64(v159, splat64(324u64 as u64)), v117);
					v170 = lda_u32(add64(v158, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v163, v160), v161))), R([vdupq_n_u32(0); 1]))), v117);
					v171 = lda_u64(v50, v117);
					v172 = add64(a0, splat64(208u64 as u64));
					v173 = ia67468fa9d80331c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v117, v171, v172, v57);
					v175 = cne_r(and_r(v170, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v175, cne_r(v173, splat(4294967295u32 as u32)));
					v179 = and_r(v117, v178);
					v180 = any(&v179);
					if v180 {
						v182 = ie0e4e5e42d0dfc8a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v179, a0, v172, v173, v170, v32);
						v183 = bsl_w(v179, v182, v116);
						v184 = orr_r(v115, v179);
						(v187, v188) = (v184, v183);
						break 'b17;
					} else {
						(v187, v188) = (v115, v116);
						break 'b17;
					}
				}
				v189 = bic_r(v117, v187);
				v190 = any(&v189);
				if v190 {
					v192 = lda_u64(v33, v189);
					v194 = lda_u32(add64(v192, v60), v189);
					v197 = i2b3a4c9171103d51(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v57, and_r(R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v157);
					v198 = lda_u64(v50, v189);
					v199 = i435a35f9580172a4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v198, v57, v197, v170, v32);
					v200 = bsl_w(v189, v199, v188);
					v73 = v200;
					break 'b5;
				} else {
					v73 = v188;
					break 'b5;
				}
			} else {
				v73 = v116;
				break 'b5;
			}
		} else {
			v71 = ia66c53330cf71b2a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `ch_projects`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f81504df759664d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v53: u32;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v57: u32;
	let mut v62: R<1>;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: bool;
	let mut v175: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v114: bool;
	let mut v166: u32;
	let mut v98: u32;
	let mut v108: bool;
	let mut v102: u32;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: bool;
	let mut v161: bool;
	let mut v162: R<1>;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v142: bool;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: u32;
	let mut v150: bool;
	let mut v154: bool;
	let mut v157: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53) = (v19, v10, v14, 0u32);
			'l11: loop {
				'b18: {
					v57 = (((a0.wrapping_add(((v50.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v57)) {
						(v67, v68, v69) = (0u32, v51, v52);
						'l17: loop {
							'b23: {
								v73 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
								v76 = (((a0.wrapping_add(((v73 as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 != 1u32)) {
									(v90, v91) = (v68, v69);
									break 'b23;
								} else {
									'b30: {
										v96 = (0u32 < v38);
										if v96 {
											v114 = true;
											break 'b30;
										} else {
											v114 = v96;
											break 'b30;
										}
									}
									'b40: {
										if v114 {
											v98 = 0u32;
											'l39: loop {
												'b45: {
													v102 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v98))));
													v105 = (((a0.wrapping_add(((v102 as u64))) as u64)) as *const u32).read_unaligned();
													v106 = (v105 == 2u32);
													if v106 {
														v121 = (((a0.wrapping_add(((v102.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v125 = (((a0.wrapping_add(((v73.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v126 = (v121 == v125);
														v129 = v126;
														break 'b45;
													} else {
														v129 = v106;
														break 'b45;
													}
												}
												'b48: {
													if v129 {
														v134 = (((a0.wrapping_add(((v102.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v138 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v134 == v138);
														v142 = v139;
														break 'b48;
													} else {
														v142 = v129;
														break 'b48;
													}
												}
												v143 = bic_r(v3, v68);
												v144 = any(&v143);
												if v144 {
													v147 = if any(&v143) { v98.wrapping_add(1u32) } else { v98 };
													if v144 {
														'b55: {
															v150 = (v147 < v38);
															if v150 {
																v154 = if any(&v143) { ((!v142)) } else { v150 };
																v157 = v154;
																break 'b55;
															} else {
																v157 = v150;
																break 'b55;
															}
														}
														if v157 {
															v98 = v147;
															continue 'l39;
														} else {
															v108 = v142;
															break 'b40;
														}
													} else {
														v108 = v142;
														break 'b40;
													}
												} else {
													v108 = v142;
													break 'b40;
												}
											}
										} else {
											v108 = false;
											break 'b40;
										}
									}
									v109 = bic_r(v3, v68);
									if ((!v108)) {
										v161 = if any(&v109) { true } else { v69 };
										v162 = orr_r(v68, v109);
										(v90, v91) = (v162, v161);
										break 'b23;
									} else {
										(v90, v91) = (v68, v69);
										break 'b23;
									}
								}
							}
							v92 = bic_r(v3, v90);
							v93 = any(&v92);
							if v93 {
								v166 = if any(&v92) { v67.wrapping_add(1u32) } else { v67 };
								if v93 {
									if ((v166 < v57)) {
										(v67, v68, v69) = (v166, v90, v91);
										continue 'l17;
									} else {
										(v79, v80) = (v90, v91);
										break 'b18;
									}
								} else {
									(v79, v80) = (v90, v91);
									break 'b18;
								}
							} else {
								(v79, v80) = (v90, v91);
								break 'b18;
							}
						}
					} else {
						(v79, v80) = (v51, v52);
						break 'b18;
					}
				}
				v84 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v57))));
				v85 = bic_r(v3, v79);
				v86 = any(&v85);
				if v86 {
					v175 = if any(&v85) { v53.wrapping_add(1u32) } else { v53 };
					if v86 {
						if ((v175 < v18)) {
							(v50, v51, v52, v53) = (v84, v79, v80, v175);
							continue 'l11;
						} else {
							(v60, v61) = (v79, v80);
							break 'b12;
						}
					} else {
						(v60, v61) = (v79, v80);
						break 'b12;
					}
				} else {
					(v60, v61) = (v79, v80);
					break 'b12;
				}
			}
		} else {
			(v60, v61) = (v10, v14);
			break 'b12;
		}
	}
	v62 = bic_r(v3, v60);
	return (if any(&v62) { false } else { v61 });
}

/// `rr_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f894fed9cb6be53(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	'b3: {
		v0 = k;
		v7 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fb974fffa2ad4db(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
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
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v62: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v3) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v27 = lda_u32(add64(v25, splat64(0u64 as u64)), v3);
			(v33, v34, v35, v36) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(v34, v27);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a1, a2, v34);
							v51 = ifb8c4991d0c6d268(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, a3, v34);
							v53 = ne64(v50, v51);
							v54 = and_r(v46, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v35);
							v56 = orr_r(v36, v54);
							v57 = bic_r(v46, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v39, v40) = (v56, v55);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v3, v39);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i4ef7d90fa6f02914(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, a2, a3);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20049eb446bcdcc5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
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
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20157f5e26775d20(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v24: R<1>;
	let mut v49: u32;
	let mut v54: bool;
	let mut v77: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v86: u8;
	let mut v87: u32;
	let mut v89: u8;
	let mut v90: u32;
	let mut v92: u8;
	let mut v93: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v143: u32;
	let mut v163: u8;
	let mut v164: u32;
	let mut v168: u32;
	let mut v145: u64;
	let mut v194: u32;
	let mut v149: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v202: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v156: u32;
	let mut v136: u32;
	let mut v206: u64;
	let mut v211: u32;
	let mut v137: u64;
	let mut v221: u32;
	let mut v231: u32;
	let mut v234: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v219: u32;
	v24 = k;
	v49 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v49 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v54 = any(&v24);
			if v54 {
				v77 = v49.wrapping_add(1u32);
				if v54 {
					if ((v77 < 34u32)) {
						v49 = v77;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v56 = a2.wrapping_add(4u64);
				v58 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v56 as u64)) as *mut u32).write_unaligned(v58);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v64 = a2.wrapping_add(92u64);
				v66 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v64 as u64)) as *mut u32).write_unaligned(v66);
				v68 = a2.wrapping_add(100u64);
				v70 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v68 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1u32));
				v74 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v74 == 1414548820u32)) {
					v105 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v105 == 927092801u32)) {
						'b17: {
							v109 = a0.wrapping_add(60u64);
							v110 = (((v109 as u64)) as *const u32).read_unaligned();
							v111 = (v110 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v114 = a2.wrapping_add(20u64);
							v116 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v114 as u64)) as *mut u32).write_unaligned(v116);
							v118 = a2.wrapping_add(24u64);
							v120 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v118 as u64)) as *mut u32).write_unaligned(v120);
							v122 = a2.wrapping_add(28u64);
							v124 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v122 as u64)) as *mut u32).write_unaligned(v124);
							v126 = a2.wrapping_add(32u64);
							v127 = (((v109 as u64)) as *const u32).read_unaligned();
							(((v126 as u64)) as *mut u32).write_unaligned(v127);
							v129 = a2.wrapping_add(36u64);
							v131 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v129 as u64)) as *mut u32).write_unaligned(v131);
							v133 = a2.wrapping_add(40u64);
							if v111 {
								v143 = 12u32;
								break 'b17;
							} else {
								v143 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v133 as u64)) as *mut u32).write_unaligned(v143);
							v145 = a2.wrapping_add(44u64);
							if v111 {
								v149 = 2863311531u32;
								break 'b25;
							} else {
								v149 = 2290649225u32;
								break 'b25;
							}
						}
						(((v145 as u64)) as *mut u32).write_unaligned(v149);
						v151 = a2.wrapping_add(96u64);
						v153 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v151 as u64)) as *mut u32).write_unaligned(v153);
						v156 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v136 = v156;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v86 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v87 = (v86 as u32);
			v89 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v90 = (v89 as u32);
			v92 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v93 = (v92 as u32);
			v95 = (v87 | v90.wrapping_shl(4u32 as u32));
			v97 = (v95 | v93.wrapping_shl(8u32 as u32));
			v99 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v102 = (v97 | (((v99 as u32)).wrapping_shl(12u32 as u32)));
			(v158, v159) = (0u32, v102);
			'l16: loop {
				'b24: {
					v163 = (((a0.wrapping_add(((32u32.wrapping_add(v158) as u64))) as u64)) as *const u8).read_unaligned();
					v164 = (v163 as u32);
					v168 = (v159 | v164.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v158)) as u32));
					if v54 {
						v194 = v158.wrapping_add(1u32);
						if v54 {
							if ((v194 < 4u32)) {
								(v158, v159) = (v194, v168);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v168);
				v174 = a2.wrapping_add(20u64);
				v176 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v176);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v180 = a2.wrapping_add(28u64);
				v181 = 1u32.wrapping_add(v87);
				(((v180 as u64)) as *mut u32).write_unaligned(v181);
				v183 = a2.wrapping_add(32u64);
				v184 = v181.wrapping_add(v90);
				(((v183 as u64)) as *mut u32).write_unaligned(v184);
				v186 = a2.wrapping_add(36u64);
				(((v186 as u64)) as *mut u32).write_unaligned(v184.wrapping_add(v93));
				v189 = a2.wrapping_add(40u64);
				v191 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(v191);
				v202 = 0u32;
				'l28: loop {
					'b36: {
						v206 = a2.wrapping_add((((11u32.wrapping_add(v202) as u64)).wrapping_mul(4u64)));
						v211 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v206 as u64)) as *mut u32).write_unaligned(v211);
						if v54 {
							v221 = v202.wrapping_add(1u32);
							if v54 {
								if ((v221 < 8u32)) {
									v202 = v221;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v214 = a2.wrapping_add(96u64);
					v216 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v214 as u64)) as *mut u32).write_unaligned(v216);
					v219 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v136 = v219;
					break 'b29;
				}
			}
		}
		'b37: {
			v137 = a2.wrapping_add(120u64);
			if ((a1 > ((v136 as u64)))) {
				v231 = v136.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v234 = v231;
				break 'b37;
			} else {
				v234 = 0u32;
				break 'b37;
			}
		}
		(((v137 as u64)) as *mut u32).write_unaligned(v234);
		return ;
	}
}

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i205525f38af87f8b(cx: Cx) {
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
	i219e2b4c69a2ffaa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i205733c755cb4a20(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), [(a0 as u64); 8], &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6192), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6196), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6200), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6188), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6204), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6208), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6212), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6216), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6220), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6224), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6064), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6184), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6152), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6160), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6168), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6176), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(17408), 352);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(5888), &v3, 352);
	return ;
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i206a0c609077d3f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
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
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<1>;
	let mut v163: u32;
	let mut v167: R<1>;
	let mut v169: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ie8f2ba6bcec6733b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 1u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
				v148 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 48);
				core::ptr::copy((v146 as u64) as *const u8, (v135 as u64) as *mut u8, 48);
				v152 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v152);
				v155 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v155);
				v157 = (((v122 as u64)) as *const u32).read_unaligned();
				v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v157);
				v159 = (((v136 as u64)) as *const u32).read_unaligned();
				v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v159);
				v161 = id96240abfa6ff2ff(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v118, v153, v156, v158, v160, v135, v121, v85, v126, 1u32, 0u64, 0u32);
				v163 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v85), splat(3u32 as u32))));
				v169 = add64(splat64(v121 as u64), cat_w(v167, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v167); stj_u32(v131, orr_r(splat(268435456u32 as u32), v161), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_lost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i207ca7650a61b5db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = ie3b30d0d21885af0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20a003ca37d54efd(cx: Cx) {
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
	id540ef2309b3278e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20a59dd5f20afa7f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i6398e3f6669eadd2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i112918f6558d89c2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20b6434e7a86cd13(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v56: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25088);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (cx.fp as u64).wrapping_add(28416);
		i5c39fcd420b3250c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
		v39 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v39 as u64) as *const u8, (v37 as u64) as *mut u8, 104);
		core::ptr::copy((v37 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v43 = (((v32 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v49 = (cx.fp as u64).wrapping_add(25188);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (cx.fp as u64).wrapping_add(25184);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v54 = v50.wrapping_mul(v52).wrapping_mul(6u32);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20d767212bc355a7(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = i8fe40b143e235835(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, splat64(a1 as u64), v14, v22, a3);
		{ let i = words1(v25); stj_u64(v1, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2133d375745aaae7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
					v41 = ie003b7ab7d8ab15c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i36c4f443ba19f578(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i217b537e5a6fa2b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2140caf534e8bb3a(cx: Cx) {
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
	i81f2ab30b20e7319(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21705bc69024ee4a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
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
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2177c9af1797eb9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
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
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i82141349528a2365(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i217b537e5a6fa2b2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ie2213edd701bba47(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i69b76df99afe8245(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i219e2b4c69a2ffaa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v107 = cne_r(v75, splat(0u32 as u32));
			v108 = and_r(v94, v107);
			v109 = orr_r(v93, v108);
			v110 = bic_r(v94, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (cx.fp as u64).wrapping_add(19968);
				v115 = (cx.fp as u64).wrapping_add(26624);
				iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v61, v64, true);
				v117 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v117 as u64) as *const u8, (v115 as u64) as *mut u8, 208);
				core::ptr::copy((v115 as u64) as *const u8, (v114 as u64) as *mut u8, 208);
				v120 = (cx.fp as u64).wrapping_add(33280);
				v121 = v61.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v122);
				v124 = (cx.fp as u64).wrapping_add(20172);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				v126 = (cx.fp as u64).wrapping_add(35328);
				iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v123, v125);
				v128 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v128 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
				core::ptr::copy((v126 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v131 = (((v121 as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v131);
				v133 = (cx.fp as u64).wrapping_add(37632);
				v135 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v135);
				v137 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v120 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
				v139 = (((v137 as u64)) as *const u64).read_unaligned();
				v141 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = (cx.fp as u64).wrapping_add(40960);
				i5c39fcd420b3250c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v136, v114, v141);
				v144 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 104);
				core::ptr::copy((v142 as u64) as *const u8, (v133 as u64) as *mut u8, 104);
				v147 = (cx.fp as u64).wrapping_add(44288);
				i74547f773fb602c6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v114, v120, v132, v133);
				v149 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 352);
				i83abb70047592203(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v147, v132, v72);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `cand_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21b11a5a99999001(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = lda_u32(add64(a1, splat64(16u64 as u64)), v0);
		v14 = clt_r(a4, v12);
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = if874d74d150a9dac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ia6011632db251eef(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21eca8c32cfa15ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	v1 = k;
	v10 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i4fe43e6d8ebc1b10(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i86d6e0d235dea2f1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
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

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21f1e8eb2cea0b23(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	v6 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v15 = false;
	(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v10 as u32), v11, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v17);
			if v26 {
				v32 = cne_r(v18, splat(4294967295u32 as u32));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v33, a0, v18);
						v39 = lda_u32(add64(v37, splat64(328u64 as u64)), v33);
						v41 = bsl_r(v33, ceq_r(v39, splat(810440018u32 as u32)), v19);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v48 = i5ac5ada1e3c7014d(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v44, v37);
							v50 = bsl_r(v44, add_r(v20, v48), v21);
							v51 = orr_r(v22, v44);
							(v54, v55) = (v51, v50);
							break 'b9;
						} else {
							(v54, v55) = (v22, v21);
							break 'b9;
						}
					}
					v56 = bic_r(v33, v54);
					v57 = any(&v56);
					if v57 {
						v60 = lda_u32(add64(v37, splat64(336u64 as u64)), v56);
						v62 = lda_u32(add64(v37, splat64(332u64 as u64)), v56);
						v64 = clt_r(v60, v62);
						v65 = and_r(v56, v64);
						v66 = bic_r(v56, v64);
						v68 = bsl_r(v66, v62, bsl_r(v65, v60, v23));
						v69 = bsl_r(v56, v68, v24);
						v71 = bsl_r(v56, add_r(v20, v69), v20);
						v73 = lda_u32(add64(v37, splat64(64u64 as u64)), v56);
						v74 = ceq_r(v73, splat(809911634u32 as u32));
						v75 = v74;
						v76 = and_r(v56, v75);
						v78 = lda_u32(add64(v37, splat64(68u64 as u64)), v76);
						v81 = and_r(v74, cgt_r(v78, splat(0u32 as u32)));
						v82 = and_r(v56, v81);
						v83 = bic_r(v56, v81);
						v85 = lda_u32(add64(v37, splat64(72u64 as u64)), v82);
						v87 = bsl_r(v83, splat(4294967295u32 as u32), bsl_r(v82, v85, v25));
						v88 = bsl_r(v56, v87, v18);
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v88, v41, v71, v55, v54, v68, v69, v87);
						continue 'l1;
					} else {
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v18, v41, v20, v55, v54, v23, v24, v25);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = bic_r(v6, v22);
		return bsl_r(v28, v20, v21);
	}
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21f2ab08747d2745(cx: Cx) {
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
	i265426659f374fbf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21fe6759612ff65e(cx: Cx) {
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
	i2a2efc598f83e598(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i220876b0faa297cd(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla((cx.fp as u64).wrapping_add(4116), 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i227da738488c83bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v157: R<1>;
	let mut v188: R<1>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 1]);
	v26 = 0u64;
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v43 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<1, 2>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 1])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v70, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v74 = cat_w(v32, R([vdupq_n_u32(0); 1]));
				v75 = shlv64(v73, and_r(lo::<1, 2>(v74), splat(63)));
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 1]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v57);
					v99 = lo::<1, 2>(v98);
					(v102, v103, v104, v105, v106) = (v89, splat(0u32 as u32), v58, v59, v60);
					'l7: loop {
						'b15: {
							v107 = any(&v102);
							if v107 {
								v116 = clt_r(v103, v36);
								v117 = and_r(v102, v116);
								v118 = any(&v117);
								if v118 {
									'b20: {
										v122 = add_r(v47, mul_r(v103, splat(776u32 as u32)));
										v123 = add_r(v122, splat(0u32 as u32));
										v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v117, v123), 1);
										v127 = mul_r(v99, v126);
										v129 = cge_r(v127, splat(16384u32 as u32));
										v130 = and_r(v117, v129);
										v131 = bic_r(v117, v129);
										v133 = bsl_r(v131, splat(64u32 as u32), bsl_r(v130, splat(16384u32 as u32), v104));
										v134 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v141 {
										v157 = bsl_r(v140, add_r(v103, splat(1u32 as u32)), v103);
										(v102, v103, v104, v105, v106) = (v140, v157, v133, v138, v139);
										continue 'l7;
									} else {
										(v109, v110, v111) = (v139, v133, v138);
										break 'b15;
									}
								} else {
									(v109, v110, v111) = (v106, v104, v105);
									break 'b15;
								}
							} else {
								(v109, v110, v111) = (v106, v104, v105);
								break 'b15;
							}
						}
						'b21: {
							v112 = bic_r(v89, v109);
							v113 = any(&v112);
							if v113 {
								v160 = add_r(v54, splat(1u32 as u32));
								{ let i = words1(v48); stj_u32(v112, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v162 = add_r(v28, splat(4u32 as u32));
								v164 = add64(splat64(a0 as u64), cat_w(v162, R([vdupq_n_u32(0); 1])));
								v165 = R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-2))));
								v169 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v165, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<1, 2>(v74), splat(63)));
								v171 = cat_w(and_r(v160, splat(3)), R([vdupq_n_u32(0); 1]));
								v176 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v165), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v61);
								v179 = bsl_w(v112, add64(v169, mul64(v171, v176)), v62);
								{ let i = words1(v162); stj_u32(v112, (lo::<1, 2>(v179)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v184, v185) = (v176, v179);
								break 'b21;
							} else {
								(v184, v185) = (v61, v62);
								break 'b21;
							}
						}
						if v113 {
							v188 = bsl_r(v112, add_r(v54, splat(1u32 as u32)), v54);
							(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v112, v188, v82, v85, v98, v110, v111, v109, v184, v185);
							continue 'l1;
						} else {
							(v65, v66) = (v109, v111);
							break 'b6;
						}
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b12: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v191 = add_r(v28, splat(0u32 as u32));
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 1])));
				v194 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v191), 1);
				{ let i = words1(v191); stj_u32(v67, add_r(v194, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v197 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v200 = v197;
				break 'b12;
			} else {
				v200 = v66;
				break 'b12;
			}
		}
		return v200;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22d6af6622e0b950(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22f128f065fb41e6(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = ibc4702f594d40b08(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233c0a14a34362cf(cx: Cx) {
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
	ic4703a11f8c1f3cd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23898f968db98891(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2389bf7867e80448(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i276d68b534486f17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

