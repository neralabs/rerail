//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i112152b25fc8716c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v196: R<1>;
	let mut v173: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 1])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = ic8a08abc31cbe018(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 1])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = i8b74bbbb7044bfe0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words1(v191)[first(&v124)] as u32);
									i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i76114c349b010983(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i113f0e83576231b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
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
					v41 = id2b718edab3bc673(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i8521471d8f9d5012(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i68ac4cb8b75e23f4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11564c02fe6f01e1(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v9 = (l64(a0)[first(&v3)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v16 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
				v18 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words1(splat(a1 as u32)); let ys = [0; 8]; let b = bits(&v3); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v19 = add_r(v18, splat(a1 as u32));
				v21 = cgt_r(v19, v16);
				v22 = and_r(v3, v21);
				v23 = any(&v22);
				if v23 {
					v29 = add64(a0, splat64(340u64 as u64));
					v31 = cgt_r(v18, v16);
					v32 = bic_r(v22, v31);
					{ let a = l64(v29); let xs = words1(sub_r(v19, bsl_r(v32, v16, v18))); let ys = [0; 8]; let b = bits(&v22); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					(v38, v39) = (v22, 4294967295u32);
					break 'b6;
				} else {
					(v38, v39) = (v6, v7);
					break 'b6;
				}
			}
			v40 = bic_r(v3, v38);
			v41 = bsl_r(v40, v18, splat(v39 as u32));
			v27 = v41;
			break 'b5;
		} else {
			v25 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `src_written`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i116016eac934e015(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `wave_head_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i118319c32072f90e(cx: Cx) {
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
	i3f2007b8cf7a9b1f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_gate`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1199f66b3530a88e(cx: Cx) {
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
	i2c3309f2cd8ca941(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_segments`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11e0ff4e81cd34ee(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v45: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v89: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v116: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v150: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v16 = (l64(a0)[first(&v1)] as u64);
	v18 = eq64(a0, splat64(v16 as u64));
	v19 = bic_r(v1, v18);
	v20 = (l64(a1)[first(&v1)] as u64);
	v22 = eq64(a1, splat64(v20 as u64));
	v23 = bic_r(v1, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		'b5: {
			v27 = lda_u64(a1, v1);
			v29 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
			v31 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
			v33 = lda_u32(add64(v27, splat64(16u64 as u64)), v1);
			v35 = cne_r(v33, splat(0u32 as u32));
			v36 = bic_r(v1, v35);
			v37 = bsl_r(v36, v29, v31);
			v38 = cgt_r(a2, splat(0u32 as u32));
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v45 = lda_u64(a1, v40);
				v51 = lda_u32(add64(v45, cat_w(add_r(v37, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v40);
				v52 = lda_u64(a1, v40);
				v57 = lda_u32(add64(v52, cat_w(add_r(v37, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v40);
				v58 = idee59ce713a5c5ff(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v40, a0, v51, v57);
				v60 = bsl_r(v40, ceq_r(v58, splat((0i64 as i32) as u32)), v38);
				v63 = v60;
				break 'b5;
			} else {
				v63 = v38;
				break 'b5;
			}
		}
		'b8: {
			v64 = v63;
			v65 = and_r(v1, v64);
			v66 = any(&v65);
			if v66 {
				v68 = lda_u64(a1, v65);
				v70 = lda_u32(add64(a1, splat64(24u64 as u64)), v65);
				sta_u32(add64(v68, cat_w(add_r(v70, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v65, splat((0i64 as i32) as u32));
				v78 = v65;
				break 'b8;
			} else {
				v78 = v5;
				break 'b8;
			}
		}
		v79 = bic_r(v1, v78);
		v80 = any(&v79);
		if v80 {
			(v84, v85, v86) = (v79, a2, splat((0i64 as i32) as u32));
			'l11: loop {
				'b16: {
					v87 = any(&v84);
					if v87 {
						'b19: {
							v98 = lda_u32(add64(a0, splat64(204u64 as u64)), v84);
							v99 = clt_r(v85, v98);
							v100 = v99;
							v101 = and_r(v84, v100);
							v102 = any(&v101);
							if v102 {
								'b22: {
									v105 = ceq_r(v85, a2);
									v106 = v105;
									v107 = bic_r(v101, v106);
									v108 = any(&v107);
									if v108 {
										v116 = lda_u64(a1, v107);
										v121 = lda_u32(add64(v116, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v85)), R([vdupq_n_u32(0); 1]))), v107);
										v122 = lda_u64(a1, v107);
										v127 = lda_u32(add64(v122, cat_w(add_r(v37, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v107);
										v128 = idee59ce713a5c5ff(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v107, a0, v121, v127);
										v130 = bsl_r(v107, ceq_r(v128, splat((0i64 as i32) as u32)), v105);
										v133 = v130;
										break 'b22;
									} else {
										v133 = v105;
										break 'b22;
									}
								}
								v134 = bsl_r(v101, v133, v99);
								v111 = v134;
								break 'b19;
							} else {
								v111 = v99;
								break 'b19;
							}
						}
						v112 = v111;
						v113 = and_r(v84, v112);
						v114 = any(&v113);
						if v114 {
							v136 = lda_u64(a1, v113);
							v141 = lda_u32(add64(v136, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v85)), R([vdupq_n_u32(0); 1]))), v113);
							v142 = i718edb50be4e75d4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v113, a0, v141);
							v144 = bsl_r(v113, add_r(v86, v142), v86);
							v145 = bic_r(v113, v78);
							v146 = any(&v145);
							if v146 {
								v150 = bsl_r(v145, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86) = (v145, v150, v144);
								continue 'l11;
							} else {
								v89 = v144;
								break 'b16;
							}
						} else {
							v89 = v86;
							break 'b16;
						}
					} else {
						v89 = v86;
						break 'b16;
					}
				}
				'b25: {
					v90 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v89.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
					v91 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v89.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
					v93 = orr_r(v90, v91);
					v94 = and_r(v79, v93);
					v95 = any(&v94);
					if v95 {
						v153 = lda_u64(a1, v94);
						{ let a = l64(add64(v153, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v94); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v158 = lda_u64(a1, v79);
				v160 = lda_u32(add64(a1, splat64(24u64 as u64)), v79);
				v164 = add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
				v165 = v90;
				v166 = bic_r(v79, v165);
				v167 = v91;
				v168 = bic_r(v166, v167);
				sta_u32(v164, v79, bsl_r(v166, bsl_r(v168, v89, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
				return ;
			}
		} else {
			return ;
		}
	} else {
		i56aafd738178c790(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2);
		return ;
	}
}

/// `i128_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11f0a35fbba01111(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v4 = add64(a1, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a1, v15);
	v17 = lda_u64(a0, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v4, v23);
	v31 = lda_u64(v6, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpyb((cx.fp as u64 + 4096), (cx.fp as u64 + 3328), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpyb((cx.fp as u64 + 1024), (cx.fp as u64 + 4096), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 1024), &v0, 16);
	return ;
}

/// `merge_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1212166770948c7e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i359c43ad6de1e23e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3dbf7a6622f6b0cd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_given`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12615921e1cbea56(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u64;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v100: u32;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = add_r(a2, splat(4u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v4, v36), 1);
		v40 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v29, v39);
		v41 = ceq_r(v40, splat(4294967295u32 as u32));
		v42 = v41;
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			v47 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v54 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v61 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v54).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v63 = bsl_r(v43, cne_r(splat(v61 as u32), v40), v41);
			v66 = v63;
			break 'b3;
		} else {
			v66 = v41;
			break 'b3;
		}
	}
	'b6: {
		v67 = v66;
		v68 = bic_r(v4, v67);
		v69 = any(&v68);
		if v69 {
			v71 = a0.wrapping_add(208u64);
			v73 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v80 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = i3e2d7f1c22205a60(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, v71, v80);
			v83 = bsl_r(v68, splat(if ((!v81)) { u32::MAX } else { 0 }), v66);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v66;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v95 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32))));
			v98 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v89, v95), 1);
			v100 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v100.wrapping_mul(v35).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v109 = ceq_r(v98, splat(4294967295u32 as u32));
			v110 = and_r(v89, v109);
			v111 = orr_r(v88, v110);
			v112 = bic_r(v89, v111);
			v113 = any(&v112);
			if v113 {
				(v120, v121, v122, v123, v124, v125, v126) = (v112, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v111, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v127 = any(&v120);
						if v127 {
							v134 = add_r(a2, splat(8u32 as u32));
							v137 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v120, v134), 1);
							v138 = bsl_r(v120, v137, v122);
							v140 = clt_r(v121, v138);
							v141 = and_r(v120, v140);
							v142 = any(&v141);
							if v142 {
								'b20: {
									v149 = bsl_r(v141, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v121)))), v123);
									v152 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v141, v149), 1);
									v153 = ceq_r(v152, splat(3u32 as u32));
									v154 = v153;
									v155 = and_r(v141, v154);
									v156 = any(&v155);
									if v156 {
										v159 = i285a65e621e43ac0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, v107, v121);
										v160 = add_r(v149, splat(4u32 as u32));
										v163 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v155, v160), 1);
										v166 = i285a65e621e43ac0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, v107, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v168 = bsl_r(v155, ne64(v159, v166), v153);
										v171 = v168;
										break 'b20;
									} else {
										v171 = v153;
										break 'b20;
									}
								}
								'b25: {
									v172 = v171;
									v173 = and_r(v141, v172);
									v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v124);
									v175 = orr_r(v125, v173);
									v176 = bic_r(v141, v175);
									v177 = any(&v176);
									if v177 {
										'b26: {
											v179 = ceq_r(v152, splat(4u32 as u32));
											v181 = orr_r(v179, ceq_r(v152, splat(5u32 as u32)));
											v182 = v181;
											v183 = and_r(v176, v182);
											v184 = any(&v183);
											if v184 {
												v193 = i285a65e621e43ac0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v183, a0, v29, v40, v98, v107, v121);
												v194 = add_r(v149, splat(8u32 as u32));
												v197 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v194), 1);
												v198 = cat_w(v197, R([vdupq_n_u32(0); 1]));
												v199 = add_r(v149, splat(12u32 as u32));
												v202 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v199), 1);
												v207 = bsl_w(v183, orr_r(v198, shl64(cat_w(v202, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v126);
												v209 = bsl_r(v183, ne64(v193, v207), v181);
												(v212, v213) = (v209, v207);
												break 'b26;
											} else {
												(v212, v213) = (v181, v126);
												break 'b26;
											}
										}
										v214 = v212;
										v215 = and_r(v176, v214);
										v216 = bsl_r(v215, splat(if false { u32::MAX } else { 0 }), v174);
										v217 = orr_r(v175, v215);
										(v187, v188, v189) = (v217, v216, v213);
										break 'b25;
									} else {
										(v187, v188, v189) = (v175, v174, v126);
										break 'b25;
									}
								}
								v190 = bic_r(v141, v187);
								v191 = any(&v190);
								if v191 {
									v220 = bsl_r(v190, add_r(v121, splat(1u32 as u32)), v121);
									(v120, v121, v122, v123, v124, v125, v126) = (v190, v220, v138, v149, v188, v187, v189);
									continue 'l12;
								} else {
									(v129, v130) = (v187, v188);
									break 'b17;
								}
							} else {
								(v129, v130) = (v125, v124);
								break 'b17;
							}
						} else {
							(v129, v130) = (v125, v124);
							break 'b17;
						}
					}
					v131 = bic_r(v112, v129);
					v132 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v130);
					v116 = v132;
					break 'b11;
				}
			} else {
				v116 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v116 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v116;
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i127d417f247bd70b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v4, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v4, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v4, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v4, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v4, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, splat(v64 as u32));
			v66 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v67 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v68 = add64(v66, splat64(12u64 as u64));
			v69 = lda_u32(v68, v4);
			v71 = cge_r(v69, v67);
			v72 = and_r(v4, v71);
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(16u32 as u32), v69);
				sta_u32(v68, v73, v76);
				v78 = add64(v66, splat64(16u64 as u64));
				v79 = lda_u32(v78, v73);
				sta_u32(v78, v73, eor_r(v79, splat(1u32 as u32)));
				v83 = bsl_r(v73, clt_r(v76, v67), splat(if false { u32::MAX } else { 0 }));
				v31 = v83;
				break 'b5;
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = ifde8ae5dc11fdebe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i128b01f83fbc4a87(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v9: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v43: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	'b3: {
		v9 = k;
		v28 = fla(cx.fp as u64 + 7168, 104);
		{ let i = words1(iota(0)); stj_u64(v9, a0, |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 10496, 216);
		v31 = fla(cx.fp as u64 + 17408, 216);
		v32 = (l64(a1)[first(&v9)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
			v39 = fla(cx.fp as u64 + 44544, 216);
			cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 44544), &v9, 216);
			break 'b3;
		} else {
			i694b21298f970716(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, v32);
			v43 = (cx.fp as u64 + 44544);
			cpy(at((cx.fp as u64 + 17408), iota(0), 216), [(v43 as u64); 8], &v9, 216);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 10496), (cx.fp as u64 + 17408), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(204u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	v50 = fla(cx.fp as u64 + 10504, 216);
	v51 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla(cx.fp as u64 + 7176, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla(cx.fp as u64 + 7180, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla(cx.fp as u64 + 7184, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla(cx.fp as u64 + 7188, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla(cx.fp as u64 + 7192, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla(cx.fp as u64 + 7196, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64 + 7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla(cx.fp as u64 + 7232, 104);
	{ let i = words1(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla(cx.fp as u64 + 7236, 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7240, 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64 + 7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla(cx.fp as u64 + 7244, 104);
	v113 = fla(cx.fp as u64 + 10508, 216);
	v114 = ld_u32(((cx.fp as u64 + 10508)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64 + 7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla(cx.fp as u64 + 7248, 104);
	v117 = ld_u32(((cx.fp as u64 + 10504)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64 + 7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla(cx.fp as u64 + 7252, 104);
	v120 = ld_u32(((cx.fp as u64 + 10496)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64 + 7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla(cx.fp as u64 + 7256, 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla(cx.fp as u64 + 7260, 104);
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 7264, 104);
	v131 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla(cx.fp as u64 + 7268, 104);
	v141 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64 + 7240)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64 + 7236)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla(cx.fp as u64 + 7204, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64 + 7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64 + 7256)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla(cx.fp as u64 + 7208, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64 + 7268)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64 + 7264)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla(cx.fp as u64 + 7212, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64 + 7260)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla(cx.fp as u64 + 7216, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64 + 7244)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla(cx.fp as u64 + 7220, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64 + 7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla(cx.fp as u64 + 7224, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64 + 7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64 + 7248)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla(cx.fp as u64 + 7228, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64 + 7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla(cx.fp as u64 + 7200, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla(cx.fp as u64 + 25600, 104);
	cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 7168), &v9, 104);
	return ;
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i128ddbfe7f00050e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v196: R<2>;
	let mut v200: u64;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v206: R<2>;
	let mut v210: u64;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v221: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v237: R<2>;
	let mut v238: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v250: R<2>;
	let mut v254: u64;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 99840);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla(cx.fp as u64 + 19968, 208);
				v110 = fla(cx.fp as u64 + 26624, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v64, v67, true);
				v112 = fla(cx.fp as u64 + 102400, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 102400), &v97, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v97, 208);
				v115 = fla(cx.fp as u64 + 33280, 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v117);
				v119 = fla(cx.fp as u64 + 20172, 208);
				v120 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v121 = fla(cx.fp as u64 + 35328, 64);
				v123 = splat(if ((v118 == v118)) { u32::MAX } else { 0 });
				v124 = bic_r(v97, v123);
				v125 = any(&v124);
				if v125 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, splat64(v118 as u64), v120);
					v129 = fla(cx.fp as u64 + 86016, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v97, 64);
					break 'b13;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v118, v120);
					v133 = fla(cx.fp as u64 + 86016, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v97, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v97, 64);
				v137 = (((v116 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v137);
				v139 = fla(cx.fp as u64 + 37632, 104);
				v141 = (((v64.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v141);
				v143 = fla(cx.fp as u64 + 82944, 64);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v97, 64);
				v145 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v97);
				v148 = fla(cx.fp as u64 + 40960, 104);
				v150 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
				v151 = bic_r(v97, v150);
				v152 = (l64(v109)[first(&v97)] as u64);
				v154 = eq64(v109, splat64(v152 as u64));
				v155 = bic_r(v97, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, splat64(v142 as u64), v109, v147);
					v160 = fla(cx.fp as u64 + 108544, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v97, 104);
					break 'b16;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v142, v152, v147);
					v164 = fla(cx.fp as u64 + 108544, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v97, 104);
					break 'b16;
				}
			}
			'b21: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v97, 104);
				v168 = fla(cx.fp as u64 + 82944, 208);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 19968), &v97, 208);
				v170 = fla(cx.fp as u64 + 83128, 208);
				v171 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
				v173 = lda_u32(add64(v171, splat64(0u64 as u64)), v97);
				v176 = clt_r(v78, add_r(v173, splat(8u32 as u32)));
				v177 = and_r(v97, v176);
				v178 = any(&v177);
				if v178 {
					'b22: {
						v180 = fla(cx.fp as u64 + 44288, 280);
						v181 = (l64(v109)[first(&v177)] as u64);
						v183 = eq64(v109, splat64(v181 as u64));
						v184 = bic_r(v177, v183);
						v186 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
						v187 = bic_r(v177, v186);
						v188 = orr_r(v184, v187);
						v189 = any(&v188);
						if v189 {
							i12ab63e50316cedf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, v109, splat64(v138 as u64));
							v196 = fla(cx.fp as u64 + 107008, 280);
							cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 107008), &v177, 280);
							break 'b22;
						} else {
							i195c167a44b2b00a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, v181, v138);
							v200 = (cx.fp as u64 + 107008);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), [(v200 as u64); 8], &v177, 280);
							break 'b22;
						}
					}
					i07c8ab4c7aaaa8dd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v177, splat64(v138 as u64), v139, v180, v78);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v192 = fla(cx.fp as u64 + 53248, 216);
				v193 = any(&v155);
				if v193 {
					i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
					v206 = fla(cx.fp as u64 + 98304, 216);
					cpyb((cx.fp as u64 + 53248), (cx.fp as u64 + 98304), &v97, 216);
					break 'b25;
				} else {
					i694b21298f970716(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v152);
					v210 = (cx.fp as u64 + 98304);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), [(v210 as u64); 8], &v97, 216);
					break 'b25;
				}
			}
			'b28: {
				v213 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
				v214 = fla(cx.fp as u64 + 60160, 216);
				if v193 {
					i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
					v217 = fla(cx.fp as u64 + 98304, 216);
					cpyb((cx.fp as u64 + 60160), (cx.fp as u64 + 98304), &v97, 216);
					break 'b28;
				} else {
					i694b21298f970716(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v152);
					v221 = (cx.fp as u64 + 98304);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), [(v221 as u64); 8], &v97, 216);
					break 'b28;
				}
			}
			v225 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v226 = add_r(v213, v225);
			cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v97, 64);
			v228 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
			v230 = lda_u32(add64(v228, splat64(4u64 as u64)), v97);
			v233 = clt_r(v78, mul_r(v226, v230));
			v234 = and_r(v97, v233);
			v235 = any(&v234);
			if v235 {
				'b33: {
					v237 = fla(cx.fp as u64 + 67072, 472);
					v238 = (l64(v109)[first(&v234)] as u64);
					v240 = eq64(v109, splat64(v238 as u64));
					v241 = bic_r(v234, v240);
					v243 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v244 = bic_r(v234, v243);
					v245 = orr_r(v241, v244);
					v246 = any(&v245);
					if v246 {
						ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, v109, splat64(v138 as u64));
						v250 = fla(cx.fp as u64 + 119808, 472);
						cpyb((cx.fp as u64 + 67072), (cx.fp as u64 + 119808), &v234, 472);
						break 'b33;
					} else {
						i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, v238, v138);
						v254 = (cx.fp as u64 + 119808);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), [(v254 as u64); 8], &v234, 472);
						break 'b33;
					}
				}
				v257 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v258 = fla(cx.fp as u64 + 37656, 104);
				v259 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v260 = fla(cx.fp as u64 + 37660, 104);
				v261 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v263 = lda_u32(add64(v257, splat64(36u64 as u64)), v234);
				v265 = cne_r(v263, splat(0u32 as u32));
				v266 = bic_r(v234, v265);
				i20b9d9635bdcf76d(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v234, splat64(v138 as u64), v139, v237, bsl_r(v266, v259, v261), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i129c13b0583c1286(cx: Cx) {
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
	id71cd3d8141a1157(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

