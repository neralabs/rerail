//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_rfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a6e558bdf44526(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v35: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v20 = false;
	v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27, v28, v29, v30) = (v2, 0u32, splat(v9 as u32), splat(v9 as u32), splat(if v20 { u32::MAX } else { 0 }), v10, splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v31 = any(&v24);
			if v31 {
				v38 = add_r(a2, splat(8u32 as u32));
				v41 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v24, v38), 1);
				v42 = bsl_r(v24, v41, v26);
				v44 = clt_r(splat(v25 as u32), v42);
				v45 = and_r(v24, v44);
				v46 = any(&v45);
				if v46 {
					'b9: {
						v53 = bsl_r(v45, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25))) as u32)), v27);
						v55 = add64(splat64(v22 as u64), cat_w(v53, R([vdupq_n_u32(0); 1])));
						v56 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v45, v53), 1);
						v58 = ceq_r(v56, splat(3u32 as u32));
						v59 = and_r(v45, v58);
						v60 = bic_r(v45, v58);
						v61 = any(&v59);
						if v61 {
							v64 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v59, a3, a4, v25);
							v65 = add_r(v53, splat(4u32 as u32));
							v68 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v59, v65), 1);
							v71 = ic992149301483090(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v59, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v73 = ne64(v64, v71);
							v74 = and_r(v59, v73);
							v75 = bsl_r(v74, splat(if false { u32::MAX } else { 0 }), v28);
							v76 = orr_r(v29, v74);
							(v79, v80) = (v75, v76);
							break 'b9;
						} else {
							(v79, v80) = (v28, v29);
							break 'b9;
						}
					}
					'b14: {
						v81 = any(&v60);
						if v81 {
							'b15: {
								v83 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v60, v53), 1);
								v84 = ceq_r(v83, splat(2u32 as u32));
								v86 = orr_r(v84, ceq_r(v83, splat(4u32 as u32)));
								v89 = bsl_r(v60, orr_r(v86, ceq_r(v83, splat(5u32 as u32))), v30);
								v90 = v89;
								v91 = and_r(v60, v90);
								v92 = any(&v91);
								if v92 {
									v101 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v91, a3, a4, v25);
									v102 = i6cb3a9f8f5e33131(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v91, a0, a1, v53);
									v104 = bsl_r(v91, ne64(v101, v102), v89);
									v107 = v104;
									break 'b15;
								} else {
									v107 = v89;
									break 'b15;
								}
							}
							v108 = v107;
							v109 = and_r(v60, v108);
							v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v79);
							v111 = orr_r(v80, v109);
							(v95, v96, v97) = (v111, v110, v89);
							break 'b14;
						} else {
							(v95, v96, v97) = (v80, v79, v30);
							break 'b14;
						}
					}
					v98 = bic_r(v45, v95);
					v99 = any(&v98);
					if v99 {
						v113 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27, v28, v29, v30) = (v98, v113, v42, v53, v96, v95, v97);
						continue 'l1;
					} else {
						(v33, v34) = (v95, v96);
						break 'b6;
					}
				} else {
					(v33, v34) = (v29, v28);
					break 'b6;
				}
			} else {
				(v33, v34) = (v29, v28);
				break 'b6;
			}
		}
		v35 = bic_r(v2, v33);
		return bsl_r(v35, splat(if true { u32::MAX } else { 0 }), v34);
	}
}

