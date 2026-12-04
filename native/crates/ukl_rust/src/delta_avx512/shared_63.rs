//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_reaches`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia88cb292b5850eca(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v41: bool;
	let mut v42: bool;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v49: bool;
	let mut v50: bool;
	let mut v33: u32;
	let mut v70: bool;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v63: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v94: u32;
	let mut v96: bool;
	let mut v99: bool;
	let mut v100: bool;
	let mut v224: bool;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: bool;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v229: bool;
	let mut v230: u32;
	let mut v210: u32;
	let mut v116: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v247: u32;
	let mut v252: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v264: u32;
	let mut v265: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v131: u32;
	let mut v132: u32;
	let mut v261: bool;
	let mut v266: u32;
	let mut v267: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v273: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v160: bool;
	let mut v161: bool;
	let mut v145: u32;
	let mut v146: u32;
	let mut v167: u32;
	let mut v172: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v148: u32;
	let mut v201: u32;
	let mut v149: bool;
	let mut v193: u32;
	let mut v194: u32;
	let mut v197: bool;
	'b4: {
		v2 = k;
		v9 = 0u32;
		v15 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
							continue 'l3;
						} else {
							(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
							break 'b4;
						}
					} else {
						(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
						break 'b4;
					}
				} else {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
					break 'b4;
				}
			}
		} else {
			(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v49 = if any(&v2) { false } else { v41 };
			v50 = any(&v2);
			if v50 {
				if v17 {
					(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (0u32, v42, v43, v44, v45, v46, v47, v48, v49);
					'l16: loop {
						'b24: {
							v63 = 1200u32.wrapping_add(16u32.wrapping_mul(v53));
							v67 = (((a0.wrapping_add(((v63.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = (v67 == 0u32);
							if v68 {
								v94 = (((a0.wrapping_add(((v63.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v96 = if any(&v2) { ((v94 > 0u32)) } else { v68 };
								v99 = v96;
								break 'b24;
							} else {
								v99 = v68;
								break 'b24;
							}
						}
						'b32: {
							v100 = if any(&v2) { v99 } else { v54 };
							if ((!v100)) {
								(v83, v84, v85, v86, v87, v88, v89) = (v55, v56, v57, v58, v59, v60, v61);
								break 'b32;
							} else {
								v106 = a0.wrapping_add(((v63.wrapping_add(8u32) as u64)));
								v107 = (((v106 as u64)) as *const u32).read_unaligned();
								v108 = if any(&v2) { v107 } else { v55 };
								if ((((v108 & 4u32)) != 0u32)) {
									(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
									break 'b32;
								} else {
									if v50 {
										v116 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
										v121 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *const u32).read_unaligned();
										v125 = (((a0.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v126 = if any(&v2) { v125 } else { v56 };
										if v50 {
											if v17 {
												(v129, v130, v131, v132) = (0u32, v57, v58, v59);
												'l55: loop {
													'b62: {
														v134 = 1200u32.wrapping_add(16u32.wrapping_mul(v129));
														v138 = (((a0.wrapping_add(((v134.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v138 == 0u32);
														if v139 {
															v155 = (((a0.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v157 = if any(&v2) { ((v155 > 0u32)) } else { v139 };
															v160 = v157;
															break 'b62;
														} else {
															v160 = v139;
															break 'b62;
														}
													}
													'b67: {
														v161 = if any(&v2) { v160 } else { v130 };
														if ((!v161)) {
															(v145, v146) = (v131, v132);
															break 'b67;
														} else {
															'b74: {
																v167 = (((a0.wrapping_add(((v134 as u64))) as u64)) as *const u32).read_unaligned();
																v172 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v167)) as u64))) as u64)) as *const u32).read_unaligned();
																v176 = (((a0.wrapping_add(((v172.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v177 = if any(&v2) { v176 } else { v131 };
																if ((v177 != a3)) {
																	v183 = (((a0.wrapping_add(((v134.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v184 = if any(&v2) { v183 } else { v132 };
																	if ((((v184 & 4u32)) == 0u32)) {
																		(v145, v146) = (v177, v184);
																		break 'b67;
																	} else {
																		v148 = v184;
																		break 'b74;
																	}
																} else {
																	v148 = v132;
																	break 'b74;
																}
															}
															v149 = i7c1f0b1b1f699471(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v129, v126);
															if ((!v149)) {
																(v145, v146) = (v177, v148);
																break 'b67;
															} else {
																if v50 {
																	v193 = (((v106 as u64)) as *const u32).read_unaligned();
																	v194 = if any(&v2) { v193 } else { v60 };
																	(((v106 as u64)) as *mut u32).write_unaligned(((v194 | 4u32)));
																	v197 = if any(&v2) { true } else { v61 };
																	(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v177, v148, v194, v197);
																	break 'b32;
																} else {
																	(v145, v146) = (v177, v148);
																	break 'b67;
																}
															}
														}
													}
													if v50 {
														v201 = if any(&v2) { v129.wrapping_add(1u32) } else { v129 };
														if v50 {
															if ((v201 < a1)) {
																(v129, v130, v131, v132) = (v201, v161, v145, v146);
																continue 'l55;
															} else {
																(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
																break 'b32;
															}
														} else {
															(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
															break 'b32;
														}
													} else {
														(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
														break 'b32;
													}
												}
											} else {
												(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
												break 'b32;
											}
										} else {
											(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
											break 'b32;
										}
									} else {
										(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
										break 'b32;
									}
								}
							}
						}
						if v50 {
							v210 = if any(&v2) { v53.wrapping_add(1u32) } else { v53 };
							if v50 {
								if ((v210 < a1)) {
									(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (v210, v100, v83, v84, v85, v86, v87, v88, v89);
									continue 'l16;
								} else {
									(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
									break 'b13;
								}
							} else {
								(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
								break 'b13;
							}
						} else {
							(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
							break 'b13;
						}
					}
				} else {
					(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
					break 'b13;
				}
			} else {
				(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
				break 'b13;
			}
		}
		'b23: {
			if v50 {
				if v70 {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (v70, v71, v72, v73, v74, v75, v76, v77);
					continue 'l4;
				} else {
					break 'b23;
				}
			} else {
				break 'b23;
			}
		}
		'b31: {
			if v50 {
				if v50 {
					if v17 {
						(v226, v227, v228, v229, v230) = (0u32, v9, v9, false, v9);
						'l41: loop {
							'b54: {
								v232 = 1200u32.wrapping_add(16u32.wrapping_mul(v226));
								v235 = a0.wrapping_add(((v232.wrapping_add(8u32) as u64)));
								v236 = (((v235 as u64)) as *const u32).read_unaligned();
								v237 = if any(&v2) { v236 } else { v227 };
								if ((((v237 & 4u32)) != 0u32)) {
									v247 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u32).read_unaligned();
									v252 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v247)) as u64))) as u64)) as *const u32).read_unaligned();
									v256 = (((a0.wrapping_add(((v252.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v257 = if any(&v2) { v256 } else { v228 };
									if ((v257 == a4)) {
										v261 = if any(&v2) { true } else { v229 };
										(v264, v265) = (v257, v261);
										break 'b54;
									} else {
										(v264, v265) = (v257, v229);
										break 'b54;
									}
								} else {
									(v264, v265) = (v228, v229);
									break 'b54;
								}
							}
							v266 = (((v235 as u64)) as *const u32).read_unaligned();
							v267 = if any(&v2) { v266 } else { v230 };
							(((v235 as u64)) as *mut u32).write_unaligned(((v267 & ((!4u32)))));
							if v50 {
								v273 = if any(&v2) { v226.wrapping_add(1u32) } else { v226 };
								if v50 {
									if ((v273 < a1)) {
										(v226, v227, v228, v229, v230) = (v273, v237, v264, v265, v267);
										continue 'l41;
									} else {
										v224 = v265;
										break 'b31;
									}
								} else {
									v224 = v265;
									break 'b31;
								}
							} else {
								v224 = v265;
								break 'b31;
							}
						}
					} else {
						v224 = false;
						break 'b31;
					}
				} else {
					v224 = false;
					break 'b31;
				}
			} else {
				v224 = v15;
				break 'b31;
			}
		}
		return v224;
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8909c1a93530955(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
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
		v24 = (l64(a0)[first(&v1)] as u64);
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
				v49 = i5171ea81ac65fa0b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v34, v48, v30);
				v50 = add64(a0, splat64(184u64 as u64));
				v51 = lda_u64(v50, v1);
				v52 = lda_u64(v33, v1);
				v56 = lda_u32(add64(v52, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
				v57 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v51, v56);
				v58 = lda_u64(v33, v1);
				v60 = cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v62 = lda_u32(add64(v58, v60), v1);
				v66 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v1, v66);
				v68 = bic_r(v1, v66);
				v69 = any(&v67);
				if v69 {
					v75 = lda_u64(v50, v67);
					v77 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v67, v75, add64(a0, splat64(208u64 as u64)), v57);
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
					v88 = fla(cx.fp as u64 + 16896, 48);
					cpy(at((cx.fp as u64 + 16896), iota(0), 48), l64(v87), &v84, 48);
					v90 = ld_u64(((cx.fp as u64 + 16896)) as *const u8, iota(0), 48);
					v91 = fla(cx.fp as u64 + 16920, 48);
					v92 = ld_u32(((cx.fp as u64 + 16920)) as *const u8, iota(0), 48);
					v97 = lda_u32(add64(v90, mul64(cat_w(add_r(v92, v81), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v84);
					v98 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v84, a0, v97);
					v99 = lda_u64(v35, v84);
					v100 = lda_u64(v35, v84);
					v101 = lda_u32(v38, v84);
					v102 = add_r(splat(4u32 as u32), v30);
					v104 = lda_u32(add64(v100, splat64(324u64 as u64)), v84);
					v111 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, v101), v102))), R([vdupq_n_u32(0); 1]))), v84);
					v112 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v84, v98, v111, v32);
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
					v173 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v117, v171, v172, v57);
					v175 = cne_r(and_r(v170, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v175, cne_r(v173, splat(4294967295u32 as u32)));
					v179 = and_r(v117, v178);
					v180 = any(&v179);
					if v180 {
						v182 = if164e9b0e1239784(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v179, a0, v172, v173, v170, v32);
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
					v197 = i985c5da37faf2a20(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v57, and_r(R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v157);
					v198 = lda_u64(v50, v189);
					v199 = i24bc01a29bf28345(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v198, v57, v197, v170, v32);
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
			v71 = ic9e94bc8ac51a168(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b2143bb179d4ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = i91d2b545c5939c4a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1, a3);
			v12 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i0786cc7666d55e95(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 1]));
}

/// `merge_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ba29b22e976939(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_map_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8beb02959178013(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v21: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v68: bool;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v108: R<1>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v114: bool;
	let mut v97: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v142: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v25 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a2 as u64)) as *const u64).read_unaligned();
		v28 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v30 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v33 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = mul_r(splat(8u32 as u32), v30);
			v40 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(0u32 as u32))));
			v43 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v40), 1);
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
			v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v47), 1);
			v53 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(1u32 as u32))));
			v56 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v53), 1);
			(v64, v65, v66, v67) = (v34, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v68 = any(&v64);
					if v68 {
						v77 = clt_r(v65, a6);
						v78 = and_r(v64, v77);
						v79 = any(&v78);
						if v79 {
							v82 = i24bc01a29bf28345(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v78, splat64(a0 as u64), splat64(a1 as u64), v43, v50, v56, v65);
							v86 = ld_u64((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v78, v65), 8);
							v88 = ne64(v82, v86);
							v89 = and_r(v78, v88);
							v90 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v66);
							v91 = orr_r(v67, v89);
							v92 = bic_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = bsl_r(v92, add_r(v65, splat(1u32 as u32)), v65);
								(v64, v65, v66, v67) = (v92, v97, v90, v91);
								continue 'l3;
							} else {
								(v70, v71) = (v91, v90);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					} else {
						(v70, v71) = (v67, v66);
						break 'b11;
					}
				}
				v72 = bic_r(v34, v70);
				v73 = bsl_r(v72, splat(if true { u32::MAX } else { 0 }), v71);
				v74 = orr_r(v70, v72);
				(v59, v60) = (v74, v73);
				break 'b4;
			}
		} else {
			(v59, v60) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v61 = bic_r(v2, v59);
		v62 = any(&v61);
		if v62 {
			v100 = add_r(splat(v28 as u32), a3);
			v104 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v61, v100), 4);
			v105 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v61, a0, v104);
			(v110, v111, v112, v113) = (v61, splat(0u32 as u32), v60, v59);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(v111, a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v123, v105, v30, v111);
							v131 = ld_u64((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v123, v111), 8);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v142 = bsl_r(v137, add_r(v111, splat(1u32 as u32)), v111);
								(v110, v111, v112, v113) = (v137, v142, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v61, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v60;
			break 'b13;
		}
	}
	return v108;
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8bfa33379e58fa8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v19 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v23 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v26 = cne_r(v23, splat(0u32 as u32));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v34 = lda_u64(add64(a0, add64(v19, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v27);
			v40 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28);
			v42 = bsl_w(v28, sx64(v40), v34);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `sk_label_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8cbc6043b56e471(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: u64;
	let mut v69: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = if0c6b6f72458a80c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v22, a0, a1);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v37 = bsl_w(v22, bsl_w(v35, v32, splat64(a2 as u64)), splat64(a2 as u64));
		v39 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v40 = ne64(v39, a1);
		v43 = orr_r(v40, eq64(v37, splat64(0u64 as u64)));
		v44 = and_r(v22, v43);
		v45 = orr_r(v21, v44);
		v46 = bic_r(v22, v45);
		v47 = any(&v46);
		if v47 {
			v50 = a0.wrapping_add(64u64);
			v52 = mul64(mul64(splat64(2u64 as u64), v32), v37);
			v54 = sub64(v52, mul64(v37, v37));
			v55 = (((v50 as u64)) as *const u64).read_unaligned();
			(((v50 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v55 as u64), v54))[last(&v46)] as u64));
			v58 = v37;
			v59 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v46, v25), 16);
			{ let i = words1(v25); stj_u64(v46, sub64(v59, v58), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v63 = eq64(v32, v37);
			v64 = and_r(v46, v63);
			v65 = any(&v64);
			if v65 {
				v68 = a0.wrapping_add(72u64);
				v69 = (((v68 as u64)) as *const u64).read_unaligned();
				(((v68 as u64)) as *mut u64).write_unaligned(v69.wrapping_add(1u64));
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
}

/// `consolidate_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia928a9b579fffa1c(cx: Cx) {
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
	i62e729d466350e60(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia92de719f444c52f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<2>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v37: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v71: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v73: R<1>;
	let mut v63: R<1>;
	let mut v76: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	v4 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	(v17, v18, v19, v20) = (v4, splat(0u32 as u32), splat(if v14 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v28 = cat_w(v18, R([vdupq_n_u32(0); 1]));
				v30 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v32 = lt64(v28, splat64(v30 as u64));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b11: {
						v37 = a0.wrapping_add(1360u64);
						v40 = add64(splat64(v37 as u64), mul64(cat_w(v18, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
						v42 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v33, v18), 16);
						v44 = eq64(v42, a1);
						v45 = and_r(v33, v44);
						v46 = any(&v45);
						if v46 {
							v49 = add64(v40, splat64(8u64 as u64));
							v50 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v18), 16);
							{ let i = words1(v18); stj_u64(v45, add64(v50, splat64(a2 as u64)), |j| ((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v53 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v19);
							v54 = orr_r(v20, v45);
							(v57, v58) = (v54, v53);
							break 'b11;
						} else {
							(v57, v58) = (v20, v19);
							break 'b11;
						}
					}
					v59 = bic_r(v33, v57);
					v60 = any(&v59);
					if v60 {
						v63 = bsl_r(v59, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v59, v63, v58, v57);
						continue 'l1;
					} else {
						(v23, v24) = (v57, v58);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		'b14: {
			v25 = bic_r(v4, v23);
			v26 = any(&v25);
			if v26 {
				v66 = a0.wrapping_add(16u64);
				v67 = (((v66 as u64)) as *const u64).read_unaligned();
				if ((v67 == 64u64)) {
					v73 = bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
					v71 = v73;
					break 'b14;
				} else {
					if v26 {
						v76 = a0.wrapping_add(1360u64);
						v77 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v77 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v25)] as i64));
						v83 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v83 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
						v89 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v66 as u64)) as *mut u64).write_unaligned(v89.wrapping_add(1u64));
						v92 = bsl_r(v25, splat(if true { u32::MAX } else { 0 }), v24);
						v71 = v92;
						break 'b14;
					} else {
						v71 = v24;
						break 'b14;
					}
				}
			} else {
				v71 = v24;
				break 'b14;
			}
		}
		return v71;
	}
}

