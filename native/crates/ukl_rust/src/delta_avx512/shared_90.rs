//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceea5b5aac7b972b(cx: Cx) {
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
	idcb12620026ea1d1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef323da7af5f139(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v29: u64;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v20: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, splat(32u32 as u32), splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = any(&v12);
			if v16 {
				v24 = cgt_r(v13, splat(0u32 as u32));
				v25 = and_r(v12, v24);
				v26 = any(&v25);
				if v26 {
					v29 = a0.wrapping_add(51536u64);
					v32 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), v13), splat(1u32 as u32));
					v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v25, v32), 4);
					v38 = cgt_r(v36, splat(0u32 as u32));
					v39 = and_r(v25, v38);
					v41 = bsl_r(v39, and_r(v13, splat(0xff)), v14);
					v42 = orr_r(v15, v39);
					v43 = bic_r(v25, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, sub_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v18, v19) = (v42, v41);
						break 'b6;
					}
				} else {
					(v18, v19) = (v15, v14);
					break 'b6;
				}
			} else {
				(v18, v19) = (v15, v14);
				break 'b6;
			}
		}
		v20 = bic_r(v1, v18);
		return bsl_r(v20, splat(0u8 as u32), v19);
	}
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef8250055a851db(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v53: u32;
	let mut v98: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: u32;
	let mut v88: u32;
	let mut v93: u32;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			if ((0u32 < a2)) {
				(v28, v29, v30) = (0u32, splat(if false { u32::MAX } else { 0 }), splat(v7 as u32));
				'l6: loop {
					'b11: {
						v31 = v28.checked_div(128u32).unwrap_or(0);
						v32 = any(&v2);
						if v32 {
							'b12: {
								v46 = v31.wrapping_mul(128u32);
								v47 = v28.wrapping_add(256u32);
								v48 = (v47 < a2);
								if v48 {
									v53 = v47;
									break 'b12;
								} else {
									v53 = a2;
									break 'b12;
								}
							}
							if ((v46 < v53)) {
								(v36, v37, v38) = (v29, v31, v30);
								'l19: loop {
									'b24: {
										v39 = v36;
										v40 = bic_r(v2, v39);
										v41 = any(&v40);
										if v41 {
											v58 = add64(a0, splat64(240u64 as u64));
											v59 = lda_u64(v58, v40);
											v60 = fla(cx.fp as u64 + 13312, 104);
											cpy(at((cx.fp as u64 + 13312), iota(0), 104), l64(v58), &v40, 104);
											v62 = fla(cx.fp as u64 + 13348, 104);
											v63 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 104);
											v64 = fla(cx.fp as u64 + 13400, 104);
											v65 = ld_u32(((cx.fp as u64 + 13400)) as *const u8, iota(0), 104);
											v72 = bsl_r(v40, add_r(v63, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v65), splat(v37 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), v38);
											v76 = lda_u32(add64(v59, cat_w(add_r(v72, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v40);
											v79 = bsl_r(v40, cne_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32)), v36);
											(v82, v83) = (v79, v72);
											break 'b24;
										} else {
											(v82, v83) = (v36, v38);
											break 'b24;
										}
									}
									if v32 {
										v85 = v37.wrapping_add(1u32);
										if v32 {
											'b31: {
												v88 = v85.wrapping_mul(128u32);
												if v48 {
													v93 = v47;
													break 'b31;
												} else {
													v93 = a2;
													break 'b31;
												}
											}
											if ((v88 < v93)) {
												(v36, v37, v38) = (v82, v85, v83);
												continue 'l19;
											} else {
												(v43, v44) = (v82, v83);
												break 'b11;
											}
										} else {
											(v43, v44) = (v82, v83);
											break 'b11;
										}
									} else {
										(v43, v44) = (v82, v83);
										break 'b11;
									}
								}
							} else {
								(v43, v44) = (v29, v30);
								break 'b11;
							}
						} else {
							(v43, v44) = (v29, v30);
							break 'b11;
						}
					}
					if v32 {
						v98 = v28.wrapping_add(2048u32);
						if v32 {
							if ((v98 < a2)) {
								(v28, v29, v30) = (v98, v43, v44);
								continue 'l6;
							} else {
								v26 = v43;
								break 'b5;
							}
						} else {
							v26 = v43;
							break 'b5;
						}
					} else {
						v26 = v43;
						break 'b5;
					}
				}
			} else {
				v26 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v24 = i94f6705e3ee1e0ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, a1, a2);
			v26 = splat(if v24 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v26;
}