/// `sk_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9c6d2ca801b7fc0(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u32;
	let mut v25: u64;
	let mut v31: u64;
	let mut v29: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v52: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v53: u32;
	let mut v54: i64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u64;
	let mut v79: u64;
	let mut v82: i64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v90: u32;
	let mut v175: u32;
	let mut v91: u64;
	let mut v95: bool;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u32;
	let mut v101: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v190: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v195: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v116: i64;
	let mut v196: u32;
	let mut v121: u32;
	let mut v125: i64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u8;
	let mut v137: u64;
	let mut v138: u32;
	let mut v142: u32;
	let mut v207: u8;
	let mut v163: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v147: u8;
	let mut v166: u64;
	let mut v167: u64;
	'b3: {
		v9 = k;
		v14 = 0u32;
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v25)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = (((a0 as u64)) as *const u64).read_unaligned();
			v31 = v29;
			break 'b3;
		}
	}
	if ((v31 == 0u64)) {
		return ;
	} else {
		'b9: {
			v36 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, ((a1 as u64)));
			v38 = (((v36 as i64)) as u64);
			v40 = (v38.wrapping_shr(56u64 as u32) as u32);
			v42 = (v38.wrapping_shl(8u64 as u32) | 128u64);
			if ((((v42 & 9223372036854775808u64)) == 0u64)) {
				(v46, v47) = (v42, 0u32);
				'l8: loop {
					v48 = v46.wrapping_shl(1u64 as u32);
					v49 = v47.wrapping_add(1u32);
					v50 = any(&v9);
					if v50 {
						if ((((v48 & 9223372036854775808u64)) == 0u64)) {
							(v46, v47) = (v48, v49);
							continue 'l8;
						} else {
							v52 = v49;
							break 'b9;
						}
					} else {
						v52 = v49;
						break 'b9;
					}
				}
			} else {
				v52 = 0u32;
				break 'b9;
			}
		}
		v53 = v52.wrapping_add(1u32);
		v54 = (v31 as i64);
		ia3ac3e628112139c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v36, v54.wrapping_neg());
		v57 = (((a0 as u64)) as *const u64).read_unaligned();
		(((a0 as u64)) as *mut u64).write_unaligned(v57.wrapping_sub(v31));
		v60 = a0.wrapping_add(8u64);
		v61 = (((v60 as u64)) as *const u64).read_unaligned();
		if ((v61 == 2u64)) {
			i5fcee4b10c87f282(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v31);
			return ;
		} else {
			v74 = (((v60 as u64)) as *const u64).read_unaligned();
			if ((v74 == 1u64)) {
				i19e6a943eadfb6d0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v31);
				return ;
			} else {
				v79 = (((v60 as u64)) as *const u64).read_unaligned();
				if ((v79 == 0u64)) {
					v82 = i484a6268d118011a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v54);
					if ((v82 != (0i64 as i64))) {
						return ;
					} else {
						v90 = 0u32;
						'l24: loop {
							'b32: {
								v91 = a0.wrapping_add(80u64);
								(((v91.wrapping_add(((v90 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
								v95 = any(&v9);
								if v95 {
									v101 = v90.wrapping_add(1u32);
									if v95 {
										if ((v101 < 256u32)) {
											v90 = v101;
											continue 'l24;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							v97 = a0.wrapping_add(16u64);
							v98 = (((v97 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v98)) {
								(v109, v110) = (0u32, v14);
								'l40: loop {
									'b46: {
										v111 = a0.wrapping_add(1360u64);
										v114 = v111.wrapping_add((((v109 as u64)).wrapping_mul(16u64)));
										v116 = (((v114.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
										if ((v116 <= (0i64 as i64))) {
											v121 = v110;
											break 'b46;
										} else {
											'b54: {
												v125 = (((v114.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
												v127 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, ((v125 as u64)));
												v129 = (((v127 as i64)) as u64);
												v131 = (v129.wrapping_shr(56u64 as u32) as u32);
												v133 = (v129.wrapping_shl(8u64 as u32) | 128u64);
												if ((((v133 & 9223372036854775808u64)) == 0u64)) {
													(v137, v138) = (v133, 0u32);
													'l53: loop {
														v139 = v137.wrapping_shl(1u64 as u32);
														v140 = v138.wrapping_add(1u32);
														if v95 {
															if ((((v139 & 9223372036854775808u64)) == 0u64)) {
																(v137, v138) = (v139, v140);
																continue 'l53;
															} else {
																v142 = v140;
																break 'b54;
															}
														} else {
															v142 = v140;
															break 'b54;
														}
													}
												} else {
													v142 = 0u32;
													break 'b54;
												}
											}
											v144 = if any(&v9) { v142.wrapping_add(1u32) } else { v110 };
											v146 = v91.wrapping_add(((v131 as u64)));
											v147 = (((v146 as u64)) as *const u8).read_unaligned();
											if ((v144 > ((v147 as u32)))) {
												(((v146 as u64)) as *mut u8).write_unaligned(((v144 as u8)));
												v121 = v144;
												break 'b46;
											} else {
												v121 = v144;
												break 'b46;
											}
										}
									}
									if v95 {
										v163 = v109.wrapping_add(1u32);
										if v95 {
											v166 = (v163 as u64);
											v167 = (((v97 as u64)) as *const u64).read_unaligned();
											if ((v166 < v167)) {
												(v109, v110) = (v163, v121);
												continue 'l40;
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
					'b25: {
						v85 = v40.wrapping_mul(32u32);
						v86 = (v53 < 32u32);
						if v86 {
							v175 = v53;
							break 'b25;
						} else {
							v175 = 32u32;
							break 'b25;
						}
					}
					'b33: {
						v177 = v85.wrapping_add(v175).wrapping_sub(1u32);
						v178 = a0.wrapping_add(51536u64);
						v181 = v178.wrapping_add((((v177 as u64)).wrapping_mul(4u64)));
						v182 = (((v181 as u64)) as *const u32).read_unaligned();
						v183 = (v31 as u32);
						if ((v182 > v183)) {
							v186 = (((v181 as u64)) as *const u32).read_unaligned();
							v187 = v186.wrapping_sub(v183);
							v190 = v187;
							break 'b33;
						} else {
							v190 = 0u32;
							break 'b33;
						}
					}
					'b41: {
						(((v181 as u64)) as *mut u32).write_unaligned(v190);
						if v86 {
							v195 = v53;
							break 'b41;
						} else {
							v195 = 32u32;
							break 'b41;
						}
					}
					v196 = (((v181 as u64)) as *const u32).read_unaligned();
					if ((v196 == 0u32)) {
						v199 = a0.wrapping_add(80u64);
						v201 = v199.wrapping_add(((v40 as u64)));
						v202 = (((v201 as u64)) as *const u8).read_unaligned();
						if ((v195 >= ((v202 as u32)))) {
							v207 = ie1db1a0ea7bae38d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v40);
							(((v201 as u64)) as *mut u8).write_unaligned(v207);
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

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa1fa8ab77d0f367(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(32u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = id1307e134af6abe9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = id1307e134af6abe9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i05708d47c8c93174(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa2d110403200791(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64_o(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32_o(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 1]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16_o(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8_o(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 1])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<1, 2>(cat_w(v57, R([vdupq_n_u32(0); 1]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 1]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = i8f68c49ab200d871(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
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

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa6a6c915a1573dd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i67c9bf19913f241f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 15] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words1(a7)[first(&v43) & 15] as u32);
					v45 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaadeb0b4a9a29a4c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `scan_marked`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabc3db56f72eada0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabead357c8e216a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words1(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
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
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let i = words1(v57); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((v66 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
						continue 'l14;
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

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac0b2524bdcf3f79(cx: Cx) {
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
	i0bf6e7f06e290ff6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac360c74297cda5a(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ldg_u32_o((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i6f86c6bd36572194(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `phase_ranges`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac4b3ae6ac56781f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v14: i64;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: i64;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v135: u32;
	v3 = k;
	v14 = 0i64;
	v20 = fla((cx.fp as u64).wrapping_add(3584), 280);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 280), l64(a2), &v3, 280);
	(v23, v24, v25, v26) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v38 = add64(v20, splat64(12u64 as u64));
				v40 = mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v41 = add64(v38, v40);
				v42 = lda_u32(v41, v23);
				v44 = cge_r(v24, v42);
				v45 = and_r(v23, v44);
				v46 = any(&v45);
				if v46 {
					v49 = lda_u32(v41, v45);
					v52 = lda_u32(add64(add64(v20, splat64(24u64 as u64)), v40), v45);
					v55 = bsl_r(v45, add_r(v26, mul_r(v49, v52)), v26);
					v56 = lda_u32(v41, v45);
					v58 = bsl_r(v45, sub_r(v24, v56), v24);
					v60 = bsl_r(v45, add_r(v25, splat(1u32 as u32)), v25);
					(v23, v24, v25, v26) = (v45, v58, v60, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v29 = add64(v20, splat64(24u64 as u64));
		v31 = mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v32 = add64(v29, v31);
		v33 = lda_u32(v32, v3);
		v35 = add_r(v26, mul_r(v24, v33));
		v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v63, v64, v65, v66, v67, v68) = (v3, 0u32, splat64((9223372036854775807i64 as i64) as u64), splat64(v14 as u64), splat64(v36 as u64), splat64(v14 as u64));
		'l7: loop {
			'b12: {
				v69 = any(&v63);
				if v69 {
					v96 = lda_u32(v32, v63);
					v98 = clt_r(splat(v64 as u32), v96);
					v99 = and_r(v63, v98);
					v100 = any(&v99);
					if v100 {
						v103 = lda_u64(a1, v99);
						v104 = add64(a1, splat64(16u64 as u64));
						v105 = lda_u32(v104, v99);
						v107 = mul_r(splat(16u32 as u32), add_r(v35, splat(v64 as u32)));
						v111 = lda_u64(add64(v103, cat_w(add_r(v105, v107), R([vdupq_n_u32(0); 1]))), v99);
						v112 = lda_u64(a1, v99);
						v113 = lda_u32(v104, v99);
						v118 = lda_u64(add64(v112, cat_w(add_r(add_r(v113, v107), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
						v120 = lt64s(v111, v65);
						v121 = and_r(v99, v120);
						v122 = bic_r(v99, v120);
						v124 = bsl_w(v122, v65, bsl_w(v121, v111, v66));
						v125 = bsl_w(v99, v124, v65);
						v127 = lt64s(v67, v118);
						v128 = and_r(v99, v127);
						v129 = bic_r(v99, v127);
						v131 = bsl_w(v129, v67, bsl_w(v128, v118, v68));
						v132 = bsl_w(v99, v131, v67);
						if v100 {
							v135 = v64.wrapping_add(1u32);
							(v63, v64, v65, v66, v67, v68) = (v99, v135, v125, v124, v132, v131);
							continue 'l7;
						} else {
							(v71, v72) = (v125, v132);
							break 'b12;
						}
					} else {
						(v71, v72) = (v65, v67);
						break 'b12;
					}
				} else {
					(v71, v72) = (v65, v67);
					break 'b12;
				}
			}
			v74 = lda_u32_o(add64(v20, v31), v3);
			v75 = add_r(v74, splat(120u32 as u32));
			v78 = cat_w(and_r(v75, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v81 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v75), 1);
			v85 = lo::<1, 2>(add64(v78, mul64(sx64(v81), splat64((8i64 as i64) as u64))));
			v87 = add_r(v85, mul_r(splat(16u32 as u32), v24));
			stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v87, 1, v3, v71);
			v91 = add_r(v87, splat(8u32 as u32));
			stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v91, 1, v3, v72);
			return ;
		}
	}
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac98bf7cf2e71b32(cx: Cx) {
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
	i4262d2b56bb0d561(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_resid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacd59c0c784ffb9a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	v1 = k;
	v10 = a1;
	v11 = sar64(a1, ((63i64 as i64) as u32) % 64);
	v12 = fla((cx.fp as u64).wrapping_add(6144), 16);
	v13 = add64(v12, splat64(0u64 as u64));
	stj_u64(v1, v10, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v15 = add64(v12, splat64(8u64 as u64));
	stj_u64(v1, v11, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v17 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v20 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v22 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v23 = fla((cx.fp as u64).wrapping_add(2560), 16);
	i42681960fc6d89f8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a2, a3);
	v25 = fla((cx.fp as u64).wrapping_add(6656), 16);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(2560).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v30 = ld_u64(((cx.fp as u64).wrapping_add(2560).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v31 = fla((cx.fp as u64).wrapping_add(3072), 16);
	v32 = add64(v20, v28);
	stj_u64(v1, v32, |j| (((cx.fp as u64).wrapping_add(3072)).wrapping_add(j as u64 * 16)) as *mut u8);
	v34 = fla((cx.fp as u64).wrapping_add(3080), 16);
	v35 = v22;
	v37 = add64(v35, v30);
	v39 = lt64(v32, v20);
	v40 = bic_r(v1, v39);
	stj_u64(v1, add64(v37, cat_w(bsl_r(v40, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64).wrapping_add(3080)).wrapping_add(j as u64 * 16)) as *mut u8);
	v46 = a0;
	v47 = sar64(a0, ((63i64 as i64) as u32) % 64);
	stj_u64(v1, v46, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v1, v47, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v50 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v52 = fla((cx.fp as u64).wrapping_add(3584), 16);
	ic8de657460d8fa9f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, v50, v31);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v55 = fla((cx.fp as u64).wrapping_add(4608), 16);
	cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `own_print`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad06bb3e57df5bc1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = ib8c5f1d89bcc5b0e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad0dab06973d6a84(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u64;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64).wrapping_add(1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64).wrapping_add(1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64).wrapping_add(1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); let b = bits(&v42); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v61 = and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32));
			if v58 {
				(v42, v43, v44, v45) = (v57, v61, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad4ed681a4deee66(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, 0u32, splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(320u64 as u64)), v21);
						v36 = bsl_r(v21, v35, v23);
						v38 = clt_r(splat(v22 as u32), v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v49 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64)) as u64)), v39);
							v50 = bsl_r(v39, v49, v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, splat(v22 as u32), v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v60 = v22.wrapping_add(1u32);
								(v21, v22, v23, v24, v25, v26) = (v56, v60, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae0a59909fd22d77(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v145: u32;
	let mut v128: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v151: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				v109 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v109.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v115 = v70.wrapping_add(8u64);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v54, v119);
						v122 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v125 = v120.wrapping_add(((((v122 as u32)) as u64)));
						if v106 {
							v145 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v145)) {
								v128 = 0u32;
								'l17: loop {
									v131 = (344u32.wrapping_add(4u32.wrapping_mul(v128)) as u64);
									v132 = v117.wrapping_add(v131);
									v134 = (((v125.wrapping_add(v131) as u64)) as *const u32).read_unaligned();
									(((v132 as u64)) as *mut u32).write_unaligned(v134);
									if v106 {
										v151 = v128.wrapping_add(1u32);
										if v106 {
											if ((v151 < v145)) {
												v128 = v151;
												continue 'l17;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v137 = (((v115 as u64)) as *const u32).read_unaligned();
					v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v138, v142);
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

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae34d6688367e4d3(cx: Cx) {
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
	ibd41cca190c50601(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5b9bdb2c3ebdca(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: bool;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v23: bool;
	let mut v40: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v35: u64;
	let mut v45: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v46: bool;
	let mut v59: u64;
	let mut v64: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	'b3: {
		v4 = k;
		v8 = 0u32;
		v14 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v16 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v14 {
			v25 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v23 = (v16 < 32u32);
				if v23 {
					v40 = v16;
					break 'b6;
				} else {
					v40 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v40)) {
				(v27, v28, v29) = (1u32, 0u64, v8);
				'l9: loop {
					'b12: {
						v30 = (v18 as u64);
						v31 = (v27 as u64);
						v35 = v30.wrapping_mul(v31).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v35 >= v20)) {
							v45 = v28;
							break 'b12;
						} else {
							'b17: {
								v51 = v20.wrapping_sub(v35).wrapping_sub(1u64).wrapping_mul(64u64);
								v53 = v51.checked_div(((v16 as u64))).unwrap_or(0);
								v54 = 1u64.wrapping_shl(v31 as u32);
								if ((v54 < v53)) {
									v59 = v54;
									break 'b17;
								} else {
									v59 = v53;
									break 'b17;
								}
							}
							if ((v59 > v28)) {
								v45 = v59;
								break 'b12;
							} else {
								v45 = v28;
								break 'b12;
							}
						}
					}
					v46 = any(&v4);
					if v46 {
						v64 = v27.wrapping_add(1u32);
						if v46 {
							'b24: {
								if v23 {
									v69 = if any(&v4) { v16 } else { v29 };
									v73 = v69;
									break 'b24;
								} else {
									v71 = if any(&v4) { 32u32 } else { v29 };
									v73 = v71;
									break 'b24;
								}
							}
							if ((v64 < v73)) {
								(v27, v28, v29) = (v64, v45, v73);
								continue 'l9;
							} else {
								v25 = v45;
								break 'b3;
							}
						} else {
							v25 = v45;
							break 'b3;
						}
					} else {
						v25 = v45;
						break 'b3;
					}
				}
			} else {
				v25 = 0u64;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae8d18c93660ec29(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = ide2c5c7c0da32f00(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = ia06ad7713554e8af(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaea62c6480a4d0e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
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
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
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
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(4u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v51, v113);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v51, ((v116 as u32)));
					ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v121, v125);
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

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaec3cbabaf239c6e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: i64;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v40: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v140: u64;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<1>;
	v4 = k;
	v9 = false;
	v10 = 0i64;
	v11 = R([vdupq_n_u32(0); 1]);
	v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v20 = ic848c2d8a952a749(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v4, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v4, v20, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v10 as u64), splat64(v10 as u64), v11, splat64(v10 as u64), splat(if v9 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v22);
			if v35 {
				v44 = cne_r(v23, splat(4294967295u32 as u32));
				v45 = and_r(v22, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = i4899eb338915b052(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v50 = bsl_w(v45, v49, v24);
						v51 = idf9def41598378d2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v52 = bsl_w(v45, v51, v25);
						v53 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
						v54 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, splat64(a0 as u64), splat(v19 as u32), v23);
						v55 = fla((cx.fp as u64).wrapping_add(16640), 80);
						i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, splat64(a0 as u64), v54);
						v57 = fla((cx.fp as u64).wrapping_add(28672), 80);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v45, 80);
						v59 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, v55, v23, splat(4u32 as u32));
						v60 = bsl_w(v45, v59, v27);
						v62 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
						v64 = bsl_w(v45, splat64(((v62 as i64)) as u64), v28);
						v66 = eq64(v60, v64);
						v67 = and_r(v45, v66);
						v68 = bic_r(v45, v67);
						v69 = bic_r(v68, v29);
						v70 = any(&v69);
						if v70 {
							v73 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, splat64(a0 as u64), splat(v19 as u32), v23);
							i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, splat64(a0 as u64), v73);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v69, 80);
							v76 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, v55, v23, splat(5u32 as u32));
							v77 = bsl_w(v69, v76, v30);
							v78 = i626bf2743d69b1d8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a0, a2, a3, v50, v52);
							v79 = i92b5393ab702a485(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a1, v77, v78);
							v81 = ceq_r(v79, splat(4294967295u32 as u32));
							v82 = and_r(v69, v81);
							v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v31);
							v84 = orr_r(v29, v82);
							v85 = bic_r(v69, v67);
							v86 = bic_r(v85, v84);
							v87 = any(&v86);
							if v87 {
								v99 = i6633fcc70407392a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v86, a0, a2, a3, v50, v52, 0u32);
								v101 = ceq_r(v99, splat(4294967295u32 as u32));
								v102 = and_r(v86, v101);
								v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v83);
								v104 = orr_r(v84, v102);
								v105 = bic_r(v86, v67);
								v106 = bic_r(v105, v104);
								v107 = any(&v106);
								if v107 {
									v110 = cat_w(v99, R([vdupq_n_u32(0); 1]));
									v111 = fla((cx.fp as u64).wrapping_add(9472), 4);
									v140 = (cx.fp as u64).wrapping_add(9472);
									v112 = i3200fcee21216a7c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v106, a0, a2, v110, v140);
									v114 = cne_r(v112, splat(1u32 as u32));
									v115 = and_r(v106, v114);
									v116 = bsl_r(v115, splat(if false { u32::MAX } else { 0 }), v103);
									v117 = orr_r(v104, v115);
									v118 = bic_r(v106, v67);
									v119 = bic_r(v118, v117);
									v120 = v32;
									v121 = and_r(v119, v120);
									v122 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v125 = and_r(v32, ne64(v33, v122));
									v126 = and_r(v119, v125);
									v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v116);
									v128 = orr_r(v117, v126);
									v129 = bic_r(v119, v67);
									v130 = bic_r(v129, v128);
									v131 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v34);
									v132 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v32);
									v133 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v134 = bsl_w(v130, v133, v33);
									(v90, v91, v92, v93, v94, v95) = (v128, v77, v127, v132, v134, v131);
									break 'b11;
								} else {
									(v90, v91, v92, v93, v94, v95) = (v104, v77, v103, v32, v33, v34);
									break 'b11;
								}
							} else {
								(v90, v91, v92, v93, v94, v95) = (v84, v77, v83, v32, v33, v34);
								break 'b11;
							}
						} else {
							(v90, v91, v92, v93, v94, v95) = (v29, v30, v31, v32, v33, v34);
							break 'b11;
						}
					}
					v96 = bic_r(v45, v90);
					v97 = any(&v96);
					if v97 {
						v137 = ib832f669b2d377e8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, a3, v53, v50, v52);
						(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v96, v137, v50, v52, v53, v60, v64, v90, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v37, v38, v39) = (v90, v95, v92);
						break 'b6;
					}
				} else {
					(v37, v38, v39) = (v29, v34, v31);
					break 'b6;
				}
			} else {
				(v37, v38, v39) = (v29, v34, v31);
				break 'b6;
			}
		}
		v40 = bic_r(v4, v37);
		return bsl_r(v40, v38, v39);
	}
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef2f9e7b7d3d837(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `cands_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf9651e92bd81feb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v37: bool;
	let mut v40: bool;
	let mut v19: u32;
	let mut v20: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v35: bool;
	let mut v44: bool;
	let mut v57: bool;
	let mut v55: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = if969266e142d9e14(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v12);
		v16 = if969266e142d9e14(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v14);
		v17 = (v14 != 4294967295u32);
		if v17 {
			v37 = (v14 != v12);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v17;
			break 'b3;
		}
	}
	'b7: {
		if v40 {
			(v19, v20) = (v14, 0u32);
			'l6: loop {
				v21 = (cx.fp as u64).wrapping_add(7168);
				v22 = (cx.fp as u64).wrapping_add(9728);
				ie730fe2d3e71e2a2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
				v24 = (cx.fp as u64).wrapping_add(22016);
				core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
				core::ptr::copy((v22 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
				v28 = (((v22.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v29 = i4a00b41e6cf76f88(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v21);
				v30 = v20.wrapping_add(v29);
				v31 = any(&v0);
				if v31 {
					'b15: {
						v44 = (v28 != 4294967295u32);
						if v44 {
							v47 = (v28 != v12);
							v50 = v47;
							break 'b15;
						} else {
							v50 = v44;
							break 'b15;
						}
					}
					if v50 {
						(v19, v20) = (v28, v30);
						continue 'l6;
					} else {
						(v33, v34) = (v28, v30);
						break 'b7;
					}
				} else {
					(v33, v34) = (v28, v30);
					break 'b7;
				}
			}
		} else {
			(v33, v34) = (v14, 0u32);
			break 'b7;
		}
	}
	'b14: {
		v35 = (v12 == 4294967295u32);
		if v35 {
			v57 = v35;
			break 'b14;
		} else {
			v55 = (v33 != v12);
			v57 = v55;
			break 'b14;
		}
	}
	'b22: {
		if v57 {
			if ((v15 > v16)) {
				v64 = v15;
				break 'b22;
			} else {
				v64 = v16;
				break 'b22;
			}
		} else {
			v62 = v16.wrapping_sub(v15).wrapping_add(v34);
			v64 = v62;
			break 'b22;
		}
	}
	v65 = (cx.fp as u64).wrapping_add(12288);
	(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v12);
	(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v14);
	(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v15);
	(((v65.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v16);
	(((v65.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v65.wrapping_add(20u64) as u64)) as *mut u8).write_unaligned((v57 as u8));
	return ;
}

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafa425973ba79837(cx: Cx) {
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
	i7b8cac666b38ebe2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafabef0d1082f63a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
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
								v119 = (words1(v118)[first(&v58) & 15] != 0);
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
								v138 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v138, v141);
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
						v153 = (words1(v152)[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v84, a3, v153);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafc2d6a86bbe8b2c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i3e29d511fdd7485a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `xctx`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafe1a117a0108d55(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u64;
	v2 = k;
	v22 = (((a0 as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a1.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a1 as u64)) as *const u32).read_unaligned();
	v33 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v34 = v28.wrapping_sub(1u32);
	v35 = v33.wrapping_add(112u32);
	v38 = (((v35 & ((!7u32)))) as i64);
	v41 = (((a2.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
	v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v46 = (cx.fp as u64).wrapping_add(18688);
	v47 = v46.wrapping_add(40u64);
	v48 = a1.wrapping_add(232u64);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 240);
	v50 = (cx.fp as u64).wrapping_add(27648);
	v51 = v50.wrapping_add(40u64);
	core::ptr::copy((v47 as u64) as *const u8, (v51 as u64) as *mut u8, 240);
	(((v50.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v50.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v50.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v50.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v50.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v34);
	(((v50.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v30);
	(((v50.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v31);
	(((v50.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v45);
	return ;
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafe25a05c1adb01b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: i32) {
	let mut v18: R<1>;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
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
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v121: bool;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v189: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v155: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v170: R<2>;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v322: u64;
	let mut v324: R<1>;
	let mut v177: u32;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v237: u8;
	let mut v239: bool;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: u64;
	let mut v341: R<1>;
	let mut v251: R<1>;
	let mut v258: R<1>;
	let mut v256: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v264: R<1>;
	let mut v267: u64;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v278: R<1>;
	let mut v281: u64;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v289: R<1>;
	let mut v292: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v300: R<1>;
	let mut v303: u64;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v311: R<1>;
	let mut v314: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 1]);
	v24 = 0u32;
	v40 = ic131df615411ea60(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<1, 2>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v50); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = i7f0ee2ef54f0ba29(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, a0, sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b14: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 1]));
				stg_u32_o((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))) as *mut u8, v107, 1, v18, v100);
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v115 {
						if ((0u32 < v118)) {
							(v123, v124, v125, v126) = (0u32, splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
							'l19: loop {
								'b27: {
									v131 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v123)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v131 == 0u64)) {
										(v139, v140, v141) = (v124, v125, v126);
										break 'b27;
									} else {
										if v115 {
											v145 = (v131 as u64);
											v146 = a0.wrapping_add(v145);
											v147 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v114, a0, a1, v123);
											v155 = bsl_r(v114, and_r((lo::<1, 2>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v124);
											v158 = add64(splat64(v146 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v160 = { let a = at(0u64.wrapping_add((v146 as u64)), v155, 4); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v114); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v161 = bsl_r(v114, v160, v125);
											v162 = (v145 as u64);
											v170 = bsl_w(v114, splat64(v162.wrapping_add(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64) as u64), v126);
											sta_u32(add64(splat64(a0 as u64), add64(v170, v108)), v114, v161);
											(v139, v140, v141) = (v155, v161, v170);
											break 'b27;
										} else {
											(v139, v140, v141) = (v124, v125, v126);
											break 'b27;
										}
									}
								}
								if v115 {
									v177 = v123.wrapping_add(1u32);
									if v115 {
										if ((v177 < v118)) {
											(v123, v124, v125, v126) = (v177, v139, v140, v141);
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
			v121 = any(&v18);
			if v121 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v121 {
							if ((0u32 < v189)) {
								(v225, v226, v227, v228, v229, v230, v231) = (0u32, splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
								'l36: loop {
									'b44: {
										v232 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1, v225);
										v233 = v232;
										v237 = (((a0.wrapping_add(((376u32.wrapping_add(v225) as u64))) as u64)) as *const u8).read_unaligned();
										v239 = (((v237 as u32)) == 1u32);
										v240 = v233;
										v242 = eor_r(v240, splat64(9223372036854775808u64 as u64));
										if v239 {
											v251 = bsl_r(v18, (lo::<1, 2>(v242)), v226);
											v258 = v251;
											break 'b44;
										} else {
											v256 = bsl_r(v18, eor_r(((lo::<1, 2>(v240))), splat(2147483648u32 as u32)), v226);
											v258 = v256;
											break 'b44;
										}
									}
									'b47: {
										if v239 {
											v262 = bsl_r(v18, (lo::<1, 2>(shr64(v242, (32u64 as u32) % 64))), v227);
											v266 = v262;
											break 'b47;
										} else {
											v264 = bsl_r(v18, splat(0u32 as u32), v227);
											v266 = v264;
											break 'b47;
										}
									}
									'b50: {
										v267 = a0.wrapping_add(776u64);
										v270 = v267.wrapping_add(((16u32.wrapping_mul(v225) as u64)));
										v271 = { let a = [(v270 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v272 = bsl_r(v18, v271, v228);
										v274 = clt_r(v258, v272);
										v275 = and_r(v18, v274);
										v276 = any(&v275);
										if v276 {
											{ let b = bits(&v275); let xs = words1(v258); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v281 = v270.wrapping_add(4u64);
										v282 = { let a = [(v281 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v283 = bsl_r(v18, v282, v229);
										v285 = cgt_r(v258, v283);
										v286 = and_r(v18, v285);
										v287 = any(&v286);
										if v287 {
											{ let b = bits(&v286); let xs = words1(v258); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v292 = v270.wrapping_add(8u64);
										v293 = { let a = [(v292 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v294 = bsl_r(v18, v293, v230);
										v296 = clt_r(v266, v294);
										v297 = and_r(v18, v296);
										v298 = any(&v297);
										if v298 {
											{ let b = bits(&v297); let xs = words1(v266); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v292 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v303 = v270.wrapping_add(12u64);
										v304 = { let a = [(v303 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v305 = bsl_r(v18, v304, v231);
										v307 = cgt_r(v266, v305);
										v308 = and_r(v18, v307);
										v309 = any(&v308);
										if v309 {
											{ let b = bits(&v308); let xs = words1(v266); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v303 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v121 {
										v314 = v225.wrapping_add(1u32);
										if v121 {
											if ((v314 < v189)) {
												(v225, v226, v227, v228, v229, v230, v231) = (v314, v258, v266, v272, v283, v294, v305);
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
					v193 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v195 = a0.wrapping_add(((v193 as u64)));
					v198 = add64(splat64(v195 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v200 = { let a = at(0u64.wrapping_add((v195 as u64)), v100, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v203 = v200;
					v204 = ceq_r(v203, splat((0i64 as i32) as u32));
					v207 = and_r(v204, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v208 = bic_r(v18, v207);
					v209 = bsl_r(v208, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v210 = cne_r(v203, splat((0i64 as i32) as u32));
					v214 = and_r(v210, ceq_r(add_r(v203, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v215 = bic_r(v18, v214);
					v219 = sub_r(v209, bsl_r(v215, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v221 = cne_r(v219, splat((0i64 as i32) as u32));
					v222 = and_r(v18, v221);
					v223 = any(&v222);
					if v223 {
						v322 = a0.wrapping_add(644u64);
						{ let a = [(v322 as u64); 16]; let xs = words1(v219); let ys = [0; 16]; let b = bits(&v222); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v328 = mul64(v40, splat64(((a2 as u64)) as u64));
				v329 = a0.wrapping_add(636u64);
				v330 = lo::<1, 2>(v328);
				v331 = { let a = [(v329 as u64); 16]; let xs = words1(v330); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v334 = clt_r(add_r(v331, v330), v331);
				v335 = bic_r(v18, v334);
				v336 = bsl_r(v335, splat(0u32 as u32), splat(1u32 as u32));
				v337 = a0.wrapping_add(640u64);
				{ let a = [(v337 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v328, (32u64 as u32) % 64))), v336)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaff6093eb8febcd8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 15] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64_o(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32_o(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		id0ef0b3a50f54506(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib06cf28b70f8e9a5(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(j as u64 * 24)) as *mut u8);
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ldg_u32_o(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(j as u64 * 24)) as *mut u8);
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(j as u64 * 24)) as *mut u8);
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(j as u64 * 24)) as *mut u8);
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07f444418e51258(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

