//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `stats_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if202ff78b2992b90(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v41: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v70: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	let mut v73: R<2>;
	'b3: {
		v4 = k;
		v19 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32_o(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla((fp as u64).wrapping_add(7168), 288);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla((fp as u64).wrapping_add(16640), 248);
		v25 = (l64(a0)[first(&v4) & 7] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = (l64(a1)[first(&v4) & 7] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			i188574b1b457ee01(cx, fp.wrapping_add(34304), v4, a0, a1);
			v37 = fla((fp as u64).wrapping_add(51712), 248);
			cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(51712), &v4, 248);
			break 'b3;
		} else {
			ic0e3bcb356137f72(cx, fp.wrapping_add(34304), v4, v25, v29);
			v41 = (fp as u64).wrapping_add(51712);
			cpy(at((fp as u64).wrapping_add(16640), iota(0), 248), [(v41 as u64); 8], &v4, 248);
			break 'b3;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((fp as u64).wrapping_add(16640), iota(0), 248), &v4, 248);
	v46 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v46)), |j| (((fp as u64).wrapping_add(7168)).wrapping_add(j as u64 * 288)) as *mut u8);
	v49 = fla((fp as u64).wrapping_add(7172), 288);
	v51 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v51)), |j| (((fp as u64).wrapping_add(7172)).wrapping_add(j as u64 * 288)) as *mut u8);
	v54 = fla((fp as u64).wrapping_add(7176), 288);
	v56 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v56)), |j| (((fp as u64).wrapping_add(7176)).wrapping_add(j as u64 * 288)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(7180), 288);
	stj_u32(v4, v21, |j| (((fp as u64).wrapping_add(7180)).wrapping_add(j as u64 * 288)) as *mut u8);
	v61 = fla((fp as u64).wrapping_add(7184), 288);
	stj_u32(v4, splat(6u32 as u32), |j| (((fp as u64).wrapping_add(7184)).wrapping_add(j as u64 * 288)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(7188), 288);
	stj_u32(v4, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(7188)).wrapping_add(j as u64 * 288)) as *mut u8);
	v66 = 0u32;
	'l4: loop {
		'b7: {
			v67 = add64(v22, splat64(24u64 as u64));
			v69 = ((v66 as u64)).wrapping_mul(4u64);
			v70 = add64(v67, splat64(v69 as u64));
			if ((v66 == 0u32)) {
				v76 = i15bf03703ceb7254(cx, fp.wrapping_add(34304), v4, v23);
				v86 = v76;
				break 'b7;
			} else {
				v79 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add((v69 as u64))) as *const u8, iota(0), 288);
				v84 = lda_u32(add64(a1, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v86 = v84;
				break 'b7;
			}
		}
		'b12: {
			stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v86, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((fp as u64).wrapping_add(7168).wrapping_add(24u64).wrapping_add((v69 as u64))).wrapping_add(j as u64 * 288)) as *mut u8);
			v91 = any(&v4);
			if v91 {
				v93 = v66.wrapping_add(1u32);
				if v91 {
					if ((v93 < 3u32)) {
						v66 = v93;
						continue 'l4;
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
		v73 = fla((fp as u64).wrapping_add(25088), 288);
		cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(7168), &v4, 288);
		return ;
	}
}

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if224326fcf7425dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v30 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32_o(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32_o(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v63 = i0e46d47ab6ce2f4d(cx, fp.wrapping_add(11264), v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = i0e46d47ab6ce2f4d(cx, fp.wrapping_add(11264), v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, a3), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2def7b78034b86c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<2>;
	let mut v239: u64;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: u64;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v142: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v236: R<1>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v192: R<2>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v15 = fla((fp as u64).wrapping_add(1280), 4);
		v239 = (fp as u64).wrapping_add(1280);
		{ let v: R<2> = a0; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v17 = fla((fp as u64).wrapping_add(1536), 4);
		{ let v = a1; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v19 = fla((fp as u64).wrapping_add(1664), 4);
		{ let v = a2; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1664)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1664)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v21 = fla((fp as u64).wrapping_add(1792), 4);
		{ let v = and_r(splat(if true { u32::MAX } else { 0 }), splat(1)); stj_u8(v4, v, |j| (((fp as u64).wrapping_add(1792)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v23 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(4608), v4, v239);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(4608), v28, v239);
				v32 = v31;
				v33 = ie2464530c675469e(cx, fp.wrapping_add(4608), v28, v239);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(4608), v28, v239);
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
						v53 = ie2464530c675469e(cx, fp.wrapping_add(4608), v28, v239);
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
			v55 = ie2464530c675469e(cx, fp.wrapping_add(4608), v28, v239);
			v56 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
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
								v94 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ie2464530c675469e(cx, fp.wrapping_add(4608), v97, v239);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = ie2464530c675469e(cx, fp.wrapping_add(4608), v97, v239);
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
								v132 = ie2464530c675469e(cx, fp.wrapping_add(4608), v122, v239);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 2]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = ie2464530c675469e(cx, fp.wrapping_add(4608), v157, v239);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = ie2464530c675469e(cx, fp.wrapping_add(4608), v157, v239);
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
											v203 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = ie2464530c675469e(cx, fp.wrapping_add(4608), v206, v239);
												v211 = v210;
												v212 = ie2464530c675469e(cx, fp.wrapping_add(4608), v206, v239);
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
					v226 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 1]));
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

/// `member_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if30dfbe5a9c6a8a1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 1]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64_o(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = i74375bb5b31826c5(cx, fp.wrapping_add(3584), v21, a0, a1, a2);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 1])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

/// `ch_pv_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3211234219d63a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	'b3: {
		v3 = k;
		v8 = ie39300a592942909(cx, fp.wrapping_add(10240), v3, a0, a1, a2, a3);
		v9 = i6dca63fbf7838276(cx, fp.wrapping_add(10240), v3, a0, a1, a2, v8);
		v11 = lda_u32(add64(a1, splat64(424u64 as u64)), v3);
		v13 = ne64(v9, cat_w(v11, R([vdupq_n_u32(0); 1])));
		v14 = v13;
		v15 = and_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a1, splat64(420u64 as u64)), v15);
			v22 = bsl_r(v15, ne64(v9, cat_w(v19, R([vdupq_n_u32(0); 1]))), v13);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v13;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v31 = lda_u32(add64(a1, splat64(428u64 as u64)), v27);
			v34 = bsl_r(v27, ne64(v9, cat_w(v31, R([vdupq_n_u32(0); 1]))), v25);
			v37 = v34;
			break 'b6;
		} else {
			v37 = v25;
			break 'b6;
		}
	}
	return v37;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if32e2fa59b1bf1d8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v18 = i764f20d126b64a57(cx, fp.wrapping_add(2048), v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(0), v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if342c237607c5df2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i955326c4609883e5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if348bf30048c2c3d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i3cdd26fc26a25905(cx, fp.wrapping_add(8192), v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i71f9f898b0451e24(cx, fp.wrapping_add(8192), v23, a0, v19, v20, a4);
			v27 = bsl_w(v23, v26, splat64((0i64 as i64) as u64));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v30;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if38859a716b324d8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i935a3591db2a4e9b(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i935a3591db2a4e9b(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if38995c686bc9035(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v48: R<1>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<1>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v132: R<1>;
	let mut v157: bool;
	let mut v163: bool;
	let mut v159: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v175: u32;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: u32;
	let mut v212: R<2>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: R<1>;
	let mut v239: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v247: i64;
	let mut v251: R<1>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v198: u32;
	let mut v258: R<2>;
	let mut v260: u64;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v266: R<1>;
	let mut v278: u32;
	let mut v270: u32;
	let mut v279: bool;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v291: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v366: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v377: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v303: u32;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v359: u32;
	let mut v369: R<2>;
	let mut v371: u64;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v374: u32;
	let mut v378: R<1>;
	let mut v379: u64;
	let mut v431: bool;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v396: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v392: R<1>;
	let mut v393: u32;
	let mut v394: u32;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v324: u32;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v402: u64;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: u32;
	let mut v410: u32;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v341: R<2>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v421: u32;
	let mut v441: R<1>;
	let mut v442: u32;
	let mut v351: u32;
	let mut v445: u32;
	let mut v449: R<1>;
	let mut v451: R<2>;
	let mut v454: u64;
	let mut v455: u32;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v468: R<1>;
	let mut v464: u32;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v481: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v473: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(37888), v14);
	v69 = (fp as u64).wrapping_add(54784);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(37888), v14, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(37888), v14, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words1(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = i3da52405010071fc(cx, fp.wrapping_add(37888), v14, v66, v136);
			v138 = (fp as u64).wrapping_add(37888);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i3da52405010071fc(cx, fp.wrapping_add(44544), v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = i3da52405010071fc(cx, fp.wrapping_add(37888), v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v157 = any(&v14);
					if v157 {
						v163 = ((v155 < v153));
						if v163 {
							'b24: {
								v166 = add_r(splat(v155 as u32), a30);
								v167 = clt_r(v166, splat(v153 as u32));
								v168 = v167;
								v169 = and_r(v14, v168);
								v170 = any(&v169);
								if v170 {
									v175 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v179 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v166), splat(0u32 as u32))));
									v182 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v169, v179), 1);
									v184 = bsl_r(v169, ceq_r(v182, splat(4294967295u32 as u32)), v167);
									v187 = v184;
									break 'b24;
								} else {
									v187 = v167;
									break 'b24;
								}
							}
							'b32: {
								v188 = v187;
								v189 = bic_r(v14, v188);
								v191 = i8c372f10c230aaca(cx, fp.wrapping_add(37888), v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
								if ((v191 < v156)) {
									v196 = v191;
									break 'b32;
								} else {
									v196 = v156;
									break 'b32;
								}
							}
							if v157 {
								v198 = v155.wrapping_add(a31);
								(v155, v156) = (v198, v196);
								continue 'l14;
							} else {
								v159 = v196;
								break 'b19;
							}
						} else {
							v159 = v156;
							break 'b19;
						}
					} else {
						v159 = v156;
						break 'b19;
					}
				}
				'b27: {
					if ((v159 != 4294967295u32)) {
						v202 = cne_r(a30, splat(0u32 as u32));
						v203 = and_r(v14, v202);
						v204 = bic_r(v14, v203);
						v205 = any(&v204);
						if v205 {
							v212 = fla((fp as u64).wrapping_add(32000), 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(32000)) as *mut u32).add(8 * r), v.0[r], v204.0[r]); } }
							v214 = (fp as u64).wrapping_add(22528);
							v215 = (fp as u64).wrapping_add(31744);
							v216 = i7b884f6c80c1f0ad(cx, fp.wrapping_add(37888), v204, v66, v80, v83, v159, v214, v215);
							v217 = fla((fp as u64).wrapping_add(32512), 152);
							zrob((fp as u64).wrapping_add(32512), &v204, 152);
							zro(at((fp as u64).wrapping_add(32512), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32512)).wrapping_add(j as u64 * 152)) as *mut u8);
							v221 = fla((fp as u64).wrapping_add(32548), 152);
							zro(at((fp as u64).wrapping_add(32548), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32548)).wrapping_add(j as u64 * 152)) as *mut u8);
							v224 = fla((fp as u64).wrapping_add(32584), 152);
							zro(at((fp as u64).wrapping_add(32584), iota(0), 152), &v204, 72);
							stj_u64(v204, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(32584)).wrapping_add(j as u64 * 152)) as *mut u8);
							v227 = fla((fp as u64).wrapping_add(32656), 152);
							stj_u8(v204, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(32656)).wrapping_add(j as u64 * 152)) as *mut u8);
							v229 = fla((fp as u64).wrapping_add(32660), 152);
							stj_u32(v204, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(32660)).wrapping_add(j as u64 * 152)) as *mut u8);
							v231 = v137.wrapping_add(328u64);
							v232 = (l64(v217)[first(&v204) & 7] as u64);
							v233 = (l64(v212)[first(&v204) & 7] as u64);
							v234 = ic1ad06c02f715a76(cx, fp.wrapping_add(37888), v204, v214, v232, v216, v233);
							v235 = (words1(v234)[first(&v204) & 7] as u32);
							(((v231 as u64)) as *mut u32).write_unaligned(v235);
							v237 = v137.wrapping_add(320u64);
							v238 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(8 * r))));
							v239 = (((fp as u64).wrapping_add(32000).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v237 as u64)) as *mut u64).write_unaligned(((v239 as u64)));
							v242 = v137.wrapping_add(332u64);
							v243 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v242 as u64)) as *mut u32).write_unaligned(v243);
							v245 = v137.wrapping_add(344u64);
							v246 = (fp as u64).wrapping_add(22704);
							v247 = (((v246 as u64)) as *const i64).read_unaligned();
							(((v245 as u64)) as *mut i64).write_unaligned(v247);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v251 = orr_r(v203, v204);
							(v208, v209) = (v48, v251);
							break 'b27;
						} else {
							(v208, v209) = (v204, v203);
							break 'b27;
						}
					} else {
						(v208, v209) = (v14, v48);
						break 'b27;
					}
				}
				v210 = any(&v208);
				if v210 {
					'b38: {
						if v210 {
							(v256, v257) = (v208, 0u32);
							'l37: loop {
								v258 = fla((fp as u64).wrapping_add(22528), 36);
								v260 = ((v257 as u64)).wrapping_mul(4u64);
								stj_u32(v256, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v260 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
								v263 = bic_r(v256, v209);
								v264 = any(&v263);
								if v264 {
									v270 = v257.wrapping_add(1u32);
									if v264 {
										if ((v270 < 9u32)) {
											(v256, v257) = (v263, v270);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v266 = bic_r(v208, v209);
					v278 = 0u32;
					'l41: loop {
						'b50: {
							v279 = any(&v266);
							if v279 {
								v285 = ((v278 < v153));
								if v285 {
									'b56: {
										v288 = add_r(splat(v278 as u32), a30);
										if v279 {
											v291 = 0u32;
											'l55: loop {
												'b67: {
													v293 = clt_r(v288, splat(v153 as u32));
													v294 = and_r(v266, v293);
													v295 = bic_r(v266, v293);
													v296 = any(&v294);
													if v296 {
														v303 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v307 = add_r(splat(v303 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v310 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v294, v307), 1);
														v313 = v310;
														break 'b67;
													} else {
														v313 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v314 = bsl_r(v295, splat(0u32 as u32), v313);
													v315 = fla((fp as u64).wrapping_add(24832), 8);
													v316 = fla((fp as u64).wrapping_add(25088), 8);
													i2f2b59342c426929(cx, fp.wrapping_add(37888), v266, v314, a30, a31, a27);
													v318 = fla((fp as u64).wrapping_add(40960), 8);
													cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(40960), &v266, 8);
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(25088), &v266, 8);
													if v296 {
														v324 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v328 = add_r(splat(v324 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v330 = add64(splat64(v137 as u64), cat_w(v328, R([vdupq_n_u32(0); 1])));
														v331 = fla((fp as u64).wrapping_add(22528), 36);
														v333 = ((v291 as u64)).wrapping_mul(4u64);
														v335 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v333 as u64))) as *const u8, iota(0), 36);
														v336 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words1(v328); stj_u32(v294, add_r(v335, v336), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v341 = fla((fp as u64).wrapping_add(22528), 36);
												v343 = ((v291 as u64)).wrapping_mul(4u64);
												v344 = add64(v341, splat64(v343 as u64));
												v345 = fla((fp as u64).wrapping_add(24836), 8);
												v346 = ld_u32(((fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v347 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))) as *const u8, iota(0), 36);
												stj_u32(v266, add_r(v347, v346), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
												if v279 {
													v351 = v291.wrapping_add(1u32);
													if v279 {
														if ((v351 < 9u32)) {
															v291 = v351;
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
									if v279 {
										v359 = v278.wrapping_add(a31);
										v278 = v359;
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v281 = and_r(v266, v94);
							v282 = any(&v281);
							if v282 {
								'b65: {
									if v282 {
										(v366, v367, v368) = (v281, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v369 = fla((fp as u64).wrapping_add(22528), 36);
												v371 = ((v367 as u64)).wrapping_mul(4u64);
												v372 = add64(v369, splat64(v371 as u64));
												v373 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
												v374 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
												if ((v374 == 0u32)) {
													v396 = 0u32;
													break 'b74;
												} else {
													v390 = (((base_on(&v366, (v80.wrapping_add((((4u32.wrapping_add(v367) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v391 = i3da52405010071fc(cx, fp.wrapping_add(37888), v366, v66, v390);
													v392 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
													v393 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
													v394 = i30699617d0fb6e4e(cx, fp.wrapping_add(37888), v366, v391, v393);
													v396 = v394;
													break 'b74;
												}
											}
											if any(&v366) { (((a28.wrapping_add(v371) as u64)) as *mut u32).write_unaligned(v396); }
											v402 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v367)) as u64)));
											v404 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
											v405 = bic_r(v366, v404);
											v406 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v407 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v410 = (words1(bsl_r(v405, splat(v396.wrapping_add(v407) as u32), splat(4294967295u32 as u32)))[first(&v366) & 7] as u32);
											if any(&v366) { (((v402 as u64)) as *mut u32).write_unaligned(v410); }
											v412 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v413 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v415 = (words1(bsl_r(v405, splat(v413 as u32), splat(0u32 as u32)))[first(&v366) & 7] as u32);
											v417 = bsl_r(v366, add_r(v368, splat(v415 as u32)), v368);
											v418 = bic_r(v366, v209);
											v419 = any(&v418);
											if v419 {
												v421 = v367.wrapping_add(1u32);
												if v419 {
													if ((v421 < 9u32)) {
														(v366, v367, v368) = (v418, v421, v417);
														continue 'l64;
													} else {
														v377 = v417;
														break 'b65;
													}
												} else {
													v377 = v417;
													break 'b65;
												}
											} else {
												v377 = v417;
												break 'b65;
											}
										}
									} else {
										v377 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v378 = bic_r(v281, v209);
								v379 = v137.wrapping_add(336u64);
								if any(&v378) { (((v379 as u64)) as *mut u64).write_unaligned((l64(cat_w(v377, R([vdupq_n_u32(0); 1])))[last(&v378)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v429, v430) = (v266, a30);
						'l66: loop {
							v431 = any(&v429);
							if v431 {
								v434 = clt_r(v430, splat(v153 as u32));
								v435 = and_r(v429, v434);
								v436 = any(&v435);
								if v436 {
									'b87: {
										if v436 {
											(v441, v442) = (v435, 0u32);
											'l86: loop {
												'b98: {
													v445 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v449 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v430), splat(v442 as u32))));
													v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 1])));
													v454 = a28.wrapping_add((((v442 as u64)).wrapping_mul(4u64)));
													v455 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v455 == 4294967295u32)) {
														v468 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v464 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
														v465 = ld_u32(base_on(&v441, 0u64.wrapping_add((v137 as u64))), ix_on(v441, v449), 1);
														v466 = add_r(splat(v464 as u32), v465);
														v468 = v466;
														break 'b98;
													}
												}
												{ let i = words1(v449); stj_u32(v441, v468, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v470 = bic_r(v441, v209);
												v471 = any(&v470);
												if v471 {
													v473 = v442.wrapping_add(1u32);
													if v471 {
														if ((v473 < 9u32)) {
															(v441, v442) = (v470, v473);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v458 = bic_r(v435, v209);
									v459 = any(&v458);
									if v459 {
										v481 = add_r(v430, splat(a31 as u32));
										(v429, v430) = (v458, v481);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `consolidate_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3b85465c538ed49(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i215a4c25c997837a(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `state_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3ca2cce8cca4d18(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v12 = false;
		if ((a3 == 0u32)) {
			v17 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			(v19, v20, v21, v22, v23) = (v2, splat(a1 as u32), splat(v11 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v24 = any(&v19);
					if v24 {
						v30 = cne_r(v20, splat(4294967295u32 as u32));
						v31 = and_r(v19, v30);
						v32 = any(&v31);
						if v32 {
							v35 = fla((fp as u64).wrapping_add(6656), 80);
							v36 = fla((fp as u64).wrapping_add(9216), 80);
							iab01d58d32b19110(cx, fp.wrapping_add(12288), v31, a0, v20);
							v38 = fla((fp as u64).wrapping_add(20992), 80);
							cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(20992), &v31, 80);
							cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(9216), &v31, 80);
							v42 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v43 = bsl_r(v31, v42, v21);
							v44 = if30dfbe5a9c6a8a1(cx, fp.wrapping_add(12288), v31, v35, splat64(a2 as u64), splat(a3 as u32));
							v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
							v47 = and_r(v31, v46);
							v48 = bsl_r(v47, splat(if false { u32::MAX } else { 0 }), v22);
							v49 = orr_r(v23, v47);
							v50 = bic_r(v31, v49);
							v51 = bsl_r(v50, v43, v20);
							(v19, v20, v21, v22, v23) = (v50, v51, v43, v48, v49);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v26 = bic_r(v2, v23);
				v27 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v22);
				v17 = v27;
				break 'b3;
			}
		}
	}
	return v17;
}

/// `rg_bounds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3dbd85d7d818f27(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: R<2>, a3: R<2>, a4: R<2>) {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: i64;
	let mut v25: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: bool;
	let mut v64: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: bool;
	let mut v102: bool;
	v1 = k;
	v13 = (l64(a3)[first(&v1) & 7] as u64);
	v15 = eq64(a3, splat64(v13 as u64));
	v16 = bic_r(v1, v15);
	v17 = (l64(a4)[first(&v1) & 7] as u64);
	v19 = eq64(a4, splat64(v17 as u64));
	v20 = bic_r(v1, v19);
	v21 = orr_r(v16, v20);
	v22 = any(&v21);
	if v22 {
		'b7: {
			v24 = (9223372036854775808u64 as i64);
			v25 = (9223372036854775807u64 as i64);
			v26 = a1;
			v27 = bic_r(v1, v26);
			v29 = ceq_r(a0, splat(2u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a0, splat(3u32 as u32));
			v33 = bic_r(v30, v32);
			v35 = ceq_r(a0, splat(4u32 as u32));
			v36 = bic_r(v33, v35);
			v40 = bsl_r(v27, bsl_r(v30, bsl_r(v33, bsl_r(v36, splat(3u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), splat(4u32 as u32)), a0);
			sta_u64(a3, v1, splat64(v24 as u64));
			sta_u64(a4, v1, splat64(v25 as u64));
			v44 = ceq_r(v40, splat(2u32 as u32));
			v45 = and_r(v1, v44);
			v46 = bic_r(v1, v44);
			v47 = any(&v45);
			if v47 {
				'b8: {
					v52 = eq64(a2, splat64(v24 as u64));
					v53 = and_r(v45, v52);
					v54 = bic_r(v45, v52);
					v55 = any(&v53);
					if v55 {
						sta_u64(a3, v53, splat64(v25 as u64));
						sta_u64(a4, v53, splat64(v24 as u64));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				v64 = any(&v54);
				if v64 {
					sta_u64(a4, v54, sub64(a2, splat64((1i64 as i64) as u64)));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		v58 = any(&v46);
		if v58 {
			'b15: {
				v71 = ceq_r(v40, splat(3u32 as u32));
				v72 = and_r(v46, v71);
				v73 = bic_r(v46, v71);
				v74 = any(&v72);
				if v74 {
					sta_u64(a4, v72, a2);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v80 = any(&v73);
			if v80 {
				'b22: {
					v83 = ceq_r(v40, splat(4u32 as u32));
					v84 = and_r(v73, v83);
					v85 = bic_r(v73, v83);
					v86 = any(&v84);
					if v86 {
						'b23: {
							v90 = eq64(a2, splat64(v25 as u64));
							v91 = and_r(v84, v90);
							v92 = bic_r(v84, v90);
							v93 = any(&v91);
							if v93 {
								sta_u64(a3, v91, splat64(v25 as u64));
								sta_u64(a4, v91, splat64(v24 as u64));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						v102 = any(&v92);
						if v102 {
							sta_u64(a3, v92, add64(a2, splat64((1i64 as i64) as u64)));
							break 'b22;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v96 = any(&v85);
				if v96 {
					sta_u64(a3, v85, a2);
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
		i5217271b630de632(cx, fp.wrapping_add(0), v1, a0, a1, a2, v13, v17);
		return ;
	}
}

/// `wv_hole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3f4c8be218f02e1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v29: u32;
	let mut v31: bool;
	let mut v33: u32;
	v1 = k;
	v9 = a0.wrapping_add(324u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v11 as u32), a1), splat(0u32 as u32))));
	if ((0u32 < v10)) {
		v18 = 0u32;
		'l3: loop {
			'b6: {
				v19 = 4u32.wrapping_mul(v18);
				v20 = add_r(v15, splat(v19 as u32));
				v22 = add64(splat64(a0 as u64), cat_w(v20, R([vdupq_n_u32(0); 1])));
				if ((v18 == 0u32)) {
					v29 = 4294967295u32;
					break 'b6;
				} else {
					v29 = 0u32;
					break 'b6;
				}
			}
			{ let i = words1(v20); stj_u32(v1, splat(v29 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v31 = any(&v1);
			if v31 {
				v33 = v18.wrapping_add(1u32);
				if v31 {
					if ((v33 < v10)) {
						v18 = v33;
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

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3ff4a60a8893ff8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: u32;
	let mut v44: i64;
	let mut v48: i64;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: i64;
	let mut v71: u32;
	let mut v73: i64;
	let mut v83: i64;
	let mut v92: u32;
	let mut v93: i64;
	'b3: {
		v0 = k;
		v20 = (((a1 as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v20 == 0u32)) {
			v44 = ie9c2dfc4fc23ac7a(cx, fp.wrapping_add(13312), v0, a0, v22.wrapping_add(a2), v24);
			v48 = v44;
			break 'b3;
		} else {
			if ((v20 == 1u32)) {
				v57 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
				v58 = v57.checked_rem(v34).unwrap_or(0);
				v59 = ibd49fffc166f3d3b(cx, fp.wrapping_add(13312), v0, v36, v26);
				v60 = ie9c2dfc4fc23ac7a(cx, fp.wrapping_add(13312), v0, a0, v58, v59);
				v48 = v60;
				break 'b3;
			} else {
				if ((v20 == 2u32)) {
					v71 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
					v73 = (v71.checked_rem(v34).unwrap_or(0) as i64);
					v48 = v73;
					break 'b3;
				} else {
					if ((v20 == 3u32)) {
						v83 = (((v28.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v26.wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v48 = v83;
						break 'b3;
					} else {
						v92 = (((v28.wrapping_add(((v40.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(v34.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v93 = (v92 as i64);
						v48 = v93;
						break 'b3;
					}
				}
			}
		}
	}
	return v48;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4144912486780ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = if5fe43c2ab203f9a(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = if5fe43c2ab203f9a(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v64 = if5fe43c2ab203f9a(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if428297e9ba1f443(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v73: u64;
	let mut v29: u64;
	let mut v72: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: bool;
	let mut v51: u32;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v74: u64;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v18 = i03b0c6e547881bbf(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = i9491e82838d24b0a(cx, fp.wrapping_add(9216), v1, a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = fla((fp as u64).wrapping_add(7168), 4);
					v73 = (fp as u64).wrapping_add(7168);
					v29 = ((v26 as u64)).wrapping_mul(8u64);
					v72 = v29.wrapping_shl(5u64 as u32);
					v30 = add64(v27, splat64(v72 as u64));
					v32 = i9491e82838d24b0a(cx, fp.wrapping_add(9216), v1, a0, a3, a4, 11u32.wrapping_add(v26));
					{ let v: R<2> = v32; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v34 = any(&v1);
					if v34 {
						v51 = v26.wrapping_add(1u32);
						if v34 {
							if ((v51 < 4u32)) {
								v26 = v51;
								continue 'l4;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = fla((fp as u64).wrapping_add(8192), 4);
				v74 = (fp as u64).wrapping_add(8192);
				v44 = ide258359d6cec0fe(cx, fp.wrapping_add(9216), v1, splat64(a0 as u64), splat(v42 as u32), v73, v74);
				v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v47 = and_r(v1, v46);
				v48 = bic_r(v1, v47);
				v49 = any(&v48);
				if v49 {
					v59 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r))));
					v60 = i26aa269383ae28bc(cx, fp.wrapping_add(9216), v48, a0, v59);
					v61 = fla((fp as u64).wrapping_add(8320), 4);
					v62 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r))));
					v66 = lda_u32_o(add64(v60, cat_w(add_r(v62, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v48);
					v68 = bsl_w(v48, cat_w(v66, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v24 = v68;
					break 'b3;
				} else {
					v24 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if428f35b9755da7e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v6: R<1>;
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
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(83968), v6);
	v56 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(83968), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(83968), v6, v59);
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
					i6a5ae260fc68c8cd(cx, fp.wrapping_add(83968), v102, v53, v67, v70, false);
					v108 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = i3da52405010071fc(cx, fp.wrapping_add(83968), v102, v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i111923976bd307b7(cx, fp.wrapping_add(83968), v102, v116, v112);
					v119 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = i3da52405010071fc(cx, fp.wrapping_add(83968), v102, v53, v124);
					v126 = fla((fp as u64).wrapping_add(38144), 104);
					v128 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = i3da52405010071fc(cx, fp.wrapping_add(83968), v102, v53, v128);
					v130 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v102);
					v135 = fla((fp as u64).wrapping_add(41472), 104);
					i54aa8cf4f1abc1df(cx, fp.wrapping_add(83968), v102, splat64(v129 as u64), v105, v134);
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
						if202ff78b2992b90(cx, fp.wrapping_add(83968), v153, v105, splat64(v125 as u64));
						v159 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v153, 288);
						i1960afc58d6632c4(cx, fp.wrapping_add(83968), v153, splat64(v125 as u64), v126, v157, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 216);
				i538abe46fb2bd718(cx, fp.wrapping_add(83968), v102, v105);
				v166 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v102, 216);
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v169 = fla((fp as u64).wrapping_add(60928), 216);
				i538abe46fb2bd718(cx, fp.wrapping_add(83968), v102, v105);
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
					icf67b0d7117f2f84(cx, fp.wrapping_add(83968), v182, v105, splat64(v125 as u64));
					v187 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v182, 480);
					v190 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v182);
					v192 = cne_r(v190, splat(0u32 as u32));
					v193 = bic_r(v182, v192);
					ie9d5e5e040065581(cx, fp.wrapping_add(83968), v182, splat64(v125 as u64), v126, v185, bsl_r(v193, v141, v143), v93);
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

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if46f4198d99b8321(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = i5d583e901cbdaf14(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = iebdfdf19729ce018(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if491e59c4f08b1c1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = ifb634b462906e9c0(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i35c345ee8039ea96(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4936e2f2b7024c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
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
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: R<1>;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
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
				{ let i = words1(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4b5d0c3882698eb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = i3da52405010071fc(cx, fp.wrapping_add(14848), v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