/// `wv_held_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf03c9482d4ff99c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v138: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v140: R<1>;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a1)[first(&v2)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a2)[first(&v2)] as u64);
		v29 = eq64(a2, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a3)[first(&v2)] as u64);
		v34 = eq64(a3, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a4)[first(&v2)] as u64);
		v39 = eq64(a4, splat64(v37 as u64));
		v40 = bic_r(v2, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(a5)[first(&v2)] as u64);
		v44 = eq64(a5, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a6)[first(&v2)] as u64);
		v49 = eq64(a6, splat64(v47 as u64));
		v50 = bic_r(v2, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			v57 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v59 = ceq_r(a9, splat(4294967295u32 as u32));
			v60 = and_r(v2, v59);
			v61 = bic_r(v2, v60);
			v62 = any(&v61);
			if v62 {
				'b8: {
					v68 = fla(cx.fp as u64 + 9472, 352);
					v69 = fla(cx.fp as u64 + 20736, 352);
					v70 = (l64(a0)[first(&v61)] as u64);
					v72 = eq64(a0, splat64(v70 as u64));
					v73 = bic_r(v61, v72);
					v74 = any(&v73);
					if v74 {
						i2f1e6dac8d2a6c50(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, a0, a9);
						v78 = fla(cx.fp as u64 + 50688, 352);
						cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 50688), &v61, 352);
						break 'b8;
					} else {
						id7558402f8d5fcf2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, v70, a9);
						v82 = fla(cx.fp as u64 + 50688, 352);
						cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 50688), &v61, 352);
						break 'b8;
					}
				}
				'b11: {
					cpyb((cx.fp as u64 + 9472), (cx.fp as u64 + 20736), &v61, 352);
					v86 = fla(cx.fp as u64 + 9772, 352);
					v88 = clt_r(v57, splat(2u32 as u32));
					v89 = bic_r(v61, v88);
					{ let i = words1(iota(0)); stj_u32(v61, bsl_r(v89, splat(2u32 as u32), v57), |j| (((cx.fp as u64 + 9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v92 = fla(cx.fp as u64 + 9752, 352);
					{ let i = words1(iota(0)); stj_u64(v61, splat64(16u64 as u64), |j| (((cx.fp as u64 + 9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v95 = cgt_r(v57, splat(0u32 as u32));
					v96 = and_r(v61, v95);
					v97 = any(&v96);
					if v97 {
						v99 = fla(cx.fp as u64 + 9736, 352);
						v100 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v96, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
						{ let i = words1(iota(0)); stj_u64(v96, v100, |j| (((cx.fp as u64 + 9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b14: {
					v105 = cgt_r(v57, splat(1u32 as u32));
					v106 = and_r(v61, v105);
					v107 = any(&v106);
					if v107 {
						v109 = fla(cx.fp as u64 + 9744, 352);
						v110 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
						{ let i = words1(iota(0)); stj_u64(v106, v110, |j| (((cx.fp as u64 + 9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						break 'b14;
					} else {
						break 'b14;
					}
				}
				v114 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, v68);
				(v116, v117, v118, v119) = (v61, v114, v60, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v120 = any(&v116);
						if v120 {
							v128 = cne_r(v117, splat(4294967295u32 as u32));
							v129 = and_r(v116, v128);
							v130 = any(&v129);
							if v130 {
								(v135, v136, v137) = (v129, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v138 = any(&v135);
										if v138 {
											v151 = and_r(clt_r(v136, v57), v137);
											v152 = and_r(v135, v151);
											v153 = any(&v152);
											if v153 {
												v156 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v152, a0, a9, v117, v136);
												v157 = (words1(v136)[first(&v152)] as u32);
												v158 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v152, a0, a1, a2, a3, a4, a5, a6, a7, a8, v157);
												v160 = bsl_r(v152, eq64(v156, v158), v137);
												v161 = bic_r(v152, v118);
												v162 = any(&v161);
												if v162 {
													v166 = bsl_r(v161, add_r(v136, splat(1u32 as u32)), v136);
													(v135, v136, v137) = (v161, v166, v160);
													continue 'l21;
												} else {
													v140 = v160;
													break 'b26;
												}
											} else {
												v140 = v137;
												break 'b26;
											}
										} else {
											v140 = v137;
											break 'b26;
										}
									}
									v141 = bic_r(v129, v118);
									v142 = v140;
									v143 = and_r(v141, v142);
									v144 = bsl_r(v143, v117, v119);
									v145 = orr_r(v118, v143);
									v146 = bic_r(v129, v145);
									v147 = any(&v146);
									if v147 {
										v169 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v146, v68);
										v170 = bsl_r(v146, v169, v117);
										(v116, v117, v118, v119) = (v146, v170, v145, v144);
										continue 'l15;
									} else {
										(v122, v123) = (v145, v144);
										break 'b20;
									}
								}
							} else {
								(v122, v123) = (v118, v119);
								break 'b20;
							}
						} else {
							(v122, v123) = (v118, v119);
							break 'b20;
						}
					}
					v124 = bic_r(v61, v122);
					v125 = bsl_r(v124, splat(4294967295u32 as u32), v123);
					v66 = v125;
					break 'b5;
				}
			} else {
				v66 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v64 = i05afd41a4ce4fcae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, v27, v32, v37, v42, v47, a7, a8, a9);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf0abf5e68c9ca08(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: u64;
	let mut v143: u32;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 47104);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(16u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				v123 = fla(cx.fp as u64 + 19968, 144);
				v124 = fla(cx.fp as u64 + 24576, 144);
				v125 = (l64(v72)[first(&v120)] as u64);
				v126 = (l64(v78)[first(&v120)] as u64);
				ife52b3ec5c8f1f91(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v120, v49, v125, v126);
				v128 = fla(cx.fp as u64 + 44544, 144);
				cpyb((cx.fp as u64 + 24576), (cx.fp as u64 + 44544), &v120, 144);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 24576), &v120, 144);
				v132 = lda_u32(add64(v72, splat64(4u64 as u64)), v120);
				v133 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v120, v49, v132);
				v134 = add64(v133, splat64(352u64 as u64));
				v135 = fla(cx.fp as u64 + 20096, 144);
				v136 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
				sta_u64(v134, v120, cat_w(sub_r(v136, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])));
				v140 = fla(cx.fp as u64 + 20084, 144);
				v141 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v142 = (l64(v133)[first(&v120)] as u64);
				v143 = (((cx.fp as u64 + 20084).wrapping_add(first(&v120) as u64 * 144)) as *const u32).read_unaligned();
				id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v120, v142, v143);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9e20e2a1afdf17b9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `chains_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf350833df9dfe07(cx: Cx) {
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
	ic524b312a7d507f9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf54f3c3679f01fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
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
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i700033dd2834b686(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf66d2c1d1dfe4b2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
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
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v18 = i09af8a347af7d66d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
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
			v21 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfb44034cf921645(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: i32;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v57: u64;
	let mut v58: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v92: R<1>;
	let mut v94: u32;
	let mut v98: u32;
	let mut v100: u64;
	let mut v101: R<1>;
	let mut v105: R<2>;
	let mut v106: i32;
	let mut v95: R<2>;
	let mut v115: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v18 = if7baebcf74b677ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v20 = ceq_r(v18, R([vdupq_n_u32(0); 1]));
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v28 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v26 < v28)) {
					v36 = v26;
					break 'b6;
				} else {
					v36 = v28;
					break 'b6;
				}
			}
			(v38, v39, v40, v41, v42) = (v22, splat(0u32 as u32), splat(v16 as u32), splat(0u32 as u32), v21);
			'l7: loop {
				'b12: {
					v43 = any(&v38);
					if v43 {
						v51 = clt_r(v39, splat(v36 as u32));
						v52 = and_r(v38, v51);
						v53 = any(&v52);
						if v53 {
							'b17: {
								v57 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v58 = mul_r(splat(4u32 as u32), v39);
								v63 = ld_u32((0u64.wrapping_add((v57 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v52, v58), 1);
								v64 = bsl_r(v52, v63, v40);
								v65 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v64.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v66 = v65;
								v67 = and_r(v52, v66);
								v68 = any(&v67);
								if v68 {
									v71 = idaa0328eb9a075d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, splat64(a0 as u64), a1, a2, splat64(a3 as u64), v39, a4);
									v72 = bsl_r(v67, v71, v65);
									v75 = v72;
									break 'b17;
								} else {
									v75 = v65;
									break 'b17;
								}
							}
							v76 = v75;
							v77 = and_r(v52, v76);
							v78 = bsl_r(v77, splat(0u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v52, v79);
							v81 = any(&v80);
							if v81 {
								v84 = bsl_r(v80, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41, v42) = (v80, v84, v64, v78, v79);
								continue 'l7;
							} else {
								(v45, v46) = (v79, v78);
								break 'b12;
							}
						} else {
							(v45, v46) = (v42, v41);
							break 'b12;
						}
					} else {
						(v45, v46) = (v42, v41);
						break 'b12;
					}
				}
				v47 = bic_r(v22, v45);
				v48 = any(&v47);
				if v48 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v48 {
									if ((0u32 < a4)) {
										v94 = 0u32;
										'l28: loop {
											v95 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, a1, a2, v94);
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, splat64(a5 as u64), a6, splat(v94 as u32), v95);
											if v48 {
												v115 = v94.wrapping_add(1u32);
												if v48 {
													if ((v115 < a4)) {
														v94 = v115;
														continue 'l28;
													} else {
														break 'b27;
													}
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v98 = ((-1i64 as i32) as u32);
							v100 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v101 = mul_r(splat(4u32 as u32), a6);
							v105 = add64(splat64(a5 as u64), add64(splat64(v100 as u64), cat_w(v101, R([vdupq_n_u32(0); 1]))));
							v106 = (v98 as i32);
							{ let i = words1(v101); stj_u32(v47, splat(v106 as u32), |j| ((0u64.wrapping_add((v100 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i0455d095f42686bc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v47, a5, a6, v106);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v92 = bsl_r(v47, splat(1u32 as u32), v46);
					v32 = v92;
					break 'b5;
				} else {
					v32 = v46;
					break 'b5;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icff97454a5c344f5(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		i00aaa0637410a674(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icffdcc59071ed5cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v143: i64;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = ib3a09833bc8c2041(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v26, a2, 0u32);
		v54 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v26, a2, 1u32);
		v55 = i49cf306b813c7393(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v53, v54);
		v56 = i402f17afc2d265f9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v53, v54, true, (0i64 as i64), (0i64 as i64));
		(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v50, v56, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v70 = any(&v59);
				if v70 {
					v79 = cne_r(v60, splat(4294967295u32 as u32));
					v80 = and_r(v59, v79);
					v81 = any(&v80);
					if v81 {
						'b13: {
							v84 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v80, a0, v28, v60, 2u32);
							v85 = bsl_w(v80, v84, v61);
							v86 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v80, a0, v28, v60, 3u32);
							v87 = bsl_w(v80, v86, v62);
							v88 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v63);
							v89 = ia000624bbce5c819(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v80, a0, v53, v54, v85, v87);
							v91 = bsl_r(v80, add_r(v64, splat(1u32 as u32)), v64);
							v93 = bsl_r(v80, add_r(v65, v89), v65);
							v94 = cgt_r(v89, splat(16u32 as u32));
							v97 = and_r(v94, ceq_r(v66, splat(0u32 as u32)));
							v98 = and_r(v80, v97);
							v99 = bsl_r(v98, splat(2u32 as u32), v66);
							v100 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v80, a0, v28, v60, 4u32);
							v102 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v104 = bsl_w(v80, splat64(((v102 as i64)) as u64), v67);
							v106 = eq64(v100, v104);
							v107 = and_r(v80, v106);
							v108 = bic_r(v80, v107);
							v109 = bic_r(v108, v49);
							v110 = any(&v109);
							if v110 {
								v114 = bsl_r(v109, add_r(v68, splat(1u32 as u32)), v68);
								v115 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v109, a0, v28, v60, 5u32);
								v116 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v109, splat64(a1 as u64), v115, v89);
								v118 = ceq_r(v116, splat(4294967295u32 as u32));
								v119 = and_r(v109, v118);
								v120 = bic_r(v109, v118);
								v122 = bsl_r(v119, add_r(v69, splat(1u32 as u32)), v69);
								v123 = ceq_r(v55, R([vdupq_n_u32(0); 1]));
								v125 = and_r(v123, cne_r(v116, splat(6u32 as u32)));
								v128 = and_r(v125, ceq_r(v99, splat(0u32 as u32)));
								v129 = and_r(v120, v128);
								v130 = bsl_r(v129, splat(3u32 as u32), v99);
								(v133, v134, v135) = (v130, v114, v122);
								break 'b13;
							} else {
								(v133, v134, v135) = (v99, v68, v69);
								break 'b13;
							}
						}
						v136 = bic_r(v80, v49);
						v137 = any(&v136);
						if v137 {
							v139 = i73faa1e89bcb643c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v136, a0, v53, v54, v88, v85, v87);
							v140 = bsl_r(v136, v139, v60);
							(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v136, v140, v85, v87, v88, v91, v93, v133, v104, v134, v135);
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76) = (v91, v133, v93, v134, v135);
							break 'b8;
						}
					} else {
						(v72, v73, v74, v75, v76) = (v64, v66, v65, v68, v69);
						break 'b8;
					}
				} else {
					(v72, v73, v74, v75, v76) = (v64, v66, v65, v68, v69);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v143 = ((-1i64 as i32) as i64);
					v144 = i2a961ac37fc3cc81(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v53, v54, v143, v143);
					v146 = cgt_r(v72, splat(64u32 as u32));
					v147 = and_r(v50, v146);
					v148 = bic_r(v50, v146);
					v149 = bsl_r(v147, splat(1u32 as u32), v73);
					v150 = cgt_r(v144, splat(16u32 as u32));
					v153 = and_r(v150, ceq_r(v149, splat(0u32 as u32)));
					v154 = and_r(v148, v153);
					v155 = bsl_r(v154, splat(2u32 as u32), v149);
					v157 = cne_r(v155, splat(0u32 as u32));
					v158 = and_r(v50, v157);
					v159 = any(&v158);
					if v159 {
						{ let i = words1(v42); stj_u32(v158, v155, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v163 = orr_r(v49, v158);
						v166 = v163;
						break 'b18;
					} else {
						v166 = v49;
						break 'b18;
					}
				}
				v167 = bic_r(v50, v166);
				v168 = any(&v167);
				if v168 {
					v170 = v55;
					v171 = bic_r(v167, v170);
					v173 = add_r(v72, bsl_r(v171, splat(1u32 as u32), splat(0u32 as u32)));
					v176 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v173, splat(1u32 as u32))));
					{ let i = words1(v30); stj_u32(v167, add_r(v176, mul_r(splat(4u32 as u32), add_r(v74, v144))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v34); stj_u32(v167, bsl_r(v171, add_r(splat(2u32 as u32), v75), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v38); stj_u32(v167, orr_r(v173, R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id018a65996959667(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id021a8de275e7fba(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v22: u32;
	v2 = k;
	v8 = a1.wrapping_add(24u32);
	v11 = (((a0.wrapping_add(((v8 as u64))) as u64)) as *const u32).read_unaligned();
	v13 = (((v11 as i32)) as u32);
	v15 = (v8 & ((18446744073709551608u64 as u32)));
	v17 = v15.wrapping_add(v13.wrapping_mul(8u32));
	v22 = (((a0.wrapping_add(((v17.wrapping_add(a2.wrapping_mul(776u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v22;
}

/// `ch_rules`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id042868f1661f654(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<1, 2>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = i5e2ab2b362a5857c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v25, a0, bsl_r(v35, (lo::<1, 2>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i8860a7c5eeba392a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id049b8827b302248(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), a1, splat(v14 as u32));
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0720b5c5addc329(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37376);
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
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
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(8u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id09e7ac3004a34b1(cx: Cx) {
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
	i1bdd321b5b050e76(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id09e828a7f63bf05(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
					v32 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v12, a1, a2, true);
					v36 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
			v62 = (((v41 as u64)) as *const u32).read_unaligned();
			v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v62 as u32));
			v64 = fla(cx.fp as u64 + 25600, 64);
			cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v2, 64);
			v66 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v68 = lda_u32(add64(v66, splat64(8u64 as u64)), v2);
			v70 = cne_r(v68, splat(0u32 as u32));
			v71 = bic_r(v2, v70);
			v72 = bsl_r(v71, splat(1u32 as u32), splat(0u32 as u32));
			v29 = v72;
			break 'b5;
		} else {
			v27 = i44dc70bd8cb3b7ad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0b0de9c87cdbc5d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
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
		v24 = ic4ce09ef4e4ca123(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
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
								v113 = i1555b3f4dfa66682(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), 1u32, v98);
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

/// `enc_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0b4b7a126d8e2bb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> bool {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v103: bool;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<1>;
	let mut v100: u32;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v103 = true;
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v100 = (words1(v99)[first(&v2)] as u32);
			if ((v100 == 4294967295u32)) {
				v103 = false;
				break 'b3;
			} else {
				ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, v100, v95, 8u32);
				i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v103 = true;
					break 'b3;
				} else {
					ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, v100.wrapping_add(8u32.wrapping_mul(v95)), v96, 8u32);
					i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a1, a2, v96, 1u32, a4, a5, a6, a7);
					v103 = true;
					break 'b3;
				}
			}
		}
	}
	return v103;
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0bd4721d1585bf4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v16: i64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v92: R<1>;
	let mut v121: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v16 = 0i64;
	v18 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v27 = v20.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
	(v29, v30, v31) = (v1, splat(v27 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v54 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v55 = and_r(v29, v54);
				v56 = any(&v55);
				if v56 {
					v60 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v63 = add_r(add_r(splat(v22 as u32), mul_r(v60, splat(v24 as u32))), splat(60u32 as u32));
					v66 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v55, v63), 1);
					v68 = cle_r(v66, a2);
					v69 = and_r(v55, v68);
					v70 = bic_r(v55, v68);
					v71 = bsl_r(v69, v60, v31);
					v72 = bsl_r(v70, v60, v30);
					(v29, v30, v31) = (v55, v72, v71);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = mul_r(v31, splat(128u32 as u32));
			v35 = add_r(v34, splat(128u32 as u32));
			v37 = clt_r(splat(v20 as u32), v35);
			v38 = bic_r(v1, v37);
			v39 = bsl_r(v38, v35, splat(v20 as u32));
			v42 = add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v24 as u32))), splat(60u32 as u32));
			v45 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v1, v42), 1);
			v47 = cgt_r(v34, splat(0u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v47);
			v50 = any(&v48);
			if v50 {
				v76 = ic8bc620d87aeaeea(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v48, a0, a1, sub_r(v34, splat(1u32 as u32)));
				v79 = v76;
				break 'b9;
			} else {
				v79 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v80 = bsl_w(v49, splat64((0i64 as i64) as u64), v79);
		(v82, v83, v84, v85, v86, v87) = (v1, v34, v80, v45, splat(v7 as u32), v11);
		'l10: loop {
			'b15: {
				v88 = any(&v82);
				if v88 {
					v96 = clt_r(v83, v39);
					v97 = and_r(v82, v96);
					v98 = any(&v97);
					if v98 {
						v101 = ic8bc620d87aeaeea(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v97, a0, a1, v83);
						v102 = ceq_r(v83, splat(0u32 as u32));
						v105 = orr_r(v102, ne64(v101, v84));
						v106 = and_r(v97, v105);
						v108 = ceq_r(v85, a2);
						v109 = and_r(v106, v108);
						v110 = bsl_r(v109, v83, v86);
						v111 = orr_r(v87, v109);
						v112 = bic_r(v106, v111);
						v114 = bsl_r(v112, add_r(v85, splat(1u32 as u32)), v85);
						v115 = bic_r(v97, v111);
						v116 = bsl_w(v115, v101, v84);
						v117 = any(&v115);
						if v117 {
							v121 = bsl_r(v115, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83, v84, v85, v86, v87) = (v115, v121, v116, v114, v110, v111);
							continue 'l10;
						} else {
							(v90, v91) = (v111, v110);
							break 'b15;
						}
					} else {
						(v90, v91) = (v87, v86);
						break 'b15;
					}
				} else {
					(v90, v91) = (v87, v86);
					break 'b15;
				}
			}
			v92 = bic_r(v1, v90);
			return bsl_r(v92, v39, v91);
		}
	}
}