/// `text_ok`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia942deb0852058fa(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v12 = fla(cx.fp as u64 + 768, 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v11 as u32), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla(cx.fp as u64 + 1024, 4);
				v25 = i87a7dadd9fd9ab85(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, splat64(a0 as u64), v12, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia99e72def1264c64(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v48: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla(cx.fp as u64 + 1536, 40);
			v22 = fla(cx.fp as u64 + 8448, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a0), &v1, 24);
			v24 = fla(cx.fp as u64 + 8472, 40);
			v26 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v28 = fla(cx.fp as u64 + 8476, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v30 = fla(cx.fp as u64 + 8480, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v32 = fla(cx.fp as u64 + 8484, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v34 = fla(cx.fp as u64 + 9728, 40);
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v36 = fla(cx.fp as u64 + 2816, 40);
			cpy(at((cx.fp as u64 + 2816), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 1536), iota(0), 40), at((cx.fp as u64 + 2816), iota(0), 40), &v1, 40);
			v39 = fla(cx.fp as u64 + 4096, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a1), &v1, 24);
			v42 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
			{ let i = words1(iota(0)); stj_u32(v1, v42, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v48 = fla(cx.fp as u64 + 5376, 40);
			cpy(at((cx.fp as u64 + 5376), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 4096), iota(0), 40), at((cx.fp as u64 + 5376), iota(0), 40), &v1, 40);
			(v56, v57, v58) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				v59 = ifa04ba30b3f5af71(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v21);
				v60 = ifa04ba30b3f5af71(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v39);
				v62 = cne_r(v59, v60);
				v63 = and_r(v56, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v57);
				v65 = orr_r(v58, v63);
				v66 = bic_r(v56, v65);
				v68 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v59.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v69 = and_r(v66, v68);
				v71 = bsl_r(v69, ceq_r(v59, splat((-1i64 as i32) as u32)), v64);
				v72 = orr_r(v65, v69);
				v73 = bic_r(v56, v72);
				v74 = any(&v73);
				if v74 {
					(v56, v57, v58) = (v73, v71, v72);
					continue 'l3;
				} else {
					v54 = v71;
					break 'b4;
				}
			}
		} else {
			v52 = ie4484a37bf28fa6d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14);
			v54 = v52;
			break 'b4;
		}
	}
	return v54;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a1975db6c7aec2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v80: R<1>;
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
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v66 = 0u32;
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v64 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v57.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, splat(v66 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	{ let i = words1(v34); stj_u32(v2, mul_r(splat(((v44 as i32)) as u32), a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9d0549b0bdbf0cc(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v16: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = splat(0u32 as u32);
			break 'b3;
		} else {
			v9 = fla(cx.fp as u64 + 5888, 80);
			idb05026c0fb1dd2d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = fla(cx.fp as u64 + 17920, 80);
			cpy(at((cx.fp as u64 + 5888), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v0, 80);
			v14 = ld_u32(((cx.fp as u64 + 5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9d23b0c16c1c7ab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
		ie41fa9aacf1e46bc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9d9429c8a750a62(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	v0 = k;
	v7 = (((a0 as u64)) as *const u64).read_unaligned();
	v9 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v12 = fla(cx.fp as u64 + 2304, 24);
	v14 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v14), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 2308, 24);
	v22 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v25 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v22), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v30 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v28));
	v33 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v30), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 2316, 24);
	v36 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v38 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v36));
	v41 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v38), 1);
	v42 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v41, v42), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 2320, 24);
	v46 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v47 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v48 = sub_r(v46, v47);
	v49 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v48, v49), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 2324, 24);
	v53 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v54 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 3072, 24);
	cpy(at((cx.fp as u64 + 3072), iota(0), 24), at((cx.fp as u64 + 2304), iota(0), 24), &v0, 24);
	return ;
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa303c286ffb584d(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v120: R<1>;
	v1 = k;
	v24 = (l64(a0)[first(&v1)] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(32u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla(cx.fp as u64 + 3328, 32);
					zro(at((cx.fp as u64 + 3328), iota(0), 32), &v42, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v50 = fla(cx.fp as u64 + 3332, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v52 = fla(cx.fp as u64 + 3336, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v54 = fla(cx.fp as u64 + 3340, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v56 = fla(cx.fp as u64 + 3344, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v58 = fla(cx.fp as u64 + 3348, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v60 = fla(cx.fp as u64 + 3352, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v62 = fla(cx.fp as u64 + 3356, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v65 = ld_u32(((cx.fp as u64 + 3328).wrapping_add((v36 as u64))) as *const u8, iota(0), 32);
					v66 = add64(a0, splat64(64u64 as u64));
					v68 = add64(v66, splat64(v35.wrapping_mul(8u64) as u64));
					v69 = lda_u64(v68, v42);
					v70 = lda_u32(v37, v42);
					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v69, v70, splat(0u32 as u32), a2);
					v72 = lda_u64(v68, v42);
					v73 = lda_u32(v37, v42);
					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v72, v73, splat(1u32 as u32), a3);
					v76 = cgt_r(v65, splat(2u32 as u32));
					v77 = and_r(v42, v76);
					v78 = any(&v77);
					if v78 {
						v86 = lda_u64(v68, v77);
						v87 = lda_u32(v37, v77);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v77, v86, v87, splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v92 = cgt_r(v65, splat(3u32 as u32));
					v93 = and_r(v42, v92);
					v94 = any(&v93);
					if v94 {
						v96 = lda_u64(v68, v93);
						v97 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v96, v97, splat(3u32 as u32), splat64(a5 as u64));
						v99 = lda_u64(v68, v93);
						v100 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v99, v100, splat(4u32 as u32), a6);
						v102 = lda_u64(v68, v93);
						v103 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v102, v103, splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v107 = lda_u64(v68, v42);
				v108 = lda_u32(v37, v42);
				v110 = lda_u32(add64(a0, splat64(132u64 as u64)), v42);
				v112 = lda_u64(add64(v107, splat64(600u64 as u64)), v42);
				sta_u32(add64(v107, add64(v112, cat_w(mul_r(splat(4u32 as u32), v108), R([vdupq_n_u32(0); 1])))), v42, v110);
				ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v42, v107, v108, v110);
				v120 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v120, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v81 = add64(a0, splat64(v36 as u64));
		v82 = lda_u32(v81, v1);
		sta_u32(v81, v1, add_r(v82, splat(1u32 as u32)));
		return ;
	} else {
		i6680ee9b546f16a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa45e6f66488ab1c(cx: Cx, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa544adacbb3deae(cx: Cx) {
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
	i5c03a44a44ed5e81(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa6ebe76bb7d75bf(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v16: u8;
	let mut v18: R<1>;
	let mut v19: u8;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v35: u8;
	let mut v39: u8;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v56: u8;
	let mut v57: u8;
	let mut v60: u64;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v80: u64;
	let mut v83: u64;
	v3 = k;
	v6 = 0u64;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = 0u8;
	(v18, v19, v20, v21, v22, v23) = (v3, v16, 0u32, 0u64, v6, v7);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(8u64);
			v25 = (((base_on(&v18, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((base_on(&v18, (a0.wrapping_add(12u64) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v25 >= v27)) {
				if any(&v18) { (((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8)); }
				v35 = if any(&v18) { 0u8 } else { v19 };
				v39 = v35;
				break 'b4;
			} else {
				v37 = any(&v18);
				if v37 {
					v50 = (((a0 as u64)) as *const u64).read_unaligned();
					v51 = (((v24 as u64)) as *const u32).read_unaligned();
					(((v24 as u64)) as *mut u32).write_unaligned(v51.wrapping_add(1u32));
					v56 = (((v50.wrapping_add(((v51 as u64))) as u64)) as *const u8).read_unaligned();
					v57 = if any(&v18) { v56 } else { v19 };
					v39 = v57;
					break 'b4;
				} else {
					v39 = v19;
					break 'b4;
				}
			}
		}
		'b9: {
			v40 = (v39 as u32);
			v42 = (((v40 & 127u32)) as u64);
			v45 = (v21 | v42.wrapping_shl(((v20 as u64)) as u32));
			v46 = if any(&v18) { v45 } else { v21 };
			if ((((v40 & 128u32)) == 0u32)) {
				v60 = if any(&v18) { v45 } else { v22 };
				v61 = orr_r(v23, v18);
				(v64, v65) = (v61, v60);
				break 'b9;
			} else {
				(v64, v65) = (v23, v22);
				break 'b9;
			}
		}
		'b14: {
			v66 = bic_r(v18, v64);
			v67 = any(&v66);
			if v67 {
				v70 = if any(&v66) { v20.wrapping_add(7u32) } else { v20 };
				if v67 {
					if ((v70 < 64u32)) {
						(v18, v19, v20, v21, v22, v23) = (v66, v39, v70, v46, v65, v64);
						continue 'l1;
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
		'b19: {
			v30 = bic_r(v3, v64);
			v31 = any(&v30);
			if v31 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v80 = if any(&v30) { 0u64 } else { v65 };
				v83 = v80;
				break 'b19;
			} else {
				v83 = v65;
				break 'b19;
			}
		}
		return v83;
	}
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaaae29bd6d60458(cx: Cx) {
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
	ic9e1fa7a1ee8326c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab739657804c200(cx: Cx) {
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
	i174caf9bc76e630d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf88947174be900(cx: Cx) {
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
	i4b4451eb5bfd08ea(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab15371d32a369ec(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = iab615aa08b383605(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5130c6c7bdf47a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = i22c1c3052a9a329b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab615aa08b383605(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab7285938e356a04(cx: Cx) {
	let mut v6: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v50: i32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<1>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<1>;
	let mut v181: R<2>;
	let mut v185: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: u32;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v227: bool;
	let mut v229: u32;
	let mut v236: u32;
	let mut v231: u32;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v279: u32;
	let mut v286: u32;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v287: u32;
	let mut v288: u32;
	let mut v255: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v257: R<1>;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v333: u32;
	let mut v338: R<2>;
	let mut v339: u64;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v342: u32;
	let mut v302: bool;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v258: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v304: R<1>;
	let mut v276: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v305: u32;
	let mut v323: R<1>;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
		v7 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as u64);
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v41 = 0u32;
		v50 = 0i32;
		v52 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v10 as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v7, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33);
	v92 = (cx.fp as u64 + 65536);
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v12, v10, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v12, v10, v95);
			v103 = v8.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v9.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v11.wrapping_add(v112);
			v114 = v12.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v40.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words1(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words1(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 208);
				v162 = fla(cx.fp as u64 + 35840, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, v103, v106, false);
				v164 = fla(cx.fp as u64 + 68096, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 68096), iota(0), 208), &v6, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v6, 208);
				v167 = fla(cx.fp as u64 + 42496, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, v169);
				v171 = fla(cx.fp as u64 + 29388, 208);
				v172 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v173 = (((cx.fp as u64 + 29388).wrapping_add(first(&v6) as u64 * 208)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 44544, 64);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v6, v176);
				v178 = any(&v177);
				if v178 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, splat64(v170 as u64), splat(v173 as u32));
					v181 = fla(cx.fp as u64 + 51712, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 51712), iota(0), 64), &v6, 64);
					break 'b28;
				} else {
					id5b9d69bea2466c0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v170, v173);
					v185 = (cx.fp as u64 + 51712);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v185 as u64); 16], &v6, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v6, 64);
			v189 = (((v168 as u64)) as *const u32).read_unaligned();
			v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, v189);
			(v192, v193, v194, v195, v196, v197) = (0u32, splat(v50 as u32), splat(v41 as u32), 0u32, splat(v41 as u32), 0u32);
			'l29: loop {
				'b32: {
					v200 = add_r(splat(v115.wrapping_mul(64u32).wrapping_add(v192) as u32), v87);
					v202 = clt_r(add_r(splat(v192 as u32), v87), splat(64u32 as u32));
					v203 = v202;
					v204 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
					v207 = and_r(v202, clt_r(v200, v204));
					v208 = bic_r(v6, v207);
					v209 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
					v210 = fla(cx.fp as u64 + 42520, 64);
					v211 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 64);
					v216 = lda_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v200)), R([vdupq_n_u32(0); 1]))), v207);
					v218 = bsl_r(v208, splat((0i64 as i32) as u32), bsl_r(v207, v216, v193));
					v220 = cne_r(v218, splat((0i64 as i32) as u32));
					v221 = bic_r(v6, v220);
					v223 = bsl_r(v221, splat(0u32 as u32), bsl_r(v220, splat(1u32 as u32), v194));
					v224 = and_r(v87, splat(15));
					v225 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-4))));
					v226 = v88.checked_div(16u32).unwrap_or(0);
					v227 = (v226 <= 1u32);
					if v227 {
						v229 = { let v = words1(v223); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v236 = v229;
						break 'b32;
					} else {
						'b37: {
							v231 = { let v = words1(v223); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v233 = ceq_r(v224, splat(0u32 as u32));
							v234 = any(&v233);
							if v234 {
								{ let i = words1(v225); stj_u32(v233, splat(v231 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						(v252, v253, v254) = (v6, v224, splat(0u32 as u32));
						'l41: loop {
							'b52: {
								v255 = any(&v252);
								if v255 {
									v262 = clt_r(v253, splat(v226 as u32));
									v263 = and_r(v252, v262);
									v264 = any(&v263);
									if v264 {
										v270 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v263, v253), 4);
										v272 = bsl_r(v263, add_r(v254, v270), v254);
										if v264 {
											v276 = bsl_r(v263, add_r(v253, splat(16u32 as u32)), v253);
											(v252, v253, v254) = (v263, v276, v272);
											continue 'l41;
										} else {
											v257 = v272;
											break 'b52;
										}
									} else {
										v257 = v254;
										break 'b52;
									}
								} else {
									v257 = v254;
									break 'b52;
								}
							}
							v258 = { let v = words1(v257); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v236 = v258;
							break 'b32;
						}
					}
				}
				'b38: {
					v237 = v195.wrapping_add(v236);
					v239 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v218.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v240 = bic_r(v6, v239);
					v242 = bsl_r(v240, splat(0u32 as u32), bsl_r(v239, splat(1u32 as u32), v196));
					if v227 {
						v279 = { let v = words1(v242); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v286 = v279;
						break 'b38;
					} else {
						'b44: {
							v281 = { let v = words1(v242); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v283 = ceq_r(v224, splat(0u32 as u32));
							v284 = any(&v283);
							if v284 {
								{ let i = words1(v225); stj_u32(v283, splat(v281 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b44;
							} else {
								break 'b44;
							}
						}
						(v299, v300, v301) = (v6, v224, splat(0u32 as u32));
						'l49: loop {
							'b59: {
								v302 = any(&v299);
								if v302 {
									v309 = clt_r(v300, splat(v226 as u32));
									v310 = and_r(v299, v309);
									v311 = any(&v310);
									if v311 {
										v317 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v310, v300), 4);
										v319 = bsl_r(v310, add_r(v301, v317), v301);
										if v311 {
											v323 = bsl_r(v310, add_r(v300, splat(16u32 as u32)), v300);
											(v299, v300, v301) = (v310, v323, v319);
											continue 'l49;
										} else {
											v304 = v319;
											break 'b59;
										}
									} else {
										v304 = v301;
										break 'b59;
									}
								} else {
									v304 = v301;
									break 'b59;
								}
							}
							v305 = { let v = words1(v304); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v286 = v305;
							break 'b38;
						}
					}
				}
				v287 = v197.wrapping_add(v286);
				v288 = v192.wrapping_add(v88);
				if ((v288 < 64u32)) {
					(v192, v193, v194, v195, v196, v197) = (v288, v218, v223, v237, v242, v287);
					continue 'l29;
				} else {
					if v118 {
						v328 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
						v329 = (((cx.fp as u64 + 42496).wrapping_add(first(&v117) as u64 * 64)) as *const u64).read_unaligned();
						v330 = fla(cx.fp as u64 + 42524, 64);
						v331 = ld_u32(((cx.fp as u64 + 42524)) as *const u8, iota(0), 64);
						v332 = (((cx.fp as u64 + 42524).wrapping_add(first(&v117) as u64 * 64)) as *const u32).read_unaligned();
						v333 = 4u32.wrapping_mul(v115);
						(((v329.wrapping_add(((v332.wrapping_add(v333) as u64))) as u64)) as *mut u32).write_unaligned(v237);
						v338 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
						v339 = (((cx.fp as u64 + 42496).wrapping_add(first(&v117) as u64 * 64)) as *const u64).read_unaligned();
						v340 = fla(cx.fp as u64 + 42528, 64);
						v341 = ld_u32(((cx.fp as u64 + 42528)) as *const u8, iota(0), 64);
						v342 = (((cx.fp as u64 + 42528).wrapping_add(first(&v117) as u64 * 64)) as *const u32).read_unaligned();
						(((v339.wrapping_add(((v342.wrapping_add(v333) as u64))) as u64)) as *mut u32).write_unaligned(v287);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `seq_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabab0df28a3e861b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v4: i64;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b5: {
		v0 = k;
		v4 = 0i64;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = id3c27423d54afaf6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
				v20 = lda_u32(a1, v0);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v0, v22);
				v24 = bic_r(v0, v22);
				v25 = any(&v23);
				if v25 {
					v31 = add64(a1, splat64(8u64 as u64));
					v32 = lda_u32(v31, v23);
					v33 = lda_u32(v31, v23);
					v35 = i1bec79c671a95793(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, a0, a1, a2, cge_r(v33, splat(3u32 as u32)));
					v36 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, v32, v19, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v4 as u64);
					break 'b6;
				}
			}
			v40 = bsl_w(v24, v19, v39);
			v29 = v40;
			break 'b5;
		} else {
			v27 = i491e5c7ce88bc9d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `anti_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabaf9af4f0c1c4c3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v130 = lda_u32(add64(v84, splat64(36u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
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
		i7213dd19d437e075(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

