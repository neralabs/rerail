//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cd62cc209c0bbf9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v58: R<1>;
	'b3: {
		v0 = k;
		v8 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			ib9b709be91b04ab6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v19 = fla(cx.fp as u64 + 7168, 24);
			cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
			break 'b3;
		} else {
			i29e2361250ad808e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v12, a1);
			v23 = fla(cx.fp as u64 + 7168, 24);
			cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v27 = fla(cx.fp as u64 + 817, 56);
		v28 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v28, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v32 = fla(cx.fp as u64 + 816, 56);
		v33 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v34 = v33;
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v38 = cge_r(v9, splat(51u32 as u32));
				v39 = v38;
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v53 = i96690cb969244fb4(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, a0, a1);
					v54 = bsl_r(v40, v53, v38);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v38;
					break 'b9;
				}
			}
			v58 = bsl_r(v35, v57, v33);
			v44 = v58;
			break 'b8;
		} else {
			v44 = v33;
			break 'b8;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v44, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v46 = fla(cx.fp as u64 + 818, 56);
	v48 = i81fd0ed70089fab5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v48, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 3584, 56);
	cpy(at((cx.fp as u64 + 3584), iota(0), 56), at((cx.fp as u64 + 768), iota(0), 56), &v0, 56);
	return ;
}