/// `ch_derived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0e418ae0d07b043(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(176u64 as u64));
			v17 = lda_u32(v16, v2);
			v19 = ceq_r(v17, splat(4294967295u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				v28 = lda_u32(v16, v21);
				v29 = i5e2ab2b362a5857c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v21, a0, v28);
				(v32, v33, v34, v35) = (v21, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v20);
				'l6: loop {
					'b11: {
						v36 = any(&v32);
						if v36 {
							v44 = clt_r(v33, v29);
							v45 = and_r(v32, v44);
							v46 = any(&v45);
							if v46 {
								'b14: {
									v49 = lda_u32(v16, v45);
									v50 = i1d07d58f4d807848(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, a0, v49, v33);
									v51 = v50;
									v52 = and_r(v45, v51);
									v53 = any(&v52);
									if v53 {
										v56 = lda_u32(v16, v52);
										v57 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v52, a0, v56, v33, splat(2u32 as u32));
										v59 = bsl_r(v52, eq64(v57, a1), v50);
										v62 = v59;
										break 'b14;
									} else {
										v62 = v50;
										break 'b14;
									}
								}
								v63 = v62;
								v64 = and_r(v45, v63);
								v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v34);
								v66 = orr_r(v35, v64);
								v67 = bic_r(v45, v66);
								v68 = any(&v67);
								if v68 {
									v71 = bsl_r(v67, add_r(v33, splat(1u32 as u32)), v33);
									(v32, v33, v34, v35) = (v67, v71, v65, v66);
									continue 'l6;
								} else {
									(v38, v39) = (v66, v65);
									break 'b11;
								}
							} else {
								(v38, v39) = (v35, v34);
								break 'b11;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b11;
						}
					}
					v40 = bic_r(v21, v38);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
					v26 = v41;
					break 'b5;
				}
			} else {
				v26 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v24 = i6c44d27860790a2b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1164ad8e8e2f48e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: bool;
	let mut v28: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v14);
		v17 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v15.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v20 = (v19 != 0u32);
		if v20 {
			v23 = (((v15.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v24 = (v23 == 0u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	'b6: {
		v28 = (v17 == 3u32);
		if v28 {
			v33 = v28;
			break 'b6;
		} else {
			v31 = (v17 == 4u32);
			if v31 {
				v36 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v37 = (v36 != 0u32);
				v33 = v37;
				break 'b6;
			} else {
				v33 = v31;
				break 'b6;
			}
		}
	}
	'b11: {
		if v27 {
			v42 = v33;
			break 'b11;
		} else {
			v42 = v27;
			break 'b11;
		}
	}
	'b14: {
		if v42 {
			v45 = (((v15.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v48 = v45;
			break 'b14;
		} else {
			v48 = 0u32;
			break 'b14;
		}
	}
	return v48;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id122b5d378e86e37(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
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
		v24 = (l64(a0)[first(&v8)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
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
											v130 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, a0, 0u32);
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
																v174 = (words1(v157)[first(&v170)] as u32);
																v175 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, a0, v174);
																v177 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, 0u64, 0u32, v158, v175);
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
													v163 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v162, 0u64, 0u32, v161, 24301u64);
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
										v148 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, 0u64, 0u32, v145);
										v149 = i12f64c1c35bb2240(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, v30, v146, v148);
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
			v35 = i191d0434d3e84bbb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1);
			v37 = v35;
			break 'b4;
		}
	}
	return v37;
}

/// `wv_seeds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id13e494baf48569e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v78: u32;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	'b10: {
		'b5: {
			v10 = k;
			v21 = a2.wrapping_add(352u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v37 = v62;
								break 'b10;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				if v51 {
					'b26: {
						v67 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v21 as u64)) as *const u32).read_unaligned();
						if ((v68 == 1u32)) {
							v74 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
							v77 = v74;
							break 'b26;
						} else {
							v77 = 0u32;
							break 'b26;
						}
					}
					v78 = v67.wrapping_sub(v77);
					v37 = v78;
					break 'b10;
				} else {
					'b29: {
						if ((a4 == 4u32)) {
							v81 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v81 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					}
					if ((v22 != 0u32)) {
						v90 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v92 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v93 = v90.wrapping_mul(v92);
						v37 = v93;
						break 'b10;
					} else {
						v96 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v98 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v99 = v96.wrapping_mul(v98);
						v37 = v99;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id14dd3f02abf6d83(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: u32;
	let mut v47: u8;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: R<1>;
	let mut v57: u32;
	let mut v61: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v82: u64;
	let mut v85: u64;
	let mut v77: u32;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v99: u32;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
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
					(v38, v39, v40, v41, v42, v43, v44) = (v4, v30, v11, v11, v11, v12, 0u64);
					'l11: loop {
						'b15: {
							v47 = (((base_on(&v38, (a0.wrapping_add(((v39 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v48 = (v47 as u32);
							v49 = v48.wrapping_sub(48u32);
							if ((v49 < 10u32)) {
								v61 = if any(&v38) { v49 } else { v40 };
								(v67, v68) = (v61, v41);
								break 'b15;
							} else {
								'b20: {
									v64 = ((v48 | 32u32)).wrapping_sub(97u32);
									if ((v64 < 6u32)) {
										v72 = if any(&v38) { v64.wrapping_add(10u32) } else { v41 };
										v76 = v72;
										break 'b20;
									} else {
										v74 = if any(&v38) { 16u32 } else { v41 };
										v76 = v74;
										break 'b20;
									}
								}
								v77 = if any(&v38) { v76 } else { v40 };
								(v67, v68) = (v77, v76);
								break 'b15;
							}
						}
						'b21: {
							if ((v67 == 16u32)) {
								v79 = if any(&v38) { 4294967295u32 } else { v42 };
								v80 = orr_r(v43, v38);
								(v88, v89, v90) = (v80, v79, v44);
								break 'b21;
							} else {
								v82 = v44.wrapping_mul(16u64);
								v85 = if any(&v38) { v82.wrapping_add(((v67 as u64))) } else { v44 };
								if ((v85 > 4294967295u64)) {
									v94 = if any(&v38) { 4294967295u32 } else { v42 };
									v95 = orr_r(v43, v38);
									(v88, v89, v90) = (v95, v94, v85);
									break 'b21;
								} else {
									(v88, v89, v90) = (v43, v42, v85);
									break 'b21;
								}
							}
						}
						v91 = bic_r(v38, v88);
						v92 = any(&v91);
						if v92 {
							v99 = if any(&v91) { v39.wrapping_add(1u32) } else { v39 };
							if v92 {
								if ((v99 < a2)) {
									(v38, v39, v40, v41, v42, v43, v44) = (v91, v99, v67, v68, v89, v88, v90);
									continue 'l11;
								} else {
									(v52, v53, v54) = (v88, v90, v89);
									break 'b12;
								}
							} else {
								(v52, v53, v54) = (v88, v90, v89);
								break 'b12;
							}
						} else {
							(v52, v53, v54) = (v88, v90, v89);
							break 'b12;
						}
					}
				} else {
					(v52, v53, v54) = (v12, 0u64, v11);
					break 'b12;
				}
			}
			v55 = bic_r(v4, v52);
			v57 = if any(&v55) { ((v53 as u32)) } else { v54 };
			v36 = v57;
			break 'b8;
		}
	}
	return v36;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id159069fb927d55b(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: u8;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v23: u32;
	let mut v30: u8;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: u8;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v26: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, v10, v5);
	'l1: loop {
		'b4: {
			v16 = a0.wrapping_add(51536u64);
			v23 = (((base_on(&v12, (v16.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v13).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v23 > 0u32)) {
				v30 = if any(&v12) { ((v13 as u8)) } else { v14 };
				v31 = orr_r(v15, v12);
				(v34, v35) = (v31, v30);
				break 'b4;
			} else {
				(v34, v35) = (v15, v14);
				break 'b4;
			}
		}
		'b9: {
			v36 = bic_r(v12, v34);
			v37 = any(&v36);
			if v37 {
				v40 = if any(&v36) { v13.wrapping_sub(1u32) } else { v13 };
				if v37 {
					if ((v40 > 0u32)) {
						(v12, v13, v14, v15) = (v36, v40, v35, v34);
						continue 'l1;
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
		v26 = bic_r(v1, v34);
		return (if any(&v26) { 0u8 } else { v35 });
	}
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id199b45ac830ff2e(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64 + 1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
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
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i9a88bce65e9e1bb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1b1004dbcf8e8b4(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
					v31 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v11, a1, a2, false);
					v35 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
			v61 = (((v40 as u64)) as *const u32).read_unaligned();
			v62 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v61 as u32));
			v63 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v64 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v66 = lda_u32(add64(v63, splat64(12u64 as u64)), v2);
			v68 = clt_r(v66, v64);
			v69 = bic_r(v2, v68);
			v70 = bsl_r(v69, splat(0u32 as u32), v64);
			v28 = v70;
			break 'b5;
		} else {
			v26 = i57768333b9a0598b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wv_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1dfe7e98f7fecf9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	'b5: {
		v2 = k;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v2)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v33 = i258f9930af19514b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
			v35 = i258f9930af19514b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
			v39 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v40 = and_r(v39, splat(255u32 as u32));
			v42 = ceq_r(v40, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = eq64(v33, v35);
			v45 = bic_r(v2, v43);
			v46 = any(&v45);
			if v46 {
				v53 = ceq_r(v40, splat(1u32 as u32));
				v54 = and_r(v45, v53);
				v56 = bsl_r(v54, ne64(v33, v35), v44);
				v57 = orr_r(v43, v54);
				v58 = bic_r(v45, v57);
				v59 = any(&v58);
				if v59 {
					v63 = ceq_r(v40, splat(2u32 as u32));
					v64 = and_r(v58, v63);
					v66 = bsl_r(v64, lt64s(v33, v35), v56);
					v67 = orr_r(v57, v64);
					v68 = bic_r(v58, v67);
					v70 = ceq_r(v40, splat(3u32 as u32));
					v71 = and_r(v68, v70);
					v73 = bsl_r(v71, ge64s(v35, v33), v66);
					v74 = orr_r(v67, v71);
					v75 = bic_r(v68, v74);
					v77 = ceq_r(v40, splat(4u32 as u32));
					v78 = and_r(v75, v77);
					v80 = bsl_r(v78, lt64s(v35, v33), v73);
					v81 = orr_r(v74, v78);
					v82 = bic_r(v75, v81);
					v84 = bsl_r(v82, ge64s(v33, v35), v80);
					v50 = v84;
					break 'b5;
				} else {
					v50 = v56;
					break 'b5;
				}
			} else {
				v50 = v44;
				break 'b5;
			}
		} else {
			v48 = i9d9456324ce9248a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, v20, a2, v25, a4, a5);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1fcd42635dfde85(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id23ab7c99e47e544(cx: Cx) {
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
	id9ffdf0d37290a30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