/// `cache_index_room`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cf63458c37a4e4f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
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
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `phase_ranges`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d211fede7ead361(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: i64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v147: R<1>;
	v3 = k;
	v19 = (l64(a0)[first(&v3)] as u64);
	v21 = eq64(a0, splat64(v19 as u64));
	v22 = bic_r(v3, v21);
	v23 = (l64(a1)[first(&v3)] as u64);
	v25 = eq64(a1, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = orr_r(v22, v26);
	v28 = (l64(a2)[first(&v3)] as u64);
	v30 = eq64(a2, splat64(v28 as u64));
	v31 = bic_r(v3, v30);
	v32 = orr_r(v27, v31);
	v33 = any(&v32);
	if v33 {
		v35 = fla(cx.fp as u64 + 3584, 288);
		cpy(at((cx.fp as u64 + 3584), iota(0), 288), l64(a2), &v3, 288);
		(v40, v41, v42, v43) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v44 = any(&v40);
				if v44 {
					v55 = add64(v35, splat64(12u64 as u64));
					v57 = mul64(cat_w(v42, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v58 = add64(v55, v57);
					v59 = lda_u32(v58, v40);
					v61 = cge_r(v41, v59);
					v62 = and_r(v40, v61);
					v63 = any(&v62);
					if v63 {
						v66 = lda_u32(v58, v62);
						v69 = lda_u32(add64(add64(v35, splat64(24u64 as u64)), v57), v62);
						v72 = bsl_r(v62, add_r(v43, mul_r(v66, v69)), v43);
						v73 = lda_u32(v58, v62);
						v75 = bsl_r(v62, sub_r(v41, v73), v41);
						v77 = bsl_r(v62, add_r(v42, splat(1u32 as u32)), v42);
						(v40, v41, v42, v43) = (v62, v75, v77, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v46 = add64(v35, splat64(24u64 as u64));
			v48 = mul64(cat_w(v42, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v49 = add64(v46, v48);
			v50 = lda_u32(v49, v3);
			v52 = add_r(v43, mul_r(v41, v50));
			v53 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			(v80, v81, v82, v83) = (v3, splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v53 as u64));
			'l9: loop {
				'b14: {
					v84 = any(&v80);
					if v84 {
						v111 = lda_u32(v49, v80);
						v113 = clt_r(v81, v111);
						v114 = and_r(v80, v113);
						v115 = any(&v114);
						if v115 {
							v118 = lda_u64(a1, v114);
							v119 = add64(a1, splat64(16u64 as u64));
							v120 = lda_u32(v119, v114);
							v122 = mul_r(splat(16u32 as u32), add_r(v52, v81));
							v126 = lda_u64(add64(v118, cat_w(add_r(v120, v122), R([vdupq_n_u32(0); 1]))), v114);
							v127 = lda_u64(a1, v114);
							v128 = lda_u32(v119, v114);
							v133 = lda_u64(add64(v127, cat_w(add_r(add_r(v128, v122), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v114);
							v135 = lt64s(v126, v82);
							v136 = bic_r(v114, v135);
							v138 = bsl_w(v114, bsl_w(v136, v82, v126), v82);
							v140 = lt64s(v83, v133);
							v141 = bic_r(v114, v140);
							v143 = bsl_w(v114, bsl_w(v141, v83, v133), v83);
							if v115 {
								v147 = bsl_r(v114, add_r(v81, splat(1u32 as u32)), v81);
								(v80, v81, v82, v83) = (v114, v147, v138, v143);
								continue 'l9;
							} else {
								(v86, v87) = (v138, v143);
								break 'b14;
							}
						} else {
							(v86, v87) = (v82, v83);
							break 'b14;
						}
					} else {
						(v86, v87) = (v82, v83);
						break 'b14;
					}
				}
				v89 = lda_u32(add64(v35, v48), v3);
				v90 = add_r(v89, splat(120u32 as u32));
				v93 = cat_w(and_r(v90, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v96 = lda_u32(add64(a0, cat_w(v90, R([vdupq_n_u32(0); 1]))), v3);
				v100 = lo::<1, 2>(add64(v93, mul64(sx64(v96), splat64((8i64 as i64) as u64))));
				v102 = add_r(v100, mul_r(splat(16u32 as u32), v41));
				sta_u64(add64(a0, cat_w(v102, R([vdupq_n_u32(0); 1]))), v3, v86);
				sta_u64(add64(a0, cat_w(add_r(v102, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3, v87);
				return ;
			}
		}
	} else {
		ia1029895a3cc6c87(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v19, v23, v28, a3);
		return ;
	}
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d25fb969feb1ef1(cx: Cx) {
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
	i281e7828545a737b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d4c8690b18882b1(cx: Cx) {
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
	ie21118e5c95b70f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d4e691953fbe827(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v263: R<2>;
	let mut v264: u64;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v278: R<2>;
	let mut v282: R<2>;
	let mut v275: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: R<2>;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v320: R<2>;
	let mut v321: u64;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: R<2>;
	let mut v335: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 144896);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 216);
				v112 = fla(cx.fp as u64 + 26880, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v66, v69, true);
				v114 = fla(cx.fp as u64 + 147968, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 147968), iota(0), 216), &v99, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v99, 216);
				v117 = fla(cx.fp as u64 + 33792, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20180, 216);
				v122 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v123 = fla(cx.fp as u64 + 35840, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 131072, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 131072, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38144, 104);
				v143 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 128000, 64);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 41472, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 154112, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 154112, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v171 = fla(cx.fp as u64 + 38168, 104);
				v172 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v173 = fla(cx.fp as u64 + 38172, 104);
				v174 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v176 = lda_u32(add64(v170, splat64(36u64 as u64)), v99);
				v178 = cne_r(v176, splat(0u32 as u32));
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, v172, v174);
				v181 = fla(cx.fp as u64 + 20152, 216);
				v182 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
				v183 = ia6639d595628d838(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v182);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v185 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v187 = lda_u32(add64(v185, splat64(4u64 as u64)), v99);
				v190 = clt_r(v80, mul_r(v183, v187));
				v191 = and_r(v99, v190);
				v192 = any(&v191);
				if v192 {
					'b22: {
						v194 = fla(cx.fp as u64 + 45056, 480);
						v195 = (l64(v111)[first(&v191)] as u64);
						v197 = eq64(v111, splat64(v195 as u64));
						v198 = bic_r(v191, v197);
						v200 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v201 = bic_r(v191, v200);
						v202 = orr_r(v198, v201);
						v203 = any(&v202);
						if v203 {
							ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v111, splat64(v140 as u64));
							v216 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v191, 480);
							break 'b22;
						} else {
							ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v195, v140);
							v220 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v191, 480);
							break 'b22;
						}
					}
					i351b9bfe48293279(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v111, splat64(v140 as u64), v194, v80);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v207 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v209 = lda_u32(add64(v207, splat64(0u64 as u64)), v99);
				v211 = clt_r(v80, v209);
				v212 = and_r(v99, v211);
				v213 = any(&v212);
				if v213 {
					ib668906df8d1f269(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v212, v111, v117, splat64(v140 as u64), v80);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v228 = fla(cx.fp as u64 + 60416, 216);
				v229 = any(&v157);
				if v229 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v232 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b28;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v236 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b28;
				}
			}
			'b31: {
				v239 = ld_u32(((cx.fp as u64 + 60416)) as *const u8, iota(0), 216);
				v240 = fla(cx.fp as u64 + 67328, 216);
				if v229 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v243 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b31;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v247 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b31;
				}
			}
			'b36: {
				v251 = ld_u32(((cx.fp as u64 + 67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v252 = add_r(v239, v251);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v254 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v256 = lda_u32(add64(v254, splat64(4u64 as u64)), v99);
				v259 = clt_r(v80, mul_r(v252, v256));
				v260 = and_r(v99, v259);
				v261 = any(&v260);
				if v261 {
					'b37: {
						v263 = fla(cx.fp as u64 + 74240, 480);
						v264 = (l64(v111)[first(&v260)] as u64);
						v266 = eq64(v111, splat64(v264 as u64));
						v267 = bic_r(v260, v266);
						v269 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v270 = bic_r(v260, v269);
						v271 = orr_r(v267, v270);
						v272 = any(&v271);
						if v272 {
							ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, v111, splat64(v140 as u64));
							v278 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v260, 480);
							break 'b37;
						} else {
							ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, v264, v140);
							v282 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v260, 480);
							break 'b37;
						}
					}
					ic4981470be49680c(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, splat64(v140 as u64), v141, v263, v180, v80);
					break 'b36;
				} else {
					break 'b36;
				}
			}
			'b40: {
				v275 = fla(cx.fp as u64 + 89600, 216);
				if v229 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v288 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b40;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v292 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b40;
				}
			}
			'b43: {
				v295 = ld_u32(((cx.fp as u64 + 89600)) as *const u8, iota(0), 216);
				v296 = fla(cx.fp as u64 + 96512, 480);
				v298 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v299 = bic_r(v99, v298);
				v300 = orr_r(v157, v299);
				v301 = any(&v300);
				if v301 {
					ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111, splat64(v140 as u64));
					v304 = fla(cx.fp as u64 + 165376, 480);
					cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v99, 480);
					break 'b43;
				} else {
					ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154, v140);
					v308 = fla(cx.fp as u64 + 165376, 480);
					cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v99, 480);
					break 'b43;
				}
			}
			v312 = ld_u32(((cx.fp as u64 + 96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v316 = clt_r(v80, mul_r(v295, add_r(v312, splat(1u32 as u32))));
			v317 = and_r(v99, v316);
			v318 = any(&v317);
			if v318 {
				'b48: {
					v320 = fla(cx.fp as u64 + 111872, 480);
					v321 = (l64(v111)[first(&v317)] as u64);
					v323 = eq64(v111, splat64(v321 as u64));
					v324 = bic_r(v317, v323);
					v325 = bic_r(v317, v298);
					v326 = orr_r(v324, v325);
					v327 = any(&v326);
					if v327 {
						ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, v111, splat64(v140 as u64));
						v331 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v317, 480);
						break 'b48;
					} else {
						ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, v321, v140);
						v335 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v317, 480);
						break 'b48;
					}
				}
				ide91fa6a091299ed(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, splat64(v140 as u64), v141, v320, v180, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dafc503cdee384a(cx: Cx) {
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
	i6488179404a01d05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9db702c17d04c86a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `fx_hi`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dc485016827809b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dcf271774e251d1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v36: R<1>;
	let mut v50: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v52: R<1>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v90: u64;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = fla(cx.fp as u64 + 6400, 368);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla(cx.fp as u64 + 18176, 368);
	i8b4e31566b9934a6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v20);
	v23 = fla(cx.fp as u64 + 61440, 368);
	cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v3, 368);
	cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v3, 368);
	v26 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = iab75c14131cc0640(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v64, a0, a1, v29, v48);
									v72 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v74 = bsl_r(v64, eq64(v68, v72), v49);
									v75 = bic_r(v64, v30);
									v76 = any(&v75);
									if v76 {
										v80 = bsl_r(v75, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v75, v80, v74);
										continue 'l7;
									} else {
										v52 = v74;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 1]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v83 = i8460bc86b7be3116(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v58, a0, a1, v29, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v83)))[last(&v58)] as u32));
								v86 = a3.wrapping_add(4u64);
								v87 = i8460bc86b7be3116(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v58, a0, a1, v29, 5u32);
								(((v86 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v87)))[last(&v58)] as u32));
								v90 = a3.wrapping_add(8u64);
								v91 = i8460bc86b7be3116(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v58, a0, a1, v29, 6u32);
								(((v90 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v91)))[last(&v58)] as u32));
								v94 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v95 = orr_r(v30, v58);
								(v98, v99) = (v95, v94);
								break 'b17;
							} else {
								(v98, v99) = (v30, v31);
								break 'b17;
							}
						}
						v100 = bic_r(v41, v98);
						v101 = any(&v100);
						if v101 {
							v103 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v100, v18);
							v104 = bsl_r(v100, v103, v29);
							(v28, v29, v30, v31) = (v100, v104, v98, v99);
							continue 'l1;
						} else {
							(v34, v35) = (v98, v99);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e253753ce15622d(cx: Cx) {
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
	i1d998bf494c55260(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e284c4703ccf786(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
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
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e6ad3312675170f(cx: Cx) {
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
	i942a50415eff4487(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e73e10269ec79ab(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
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
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 3328), iota(0), 16), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpy(at((cx.fp as u64 + 1024), iota(0), 16), at((cx.fp as u64 + 4096), iota(0), 16), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v0, 16);
	return ;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8955a00d9091ad(cx: Cx, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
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
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e9dcfc9885bd09f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f0616013a4dd112(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u64;
	let mut v59: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v109: u32;
	let mut v90: u32;
	let mut v95: u32;
	let mut v113: u32;
	let mut v117: u64;
	let mut v120: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v134: u64;
	let mut v139: u32;
	let mut v140: bool;
	let mut v154: R<1>;
	let mut v151: u32;
	let mut v152: bool;
	let mut v145: u32;
	let mut v146: bool;
	let mut v155: bool;
	let mut v163: R<1>;
	let mut v159: u32;
	let mut v161: R<1>;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u32;
	let mut v171: u32;
	let mut v165: i32;
	let mut v167: R<1>;
	let mut v193: u32;
	let mut v196: u32;
	let mut v197: u32;
	let mut v198: u32;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v624: u64;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v628: u64;
	let mut v629: u32;
	let mut v630: i64;
	let mut v634: i64;
	let mut v632: i64;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v636: u64;
	let mut v638: u32;
	let mut v641: u64;
	let mut v644: u64;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v264: R<2>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v282: R<1>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v289: u32;
	let mut v291: R<2>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v424: u32;
	let mut v431: u32;
	let mut v426: u32;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v350: R<1>;
	let mut v351: u32;
	let mut v479: u32;
	let mut v441: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: u32;
	let mut v480: bool;
	let mut v446: bool;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v405: u32;
	let mut v380: R<2>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v389: R<2>;
	let mut v393: u32;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v396: u32;
	let mut v397: u32;
	let mut v488: R<1>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v448: R<1>;
	let mut v449: u32;
	let mut v400: u64;
	let mut v401: u32;
	let mut v403: u32;
	let mut v490: u32;
	let mut v497: u32;
	let mut v492: u32;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v474: R<1>;
	let mut v416: u32;
	let mut v498: u32;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v544: R<2>;
	let mut v545: u64;
	let mut v546: u32;
	let mut v547: R<2>;
	let mut v552: R<1>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v561: R<1>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<1>;
	let mut v570: R<1>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v579: R<1>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v588: R<1>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<1>;
	let mut v597: R<1>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<1>;
	let mut v606: R<1>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v507: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v615: R<2>;
	let mut v616: R<1>;
	let mut v617: u32;
	let mut v618: u32;
	let mut v619: u32;
	let mut v512: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v514: R<1>;
	let mut v515: u32;
	let mut v534: R<1>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v59 = 0u32;
		v66 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = (cx.fp as u64 + 16896);
	v104 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v106 = (cx.fp as u64 + 52736);
	{ let f = [(v106 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v104 as u64) as *mut u8, 176); }
	{ let f = [(v104 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v103 as u64) as *mut u8, 176); }
	v109 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v100);
	if ((v109 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v113 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v109);
			v117 = v17.wrapping_add((((v109.wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
			v120 = v18.wrapping_add(((v109.wrapping_mul(v68) as u64)));
			v126 = ((v109.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v127 = v20.wrapping_add(v126);
			v128 = v21.wrapping_add(v126);
			v129 = v100.wrapping_sub(v113);
			v131 = ceq_r(v101, splat(0u32 as u32));
			v132 = any(&v131);
			if v132 {
				'b17: {
					v134 = v49.wrapping_add(0u64);
					v139 = (((v127.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v140 = (v129 >= v139);
					if v140 {
						v154 = splat(if v140 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v151 = (((v128.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v152 = (v151 != 0u32);
							if v152 {
								v163 = splat(if v152 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v159 = (((v128.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v161 = bsl_r(v131, splat(if ((v159 != 0u32)) { u32::MAX } else { 0 }), splat(if v152 { u32::MAX } else { 0 }));
								v163 = v161;
								break 'b24;
							}
						}
						v165 = (words1(and_r(v163, splat(1)))[first(&v131)] as i32);
						v167 = bsl_r(v131, splat(if ((v165 != 0)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
						v154 = v167;
						break 'b17;
					}
				}
				'b27: {
					v155 = (words1(v154)[first(&v131)] != 0);
					if v155 {
						v171 = 1u32;
						break 'b27;
					} else {
						v171 = 0u32;
						break 'b27;
					}
				}
				(((v134 as u64)) as *mut u32).write_unaligned(v171);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v145 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v146 = (v145 != 0u32);
		if v146 {
			return;
		} else {
			'b28: {
				v175 = (cx.fp as u64 + 29184);
				{ let f = [(v120 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v175 as u64) as *mut u8, 24); }
				v178 = (((v117.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v103, v178);
				v181 = (((v117.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v103, v181);
				v183 = (((v175 as u64)) as *const u64).read_unaligned();
				v184 = (v183 as u32);
				v186 = (((v179.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v188 = (((v179.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v186 < v188)) {
					v193 = v186;
					break 'b28;
				} else {
					v193 = v188;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v193)) {
					(v196, v197, v198, v199) = (0u32, 4294967295u32, 0u32, 0u32);
					'l31: loop {
						'b37: {
							v200 = add_r(splat(v196 as u32), v101);
							v201 = clt_r(v200, splat(v193 as u32));
							v202 = v201;
							v203 = any(&v202);
							if v203 {
								v217 = (((v179.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v218 = mul_r(splat(4u32 as u32), v200);
								v223 = ld_u32((0u64.wrapping_add((v217 as u64)).wrapping_add((v179 as u64))) as *const u8, ix_on(v202, v218), 1);
								v225 = bsl_r(v202, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v223.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v201);
								v228 = v225;
								break 'b37;
							} else {
								v228 = v201;
								break 'b37;
							}
						}
						'b43: {
							v229 = v228;
							v230 = any(&v229);
							if v230 {
								v232 = (cx.fp as u64 + 29196);
								v233 = (((v232 as u64)) as *const u32).read_unaligned();
								v234 = fla(cx.fp as u64 + 32256, 12);
								v235 = i33c07812ce5f550b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v229, splat64(v103 as u64), v184, v179, v200, v233, v234);
								v236 = bsl_r(v229, v235, splat(if false { u32::MAX } else { 0 }));
								v237 = (cx.fp as u64 + 29200);
								v238 = (((v237 as u64)) as *const u32).read_unaligned();
								v239 = fla(cx.fp as u64 + 32768, 12);
								v240 = i33c07812ce5f550b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v229, splat64(v103 as u64), v184, v179, v200, v238, v239);
								v242 = bsl_r(v229, and_r(v240, v236), splat(if false { u32::MAX } else { 0 }));
								v243 = (cx.fp as u64 + 29204);
								v244 = (((v243 as u64)) as *const u32).read_unaligned();
								v245 = fla(cx.fp as u64 + 33280, 12);
								v246 = i33c07812ce5f550b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v229, splat64(v103 as u64), v184, v179, v200, v244, v245);
								v248 = bsl_r(v229, and_r(v246, v242), splat(if false { u32::MAX } else { 0 }));
								v251 = v248;
								break 'b43;
							} else {
								v251 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v252 = fla(cx.fp as u64 + 34304, 8);
							v253 = v251;
							v254 = bic_r(v15, v253);
							v255 = bsl_r(v254, splat(0u32 as u32), splat(1u32 as u32));
							v256 = and_r(v101, splat(7));
							v257 = R(core::array::from_fn(|r| vshlq_u32(v101.0[r], vdupq_n_s32(-3))));
							v258 = v102.checked_div(8u32).unwrap_or(0);
							v259 = (v258 <= 1u32);
							if v259 {
								v261 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v266, v267) = (v255, 1u32);
								'l46: loop {
									v268 = { let v = words1(v266); let l = words1(splat(v267 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v269 = iota(cx.lid0 % 32);
									v271 = cge_r(v269, splat(v267 as u32));
									v272 = bic_r(v15, v271);
									v273 = bsl_r(v272, v266, v268);
									v275 = cge_r(v256, splat(v267 as u32));
									v277 = bsl_r(v275, add_r(v266, v273), v266);
									v278 = v267.wrapping_shl(1u32 as u32);
									if ((v278 < 8u32)) {
										(v266, v267) = (v277, v278);
										continue 'l46;
									} else {
										v282 = { let v = words1(v277); let l = words1(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v282; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
										v284 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v277, v255), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v287 = fla(cx.fp as u64 + 37636, 8);
										v288 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
										v289 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v289 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v291 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										break 'b52;
									}
								}
							} else {
								v264 = fla(cx.fp as u64 + 37888, 4);
								(v304, v305) = (v255, 1u32);
								'l47: loop {
									v306 = { let v = words1(v304); let l = words1(splat(v305 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v307 = iota(cx.lid0 % 32);
									v309 = cge_r(v307, splat(v305 as u32));
									v310 = bic_r(v15, v309);
									v311 = bsl_r(v310, v304, v306);
									v313 = cge_r(v256, splat(v305 as u32));
									v315 = bsl_r(v313, add_r(v304, v311), v304);
									v316 = v305.wrapping_shl(1u32 as u32);
									if ((v316 < 8u32)) {
										(v304, v305) = (v315, v316);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<1> = v315; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
											v322 = ceq_r(v256, splat(7u32 as u32));
											v323 = any(&v322);
											if v323 {
												v327 = add64(splat64(v49 as u64), mul64(cat_w(v257, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v328 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(v257); stj_u32(v322, v328, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v258 <= 8u32)) {
												v336 = clt_r(v256, splat(v258 as u32));
												v337 = bic_r(v15, v336);
												v341 = ld_u32(base_on(&v336, 0u64.wrapping_add((v49 as u64))), ix_on(v336, v256), 4);
												v342 = bsl_r(v337, splat(0u32 as u32), v341);
												(v350, v351) = (v342, 1u32);
												'l66: loop {
													v352 = { let v = words1(v350); let l = words1(splat(v351 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v354 = cge_r(v307, splat(v351 as u32));
													v355 = bic_r(v15, v354);
													v356 = bsl_r(v355, v350, v352);
													v358 = cge_r(v256, splat(v351 as u32));
													v360 = bsl_r(v358, add_r(v350, v356), v350);
													v361 = v351.wrapping_shl(1u32 as u32);
													if ((v361 < 8u32)) {
														(v350, v351) = (v360, v361);
														continue 'l66;
													} else {
														v365 = fla(cx.fp as u64 + 37632, 8);
														v366 = sub_r(v360, v342);
														v368 = { let v = words1(v366); let l = words1(and_r(v257, splat(7u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v369 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v368, v369), v255), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v373 = fla(cx.fp as u64 + 37636, 8);
														v374 = { let v = words1(v360); let l = words1(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v374, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v132 {
														'b83: {
															if v132 {
																if ((0u32 < v258)) {
																	(v396, v397) = (0u32, 0u32);
																	'l88: loop {
																		v400 = v49.wrapping_add((((v396 as u64)).wrapping_mul(4u64)));
																		v401 = (((v400 as u64)) as *const u32).read_unaligned();
																		(((v400 as u64)) as *mut u32).write_unaligned(v397);
																		v403 = v397.wrapping_add(v401);
																		if v132 {
																			v416 = v396.wrapping_add(1u32);
																			if v132 {
																				if ((v416 < v258)) {
																					(v396, v397) = (v416, v403);
																					continue 'l88;
																				} else {
																					v405 = v403;
																					break 'b83;
																				}
																			} else {
																				v405 = v403;
																				break 'b83;
																			}
																		} else {
																			v405 = v403;
																			break 'b83;
																		}
																	}
																} else {
																	v405 = 0u32;
																	break 'b83;
																}
															} else {
																v405 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v258 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v405);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v380 = fla(cx.fp as u64 + 37632, 8);
												v384 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v257, 4);
												v385 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v384, v385), v255), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v389 = fla(cx.fp as u64 + 37636, 8);
												v393 = (((v49.wrapping_add((((v258 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v393 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b80;
											}
										}
										v346 = fla(cx.fp as u64 + 37632, 8);
										v347 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v294 = fla(cx.fp as u64 + 38912, 8);
							v295 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
							v300 = and_r(v228, ceq_r(v251, R([vdupq_n_u32(0); 1])));
							v301 = bic_r(v15, v300);
							v302 = bsl_r(v301, splat(4294967295u32 as u32), v200);
							if v259 {
								v424 = { let v = words1(v302); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v431 = v424;
								break 'b58;
							} else {
								'b65: {
									v426 = { let v = words1(v302); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v428 = ceq_r(v256, splat(0u32 as u32));
									v429 = any(&v428);
									if v429 {
										{ let i = words1(v257); stj_u32(v428, splat(v426 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v441 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v444, v445) = (v15, v256);
								'l70: loop {
									'b87: {
										v446 = any(&v444);
										if v446 {
											v453 = clt_r(v445, splat(v258 as u32));
											v454 = and_r(v444, v453);
											v455 = any(&v454);
											if v455 {
												v460 = add64(splat64(v49 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v461 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v454, v445), 4);
												v462 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v464 = clt_r(v461, v462);
												v465 = and_r(v454, v464);
												v466 = bic_r(v454, v464);
												v467 = ld_u32(base_on(&v465, 0u64.wrapping_add((v49 as u64))), ix_on(v465, v445), 4);
												v468 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stj_u32(v454, bsl_r(v466, v468, v467), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v455 {
													v474 = bsl_r(v454, add_r(v445, splat(8u32 as u32)), v445);
													(v444, v445) = (v454, v474);
													continue 'l70;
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
									v448 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v449 = { let v = words1(v448); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v431 = v449;
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v431 < v197)) {
								v479 = v431;
								break 'b69;
							} else {
								v479 = v197;
								break 'b69;
							}
						}
						'b84: {
							v480 = any(&v253);
							if v480 {
								v482 = fla(cx.fp as u64 + 33288, 12);
								v483 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v484 = R(core::array::from_fn(|r| vshlq_u32(v483.0[r], vdupq_n_s32(-3))));
								v487 = v484;
								break 'b84;
							} else {
								v487 = splat(v59 as u32);
								break 'b84;
							}
						}
						'b95: {
							v488 = bsl_r(v254, splat(0u32 as u32), v487);
							if v259 {
								v490 = { let v = words1(v488); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v497 = v490;
								break 'b95;
							} else {
								'b102: {
									v492 = { let v = words1(v488); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v494 = ceq_r(v256, splat(0u32 as u32));
									v495 = any(&v494);
									if v495 {
										{ let i = words1(v257); stj_u32(v494, splat(v492 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v507 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v510, v511) = (v15, v256);
								'l106: loop {
									'b113: {
										v512 = any(&v510);
										if v512 {
											v519 = clt_r(v511, splat(v258 as u32));
											v520 = and_r(v510, v519);
											v521 = any(&v520);
											if v521 {
												v527 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v520, v511), 4);
												v528 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stj_u32(v520, add_r(v528, v527), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v521 {
													v534 = bsl_r(v520, add_r(v511, splat(8u32 as u32)), v511);
													(v510, v511) = (v520, v534);
													continue 'l106;
												} else {
													break 'b113;
												}
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									}
									v514 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v515 = { let v = words1(v514); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v497 = v515;
									break 'b95;
								}
							}
						}
						'b105: {
							v498 = v198.wrapping_add(v497);
							if v480 {
								v537 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v539 = mul_r(splat(8u32 as u32), add_r(splat(v199 as u32), v537));
								v542 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(0u32 as u32))));
								v544 = add64(splat64(v182 as u64), cat_w(v542, R([vdupq_n_u32(0); 1])));
								v545 = (cx.fp as u64 + 29192);
								v546 = (((v545 as u64)) as *const u32).read_unaligned();
								v547 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v253, v179, v200, v546);
								{ let i = words1(v542); stj_u64(v253, v547, |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v552 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(1u32 as u32))));
								v554 = add64(splat64(v182 as u64), cat_w(v552, R([vdupq_n_u32(0); 1])));
								v555 = fla(cx.fp as u64 + 32256, 12);
								v556 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words1(v552); stj_u64(v253, cat_w(v556, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v561 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(2u32 as u32))));
								v563 = add64(splat64(v182 as u64), cat_w(v561, R([vdupq_n_u32(0); 1])));
								v564 = fla(cx.fp as u64 + 32768, 12);
								v565 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words1(v561); stj_u64(v253, cat_w(v565, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v570 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(3u32 as u32))));
								v572 = add64(splat64(v182 as u64), cat_w(v570, R([vdupq_n_u32(0); 1])));
								v573 = fla(cx.fp as u64 + 33280, 12);
								v574 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words1(v570); stj_u64(v253, cat_w(v574, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v579 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(4u32 as u32))));
								v581 = add64(splat64(v182 as u64), cat_w(v579, R([vdupq_n_u32(0); 1])));
								v582 = fla(cx.fp as u64 + 32260, 12);
								v583 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words1(v579); stj_u64(v253, cat_w(v583, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v588 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(5u32 as u32))));
								v590 = add64(splat64(v182 as u64), cat_w(v588, R([vdupq_n_u32(0); 1])));
								v591 = fla(cx.fp as u64 + 32264, 12);
								v592 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words1(v588); stj_u64(v253, cat_w(v592, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v597 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(6u32 as u32))));
								v599 = add64(splat64(v182 as u64), cat_w(v597, R([vdupq_n_u32(0); 1])));
								v600 = fla(cx.fp as u64 + 32772, 12);
								v601 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words1(v597); stj_u64(v253, cat_w(v601, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v606 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(7u32 as u32))));
								v608 = add64(splat64(v182 as u64), cat_w(v606, R([vdupq_n_u32(0); 1])));
								v609 = fla(cx.fp as u64 + 32776, 12);
								v610 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words1(v606); stj_u64(v253, cat_w(v610, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v615 = fla(cx.fp as u64 + 34308, 8);
						v616 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v617 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v618 = v199.wrapping_add(v617);
						v619 = v196.wrapping_add(v102);
						if ((v619 < v193)) {
							(v196, v197, v198, v199) = (v619, v479, v498, v618);
							continue 'l31;
						} else {
							(v205, v206, v207) = (v479, v618, v498);
							break 'b32;
						}
					}
				} else {
					(v205, v206, v207) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v210 = cne_r(v101, splat(0u32 as u32));
			v211 = bic_r(v15, v210);
			v212 = any(&v211);
			if v212 {
				'b42: {
					v624 = v182.wrapping_add(336u64);
					if ((v205 != 4294967295u32)) {
						v628 = (cx.fp as u64 + 29192);
						v629 = (((v628 as u64)) as *const u32).read_unaligned();
						v630 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v211, v179, v205, v629);
						v634 = v630;
						break 'b42;
					} else {
						v632 = (9223372036854775808u64 as i64);
						v634 = v632;
						break 'b42;
					}
				}
				(((v624 as u64)) as *mut i64).write_unaligned(v634);
				v636 = v182.wrapping_add(320u64);
				v638 = 32u32.wrapping_add(64u32.wrapping_mul(v206));
				(((v636 as u64)) as *mut u64).write_unaligned(((v638 as u64)));
				v641 = v182.wrapping_add(328u64);
				(((v641 as u64)) as *mut u64).write_unaligned(((v206 as u64)));
				v644 = v182.wrapping_add(344u64);
				(((v644 as u64)) as *mut u64).write_unaligned(((v207 as u64)));
				(((v128.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v638);
				return;
			} else {
				return;
			}
		}
	}
}

/// `enc_sample`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f3d9986db145e8b(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: i64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v97: u32;
	let mut v98: u32;
	let mut v99: bool;
	let mut v104: u32;
	let mut v240: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v94: u32;
	let mut v111: u32;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v181: u64;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: u64;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v202: u64;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: u64;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v227: u32;
	let mut v230: u32;
	let mut v235: u32;
	'b4: {
		v2 = k;
		v27 = add64(a0, splat64(248u64 as u64));
		v28 = lda_u64(v27, v2);
		v29 = fla(cx.fp as u64 + 12800, 88);
		v30 = (cx.fp as u64 + 15616);
		v31 = (l64(v28)[first(&v2)] as u64);
		if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v31, a4);
		v33 = (cx.fp as u64 + 29696);
		{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v30 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12800), iota(0), 88), [(v30 as u64); 8], &v2, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 12808, 88);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v2, splat64(v38 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 12816, 88);
		v41 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v2, v41, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = add64(v29, splat64(40u64 as u64));
		v44 = (cx.fp as u64 + 26112);
		(((v44 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v47 = (cx.fp as u64 + 26120);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (cx.fp as u64 + 26624);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v51 = (cx.fp as u64 + 18432);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v51 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v51 as u64); 8], &v2, 16);
		v54 = add64(v29, splat64(56u64 as u64));
		(((v44 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v58 = (cx.fp as u64 + 18944);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v58 as u64); 8], &v2, 16);
		v61 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v63 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v65 = fla(cx.fp as u64 + 12884, 88);
		v66 = i12eebd1f670b9aec(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words1(iota(0)); stj_u32(v2, splat(v66 as u32), |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < a3)) {
			v70 = 0u32;
			'l3: loop {
				'b9: {
					v71 = v70.checked_div(128u32).unwrap_or(0);
					v72 = any(&v2);
					if v72 {
						'b10: {
							v97 = v71.wrapping_mul(128u32);
							v98 = v70.wrapping_add(256u32);
							v99 = (v98 < a3);
							if v99 {
								v104 = v98;
								break 'b10;
							} else {
								v104 = a3;
								break 'b10;
							}
						}
						if ((v97 < v104)) {
							v80 = v71;
							'l17: loop {
								'b22: {
									v81 = fla(cx.fp as u64 + 26112, 104);
									cpy(at((cx.fp as u64 + 26112), iota(0), 104), l64(v27), &v2, 104);
									v83 = fla(cx.fp as u64 + 26148, 104);
									v84 = ld_u32(((cx.fp as u64 + 26148)) as *const u8, iota(0), 104);
									v85 = fla(cx.fp as u64 + 26200, 104);
									v86 = ld_u32(((cx.fp as u64 + 26200)) as *const u8, iota(0), 104);
									v92 = add_r(v84, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v86), splat(v80 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
									v94 = a3.wrapping_sub(v80.wrapping_mul(128u32));
									if ((128u32 < v94)) {
										v111 = 128u32;
										break 'b22;
									} else {
										v111 = v94;
										break 'b22;
									}
								}
								'b25: {
									v114 = lda_u64(add64(v28, cat_w(v92, R([vdupq_n_u32(0); 1]))), v2);
									v118 = lda_u64(add64(v28, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									v119 = fla(cx.fp as u64 + 20992, 16);
									v123 = lda_u64(add64(v28, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v123, |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v125 = fla(cx.fp as u64 + 21000, 16);
									v129 = lda_u64(add64(v28, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v129, |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v131 = fla(cx.fp as u64 + 21504, 16);
									v135 = lda_u64(add64(v28, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v135, |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v137 = fla(cx.fp as u64 + 21512, 16);
									v141 = lda_u64(add64(v28, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v141, |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v143 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									v145 = lt64s(v114, v143);
									v146 = bic_r(v2, v145);
									v147 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									{ let i = words1(iota(0)); stj_u64(v2, bsl_w(v146, v147, v114), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v150 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									v152 = lt64s(v150, v118);
									v153 = bic_r(v2, v152);
									v154 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									{ let i = words1(iota(0)); stj_u64(v2, bsl_w(v153, v154, v118), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v157 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									v159 = lt64s(v157, v114);
									v160 = bic_r(v2, v159);
									v161 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									{ let i = words1(iota(0)); stj_u64(v2, bsl_w(v160, v161, v114), |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v164 = fla(cx.fp as u64 + 22016, 16);
									v165 = (l64(v43)[first(&v2)] as u64);
									v167 = eq64(v43, splat64(v165 as u64));
									v168 = bic_r(v2, v167);
									v169 = (l64(v119)[first(&v2)] as u64);
									v171 = eq64(v119, splat64(v169 as u64));
									v172 = bic_r(v2, v171);
									v173 = orr_r(v168, v172);
									v174 = any(&v173);
									if v174 {
										ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, v119);
										v177 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b25;
									} else {
										i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v165, v169);
										v181 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), [(v181 as u64); 8], &v2, 16);
										break 'b25;
									}
								}
								'b28: {
									cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 22016), iota(0), 16), &v2, 16);
									v185 = fla(cx.fp as u64 + 22528, 16);
									v186 = (l64(v54)[first(&v2)] as u64);
									v188 = eq64(v54, splat64(v186 as u64));
									v189 = bic_r(v2, v188);
									v190 = (l64(v131)[first(&v2)] as u64);
									v192 = eq64(v131, splat64(v190 as u64));
									v193 = bic_r(v2, v192);
									v194 = orr_r(v189, v193);
									v195 = any(&v194);
									if v195 {
										i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, v131);
										v198 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b28;
									} else {
										i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v186, v190);
										v202 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), [(v202 as u64); 8], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22528), iota(0), 16), &v2, 16);
								v209 = lda_u32(add64(v28, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
								v210 = and_r(v209, splat(65535u32 as u32));
								v211 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u32(v2, add_r(v211, v210), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v214 = (v111 as u64);
								v215 = v118;
								v217 = sub64(v215, v114);
								v218 = { let w0 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
								v222 = mul64(splat64(v214 as u64), cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v218))), R([vdupq_n_u32(0); 1])));
								v223 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u64(v2, add64(v223, v222), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								if v72 {
									v227 = v80.wrapping_add(1u32);
									if v72 {
										'b35: {
											v230 = v227.wrapping_mul(128u32);
											if v99 {
												v235 = v98;
												break 'b35;
											} else {
												v235 = a3;
												break 'b35;
											}
										}
										if ((v230 < v235)) {
											v80 = v227;
											continue 'l17;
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
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				if v72 {
					v240 = v70.wrapping_add(2048u32);
					if v72 {
						if ((v240 < a3)) {
							v70 = v240;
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
	v74 = fla(cx.fp as u64 + 23040, 88);
	cpy(at((cx.fp as u64 + 23040), iota(0), 88), at((cx.fp as u64 + 12800), iota(0), 88), &v2, 88);
	return ;
}

