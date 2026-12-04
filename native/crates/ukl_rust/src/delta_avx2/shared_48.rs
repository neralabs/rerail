//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8460bc86b7be3116(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i3b6c58ed0a3f3cdf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i847e40f1bae1ff25(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i2ef1f73a0ba3769e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i52fb688ab0f84e24(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i59f5e79edb5aefeb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i847f5323ee25cdee(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b5: {
		v3 = k;
		v12 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v13 = id3d4437db440b77e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if ((v12 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = i52fde9814d58a8cf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v17, a3, a4, v12);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33) = (v17, a1, splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v34 = any(&v30);
					if v34 {
						v40 = cne_r(v31, a2);
						v41 = and_r(v30, v40);
						v42 = any(&v41);
						if v42 {
							v45 = fla(cx.fp as u64 + 9472, 80);
							v46 = fla(cx.fp as u64 + 12032, 80);
							if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, a0, v31);
							v48 = fla(cx.fp as u64 + 24064, 80);
							cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 24064), iota(0), 80), &v41, 80);
							cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 12032), iota(0), 80), &v41, 80);
							v51 = i831ba447d61a64b3(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, v45, splat64(a3 as u64), v28, a4);
							v52 = v51;
							v53 = and_r(v41, v52);
							v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v32);
							v55 = orr_r(v33, v53);
							v56 = bic_r(v41, v55);
							v57 = fla(cx.fp as u64 + 9524, 80);
							v58 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 80);
							v59 = bsl_r(v56, v58, v31);
							(v30, v31, v32, v33) = (v56, v59, v54, v55);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v36 = bic_r(v17, v33);
				v37 = bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v37;
				break 'b5;
			}
		} else {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v23;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84c91b8e411d7368(cx: Cx) {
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
	i74a37fb8003c3c7a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `named_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84da2ea715b22bc7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	'b4: {
		v0 = k;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a3)[first(&v0)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla(cx.fp as u64 + 7424, 12);
			zro(at((cx.fp as u64 + 7424), iota(0), 12), &v0, 12);
			v33 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 7428, 12);
			v37 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v37, |j| (((cx.fp as u64 + 7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 7432, 12);
			v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			(v48, v49) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b8: {
					v50 = any(&v0);
					if v50 {
						v52 = 0u32;
						'l7: loop {
							v53 = fla(cx.fp as u64 + 8448, 32);
							v55 = ((v52 as u64)).wrapping_mul(8u64);
							v56 = add64(v53, splat64(v55 as u64));
							v57 = lda_u64(a1, v0);
							v58 = lo::<1, 2>(v57);
							v60 = ((v48 as u64)).wrapping_mul(4u64);
							v62 = ld_u32(((cx.fp as u64 + 7424).wrapping_add((v60 as u64))) as *const u8, iota(0), 12);
							v64 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v58, a2, add_r(v62, splat(v52 as u32)));
							{ let i = words1(iota(0)); stj_u64(v0, v64, |j| (((cx.fp as u64 + 8448).wrapping_add((v55 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v50 {
								v79 = v52.wrapping_add(1u32);
								if v50 {
									if ((v79 < 4u32)) {
										v52 = v79;
										continue 'l7;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				}
				'b15: {
					v68 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
					v69 = lo::<1, 2>(v68);
					v70 = fla(cx.fp as u64 + 8448, 32);
					v71 = fla(cx.fp as u64 + 9472, 12);
					v72 = i10c3fe55207c5acb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v69, v70, v71);
					v73 = v72;
					v74 = and_r(v0, v73);
					v75 = any(&v74);
					if v75 {
						v89 = bsl_r(v74, orr_r(v49, splat(1u32.wrapping_shl(v48 as u32) as u32)), v49);
						v92 = add64(a3, splat64((((v48 as u64)).wrapping_mul(4u64)) as u64));
						v93 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 12);
						sta_u32(v92, v74, v93);
						v97 = v89;
						break 'b15;
					} else {
						v97 = v49;
						break 'b15;
					}
				}
				if v50 {
					v99 = v48.wrapping_add(1u32);
					if v50 {
						if ((v99 < 3u32)) {
							(v48, v49) = (v99, v97);
							continue 'l3;
						} else {
							v46 = v97;
							break 'b4;
						}
					} else {
						v46 = v97;
						break 'b4;
					}
				} else {
					v46 = v97;
					break 'b4;
				}
			}
		} else {
			v44 = i187847e34fb7b7dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2, v23);
			v46 = v44;
			break 'b4;
		}
	}
	return v46;
}

/// `wv_match_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84f9814236d78464(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v59: R<1>;
	let mut v65: bool;
	let mut v60: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v16 = i5aa7b638b0cb4cd4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = lo::<1, 2>(v16);
		v19 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v21 = ceq_r(v19, splat(1u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = ceq_r(v19, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v36 = (((a1.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v37 = bsl_r(v28, splat(v36 as u32), splat(1u32 as u32));
					v38 = orr_r(v22, v28);
					(v41, v42) = (v38, v37);
					break 'b6;
				} else {
					(v41, v42) = (v22, splat(1u32 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v23, v41);
			v44 = any(&v43);
			if v44 {
				'b12: {
					v47 = ceq_r(v19, splat(2u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v52 = a1.wrapping_add(8u64);
						v53 = (((v52 as u64)) as *const u64).read_unaligned();
						v54 = a1.wrapping_add(32u64);
						v55 = (((v52 as u64)) as *const u64).read_unaligned();
						v56 = i9006433d3ff736fd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v48, v53, v54, v55, v17);
						(v62, v63, v64) = (v48, v56, splat(0u32 as u32));
						'l11: loop {
							v65 = any(&v62);
							if v65 {
								v68 = cne_r(v63, splat(4294967295u32 as u32));
								v69 = and_r(v62, v68);
								v70 = any(&v69);
								if v70 {
									v74 = bsl_r(v69, add_r(v64, splat(1u32 as u32)), v64);
									v75 = bic_r(v69, v41);
									v76 = any(&v75);
									if v76 {
										v79 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v75, splat64(a1 as u64), v17, v63);
										v80 = bsl_r(v75, v79, v63);
										(v62, v63, v64) = (v75, v80, v74);
										continue 'l11;
									} else {
										v59 = v74;
										break 'b12;
									}
								} else {
									v59 = v64;
									break 'b12;
								}
							} else {
								v59 = v64;
								break 'b12;
							}
						}
					} else {
						v59 = splat(0u32 as u32);
						break 'b12;
					}
				}
				v60 = bsl_r(v43, v59, v42);
				v32 = v60;
				break 'b5;
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(1u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85031a5a620e0048(cx: Cx) {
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
	i9caf7acaada99423(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85264d9bb10e4ae8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v130: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v132: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i13534b90398b1d89(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = id361c4f06d74fd9e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = if0a3fd1da431a65b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v60, v64, a2);
						v67 = bsl_r(v60, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla(cx.fp as u64 + 8448, 368);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla(cx.fp as u64 + 20224, 368);
						v85 = (l64(a0)[first(&v75)] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75)] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							i6e39a740dfaa670c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, a0, v80, v81, a2, v83);
							v98 = fla(cx.fp as u64 + 52224, 368);
							cpy(at((cx.fp as u64 + 20224), iota(0), 368), at((cx.fp as u64 + 52224), iota(0), 368), &v75, 368);
							break 'b16;
						} else {
							iac71bd9b08e5dfb0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, v85, v80, v89, a2, v83);
							v102 = fla(cx.fp as u64 + 52224, 368);
							cpy(at((cx.fp as u64 + 20224), iota(0), 368), at((cx.fp as u64 + 52224), iota(0), 368), &v75, 368);
							break 'b16;
						}
					}
					cpy(at((cx.fp as u64 + 8448), iota(0), 368), at((cx.fp as u64 + 20224), iota(0), 368), &v75, 368);
					v106 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(v128, v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v145, add64(v78, splat64(184u64 as u64)), v109, v128);
													v151 = lda_u64(a1, v145);
													v152 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v145, v151, a2, v128);
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v160 = bsl_r(v155, add_r(v128, splat(1u32 as u32)), v128);
														(v127, v128, v129) = (v155, v160, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v163 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v138, v78);
											v164 = bsl_r(v138, v163, v109);
											(v108, v109, v110, v111) = (v138, v164, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = idc16518d1aca6818(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `row_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i853532a8046c457c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v6);
			'l3: loop {
				'b9: {
					v32 = any(&v28);
					if v32 {
						v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v28);
						v42 = clt_r(v29, v40);
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							v48 = lda_u64(add64(a0, splat64(24u64 as u64)), v43);
							v51 = lda_u8(add64(v48, cat_w(v29, R([vdupq_n_u32(0); 1]))), v43);
							v52 = v51;
							v53 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, a1, v52);
							v54 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a2, a3, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = bsl_r(v57, lt64s(v53, v54), v30);
							v60 = orr_r(v31, v57);
							v61 = bic_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v66 = bsl_r(v61, add_r(v29, splat(1u32 as u32)), v29);
								(v28, v29, v30, v31) = (v61, v66, v59, v60);
								continue 'l3;
							} else {
								(v34, v35) = (v60, v59);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v1, v34);
				v37 = bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
				v26 = v37;
				break 'b4;
			}
		} else {
			v24 = ie8a8a8efbf02a5f9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, v16, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `po_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i854027821178f7c6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: u64) {
	let mut v8: R<1>;
	let mut v16: R<1>;
	let mut v31: u32;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: u64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: u64;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v205: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v332: bool;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v334: R<1>;
	let mut v250: u32;
	let mut v360: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v251: bool;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v379: R<1>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	v8 = k;
	v16 = R([vdupq_n_u32(0); 1]);
	v31 = 0u32;
	v41 = (l64(a0)[first(&v8)] as u64);
	v43 = eq64(a0, splat64(v41 as u64));
	v44 = bic_r(v8, v43);
	v45 = (l64(a1)[first(&v8)] as u64);
	v47 = eq64(a1, splat64(v45 as u64));
	v48 = bic_r(v8, v47);
	v49 = orr_r(v44, v48);
	v50 = (l64(a2)[first(&v8)] as u64);
	v52 = eq64(a2, splat64(v50 as u64));
	v53 = bic_r(v8, v52);
	v54 = orr_r(v49, v53);
	v55 = (l64(a3)[first(&v8)] as u64);
	v57 = eq64(a3, splat64(v55 as u64));
	v58 = bic_r(v8, v57);
	v59 = orr_r(v54, v58);
	v60 = (l64(a4)[first(&v8)] as u64);
	v62 = eq64(a4, splat64(v60 as u64));
	v63 = bic_r(v8, v62);
	v64 = orr_r(v59, v63);
	v65 = any(&v64);
	if v65 {
		'b5: {
			v68 = lda_u32(add64(a1, splat64(488u64 as u64)), v8);
			v73 = lda_u32(add64(a1, cat_w(add_r(v68, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v8);
			v75 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
			v79 = lda_u32(add64(a1, cat_w(add_r(v73, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v83 = lda_u32(add64(a1, cat_w(add_r(v73, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v87 = lda_u32(add64(a1, cat_w(add_r(v73, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v91 = lda_u32(add64(a1, cat_w(add_r(v73, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v94 = add64(a2, cat_w(add_r(v75, splat(416u32 as u32)), R([vdupq_n_u32(0); 1])));
			v95 = lda_u32(v94, v8);
			sta_u32(v94, v8, splat(0u32 as u32));
			v97 = ceq_r(v83, splat(0u32 as u32));
			v98 = v97;
			v99 = bic_r(v8, v98);
			v105 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v87)), splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
			v108 = orr_r(v97, cne_r(v105, splat(0u32 as u32)));
			v109 = and_r(v8, v108);
			v110 = any(&v109);
			if v110 {
				sta_u32(add64(a2, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v109, splat(0u32 as u32));
				v120 = v109;
				break 'b5;
			} else {
				v120 = v16;
				break 'b5;
			}
		}
		v121 = bic_r(v8, v120);
		v122 = any(&v121);
		if v122 {
			'b10: {
				v124 = fla(cx.fp as u64 + 10240, 64);
				v125 = fla(cx.fp as u64 + 12288, 64);
				v126 = (l64(a0)[first(&v121)] as u64);
				v128 = eq64(a0, splat64(v126 as u64));
				v129 = bic_r(v121, v128);
				v130 = (l64(a1)[first(&v121)] as u64);
				v132 = eq64(a1, splat64(v130 as u64));
				v133 = bic_r(v121, v132);
				v134 = orr_r(v129, v133);
				v135 = (l64(a3)[first(&v121)] as u64);
				v137 = eq64(a3, splat64(v135 as u64));
				v138 = bic_r(v121, v137);
				v139 = orr_r(v134, v138);
				v140 = (l64(a2)[first(&v121)] as u64);
				v142 = eq64(a2, splat64(v140 as u64));
				v143 = bic_r(v121, v142);
				v144 = orr_r(v139, v143);
				v145 = any(&v144);
				if v145 {
					ief40c81cef7e2e66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a1, a3, a2, a5, v73);
					v149 = fla(cx.fp as u64 + 31232, 64);
					cpy(at((cx.fp as u64 + 12288), iota(0), 64), at((cx.fp as u64 + 31232), iota(0), 64), &v121, 64);
					break 'b10;
				} else {
					i7dc7f62417ab835b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, v126, v130, v135, v140, a5, v73);
					v153 = fla(cx.fp as u64 + 31232, 64);
					cpy(at((cx.fp as u64 + 12288), iota(0), 64), at((cx.fp as u64 + 31232), iota(0), 64), &v121, 64);
					break 'b10;
				}
			}
			'b13: {
				cpy(at((cx.fp as u64 + 10240), iota(0), 64), at((cx.fp as u64 + 12288), iota(0), 64), &v121, 64);
				v158 = ceq_r(v79, splat(4294967295u32 as u32));
				v159 = bic_r(v121, v158);
				v162 = bsl_w(v159, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v79, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
				v166 = lda_u32(add64(a2, cat_w(add_r(v75, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v121);
				v167 = cat_w(v166, R([vdupq_n_u32(0); 1]));
				v169 = eq64(v167, splat64(0u64 as u64));
				v170 = and_r(v121, v169);
				v171 = bsl_w(v170, splat64(1u64 as u64), v167);
				v172 = fla(cx.fp as u64 + 14848, 8);
				{ let i = words1(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v174 = fla(cx.fp as u64 + 15104, 8);
				{ let i = words1(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v176 = fla(cx.fp as u64 + 15360, 8);
				{ let i = words1(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v178 = fla(cx.fp as u64 + 15616, 8);
				{ let i = words1(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v180 = fla(cx.fp as u64 + 16128, 4);
				{ let i = words1(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v182 = fla(cx.fp as u64 + 16384, 4);
				{ let i = words1(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v184 = fla(cx.fp as u64 + 16640, 4);
				{ let i = words1(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v186 = fla(cx.fp as u64 + 16896, 4);
				{ let i = words1(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v188 = fla(cx.fp as u64 + 17152, 4);
				{ let i = words1(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v190 = fla(cx.fp as u64 + 17408, 4);
				{ let i = words1(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v192 = fla(cx.fp as u64 + 17664, 4);
				{ let i = words1(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v194 = fla(cx.fp as u64 + 17920, 4);
				{ let i = words1(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if ((a6 != 0u64)) {
					ia9104343f87fee9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a2, v75, a6, a5);
					v205 = splat(4u32 as u32);
					break 'b13;
				} else {
					'b17: {
						v200 = i41476622d1f26f19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, v124, v162, splat(0u32 as u32), v174, v188, a2, false, v182);
						v201 = v200;
						v202 = and_r(v121, v201);
						v203 = any(&v202);
						if v203 {
							v233 = i41476622d1f26f19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v202, a0, v124, v162, splat(1u32 as u32), v176, v190, a2, false, v184);
							v234 = bsl_r(v202, v233, v200);
							v237 = v234;
							break 'b17;
						} else {
							v237 = v200;
							break 'b17;
						}
					}
					'b25: {
						v238 = ceq_r(v200, R([vdupq_n_u32(0); 1]));
						v241 = orr_r(v238, ceq_r(v237, R([vdupq_n_u32(0); 1])));
						v242 = and_r(v121, v241);
						v243 = bic_r(v121, v241);
						v244 = any(&v242);
						if v244 {
							i56b135f7d90b358b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v242, a2, v75);
							{ let i = words1(iota(0)); stj_u64(v242, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v250 = 3u32;
							break 'b25;
						} else {
							v250 = v31;
							break 'b25;
						}
					}
					v251 = any(&v243);
					if v251 {
						'b35: {
							v253 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 17408)) as *const u32).add(8 * r))));
							v254 = ld64n((cx.fp as u64 + 15360) as u64);
							v255 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 17152)) as *const u32).add(8 * r))));
							v256 = ld64n((cx.fp as u64 + 15104) as u64);
							v257 = clt_r(v253, v255);
							v258 = ceq_r(v253, v255);
							v262 = orr_r(v257, and_r(v258, lt64(v254, v256)));
							v263 = bic_r(v243, v262);
							v264 = bsl_r(v263, splat(0u32 as u32), splat(1u32 as u32));
							v265 = and_r(v243, v262);
							v266 = ld64n((cx.fp as u64 + 15360) as u64);
							v267 = ld64n((cx.fp as u64 + 15104) as u64);
							v268 = bsl_w(v263, v267, v266);
							v269 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 17408)) as *const u32).add(8 * r))));
							v270 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 17152)) as *const u32).add(8 * r))));
							v271 = bsl_r(v263, v270, v269);
							v273 = bsl_r(v243, bsl_r(v263, splat(1u32 as u32), splat(2u32 as u32)), splat(v250 as u32));
							v274 = ceq_r(v95, splat(2u32 as u32));
							v275 = v274;
							v276 = bic_r(v243, v275);
							v277 = any(&v276);
							if v277 {
								v280 = ld64n((cx.fp as u64 + 15360) as u64);
								v282 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v276, shr64(v280, (16u64 as u32) % 64), v171);
								v284 = bsl_r(v276, ge64(v282, splat64(250u64 as u64)), v274);
								v287 = v284;
								break 'b35;
							} else {
								v287 = v274;
								break 'b35;
							}
						}
						'b38: {
							v288 = v287;
							v289 = and_r(v243, v288);
							v290 = any(&v289);
							if v290 {
								v294 = i6f901d0e8ba64484(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v289, a0, v124, v162, a4, add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), a2);
								v295 = bsl_r(v289, v294, v287);
								v298 = v295;
								break 'b38;
							} else {
								v298 = v287;
								break 'b38;
							}
						}
						'b41: {
							v299 = v298;
							v300 = and_r(v243, v299);
							v301 = any(&v300);
							if v301 {
								v303 = i41476622d1f26f19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v300, a0, v124, v162, splat(2u32 as u32), v178, v192, a2, false, v186);
								v304 = bsl_r(v300, v303, v298);
								v307 = v304;
								break 'b41;
							} else {
								v307 = v298;
								break 'b41;
							}
						}
						'b44: {
							v308 = v307;
							v309 = and_r(v243, v308);
							v310 = any(&v309);
							if v310 {
								v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 17664)) as *const u32).add(8 * r))));
								v313 = ld64n((cx.fp as u64 + 15616) as u64);
								v314 = clt_r(v312, v271);
								v315 = ceq_r(v312, v271);
								v319 = bsl_r(v309, orr_r(v314, and_r(v315, lt64(v313, v268))), v307);
								v322 = v319;
								break 'b44;
							} else {
								v322 = v307;
								break 'b44;
							}
						}
						v323 = v322;
						v324 = and_r(v243, v323);
						v325 = bsl_r(v324, splat(2u32 as u32), v264);
						v326 = bsl_r(v324, splat(5u32 as u32), v273);
						v327 = i41476622d1f26f19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v243, a0, v124, v162, v325, v172, v194, a2, true, v180);
						v205 = v326;
						break 'b13;
					} else {
						v205 = splat(v250 as u32);
						break 'b13;
					}
				}
			}
			v208 = add64(a2, cat_w(add_r(v75, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
			v209 = ld64n((cx.fp as u64 + 14848) as u64);
			sta_u64(v208, v121, shr64(v209, (16u64 as u32) % 64));
			v214 = add64(a2, cat_w(add_r(v75, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v215 = ld64n((cx.fp as u64 + 15104) as u64);
			sta_u64(v214, v121, shr64(v215, (16u64 as u32) % 64));
			v220 = add64(a2, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u32(v220, v121, v205);
			v224 = add64(a2, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
			v225 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 16128)) as *const u32).add(8 * r))));
			sta_u32(v224, v121, v225);
			v229 = add64(a1, cat_w(add_r(v73, splat(44u32 as u32)), R([vdupq_n_u32(0); 1])));
			v230 = lda_u32(v229, v121);
			v231 = add_r(v73, splat(48u32 as u32));
			(v329, v330, v331) = (v121, splat(0u32 as u32), v231);
			'l16: loop {
				'b24: {
					v332 = any(&v329);
					if v332 {
						v350 = lda_u32(add64(a1, cat_w(add_r(v73, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v329);
						v352 = clt_r(v330, v350);
						v353 = and_r(v329, v352);
						v354 = any(&v353);
						if v354 {
							v360 = lda_u32(add64(a1, cat_w(add_r(v331, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v353);
							v365 = bsl_r(v353, add_r(v331, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v360)))), v331);
							v366 = bic_r(v353, v120);
							v367 = any(&v366);
							if v367 {
								v371 = bsl_r(v366, add_r(v330, splat(1u32 as u32)), v330);
								(v329, v330, v331) = (v366, v371, v365);
								continue 'l16;
							} else {
								v334 = v365;
								break 'b24;
							}
						} else {
							v334 = v331;
							break 'b24;
						}
					} else {
						v334 = v331;
						break 'b24;
					}
				}
				'b32: {
					v337 = add64(a1, cat_w(add_r(v334, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
					v338 = lda_u32(v337, v121);
					v339 = and_r(v338, splat(16777216u32 as u32));
					v340 = add_r(v75, splat(24u32 as u32));
					v341 = ifb864e6bce4b85ee(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a1, v87, v91, v73, a2, v340, true);
					v343 = cne_r(v341, splat(0u32 as u32));
					v344 = and_r(v121, v343);
					v345 = any(&v344);
					if v345 {
						v374 = ifb864e6bce4b85ee(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v344, a0, a1, v87, v91, v73, a2, v340, false);
						sta_u32(v220, v344, splat(3u32 as u32));
						break 'b32;
					} else {
						break 'b32;
					}
				}
				sta_u32(v229, v121, v230);
				v379 = lda_u32(v337, v121);
				sta_u32(v337, v121, orr_r(v379, v339));
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia9f6d1342fd95cd6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v41, v45, v50, v55, v60, a5, a6);
		return ;
	}
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i858d6bd3e9e4465c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v7 = (v6 == 4294967295u32);
		if v7 {
			v13 = splat(if v7 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v10 = ieb4cda8709f7e807(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, v6);
			v11 = cge_r(a1, v10);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = if64bc9b1407db3af(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v6, a1);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 1])), v13);
			v23 = v20;
			break 'b6;
		} else {
			v23 = v13;
			break 'b6;
		}
	}
	v24 = v23;
	v25 = and_r(v0, v24);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, a1, splat(4294967295u32 as u32));
}

/// `kill_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8591b76a8d6fe300(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v92: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v11 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v17 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(a2, mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i02dd7dc3aa4626dc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v92 = bsl_r(v39, add_r(v31, splat(a4 as u32)), v31);
						(v30, v31, v32) = (v39, v92, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8593f613543eb333(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i60f958b85ced6964(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `sk_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i859720ac13c9c060(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64) -> R<1> {
	let mut v8: R<1>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v71: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v103: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v198: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v213: bool;
	let mut v205: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v181: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v422: u64;
	let mut v427: R<1>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v281: bool;
	let mut v273: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v257: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v326: R<2>;
	let mut v350: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v383: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v403: R<2>;
	let mut v388: R<2>;
	'b5: {
		v8 = k;
		v24 = fla(cx.fp as u64 + 1024, 24);
		{ let i = words1(iota(0)); stj_u64(v8, splat64(a0 as u64), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1032, 24);
		{ let i = words1(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v28 = fla(cx.fp as u64 + 1036, 24);
		{ let i = words1(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64 + 1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 1040, 24);
		{ let i = words1(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v32 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v24);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				v41 = v40;
				v42 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<1, 2>(eor_r(v83, sub64(R([vdupq_n_u32(0); 2]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 2]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
			v105 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 1]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, splat64(0u64 as u64), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(v146, v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v162 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v181 = bsl_w(v176, add64(v146, splat64(1u64 as u64)), v146);
											(v145, v146, v147, v148) = (v176, v181, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v185 = ceq_r(v41, splat(1u32 as u32));
							v186 = and_r(v126, v185);
							v187 = bic_r(v126, v185);
							v188 = any(&v186);
							if v188 {
								v198 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v186, v24);
								(v207, v208, v209, v210, v211, v212) = (v186, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v213 = any(&v207);
										if v213 {
											v222 = lt64(v208, v104);
											v223 = v222;
											v224 = and_r(v207, v223);
											v225 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v227 = and_r(v222, v225);
											v228 = and_r(v207, v227);
											v229 = any(&v228);
											if v229 {
												'b62: {
													v232 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v228, v24);
													v234 = bsl_w(v228, add64(v209, v232), v209);
													v235 = lt64(splat64(0u64 as u64), v208);
													v237 = and_r(v235, eq64(v232, splat64(0u64 as u64)));
													v240 = orr_r(v237, ge64(v234, splat64(4096u64 as u64)));
													v241 = and_r(v228, v240);
													v242 = bsl_r(v241, splat(if false { u32::MAX } else { 0 }), v210);
													v243 = orr_r(v211, v241);
													v244 = bic_r(v228, v243);
													v245 = any(&v244);
													if v245 {
														v248 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v244, v24);
														v251 = bsl_w(v244, add64(v212, mul64(v248, v248)), v212);
														v254 = v251;
														break 'b62;
													} else {
														v254 = v212;
														break 'b62;
													}
												}
												if v245 {
													v257 = bsl_w(v244, add64(v208, splat64(1u64 as u64)), v208);
													(v207, v208, v209, v210, v211, v212) = (v244, v257, v234, v242, v243, v254);
													continue 'l41;
												} else {
													(v215, v216, v217) = (v243, v242, v254);
													break 'b55;
												}
											} else {
												(v215, v216, v217) = (v211, v210, v212);
												break 'b55;
											}
										} else {
											(v215, v216, v217) = (v211, v210, v212);
											break 'b55;
										}
									}
									v218 = bic_r(v186, v215);
									v220 = bsl_w(v218, v104, v140);
									(v201, v202, v203, v204) = (v216, v215, v220, v217);
									break 'b42;
								}
							} else {
								(v201, v202, v203, v204) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v205 = any(&v187);
						if v205 {
							'b61: {
								v261 = ceq_r(v41, splat(2u32 as u32));
								v262 = and_r(v187, v261);
								v263 = bic_r(v187, v261);
								v264 = any(&v262);
								if v264 {
									(v275, v276, v277, v278, v279, v280) = (v262, splat64(0u64 as u64), v201, v202, v203, v204);
									'l60: loop {
										'b71: {
											v281 = any(&v275);
											if v281 {
												v294 = lt64(v276, v104);
												v295 = v294;
												v296 = and_r(v275, v295);
												v297 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v299 = and_r(v294, v297);
												v300 = and_r(v275, v299);
												v301 = any(&v300);
												if v301 {
													v304 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v300, v24);
													v305 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v300, v24);
													v307 = ge64(v304, splat64(4294967296u64 as u64));
													v308 = and_r(v300, v307);
													v309 = bsl_r(v308, splat(if false { u32::MAX } else { 0 }), v277);
													v310 = orr_r(v278, v308);
													v311 = bic_r(v300, v310);
													v313 = lt64(splat64(0u64 as u64), v305);
													v314 = and_r(v311, v313);
													v318 = bsl_w(v314, add64(v279, splat64(1u64 as u64)), v279);
													v321 = bsl_w(v314, add64(v280, mul64(v305, v305)), v280);
													v322 = any(&v311);
													if v322 {
														v326 = bsl_w(v311, add64(v276, splat64(1u64 as u64)), v276);
														(v275, v276, v277, v278, v279, v280) = (v311, v326, v309, v310, v318, v321);
														continue 'l60;
													} else {
														(v283, v284, v285, v286) = (v310, v309, v318, v321);
														break 'b71;
													}
												} else {
													(v283, v284, v285, v286) = (v278, v277, v279, v280);
													break 'b71;
												}
											} else {
												(v283, v284, v285, v286) = (v278, v277, v279, v280);
												break 'b71;
											}
										}
										v287 = bic_r(v262, v283);
										v289 = lt64(splat64(1024u64 as u64), v104);
										v290 = and_r(v287, v289);
										v291 = bsl_r(v290, splat(if false { u32::MAX } else { 0 }), v284);
										v292 = orr_r(v283, v290);
										(v269, v270, v271, v272) = (v291, v292, v285, v286);
										break 'b61;
									}
								} else {
									(v269, v270, v271, v272) = (v201, v202, v203, v204);
									break 'b61;
								}
							}
							v273 = any(&v263);
							if v273 {
								'b77: {
									v330 = ceq_r(v41, splat(3u32 as u32));
									v331 = and_r(v263, v330);
									v332 = bic_r(v263, v330);
									v333 = any(&v331);
									if v333 {
										(v345, v346, v347, v348, v349) = (v331, splat64(0u64 as u64), splat64(0u64 as u64), v269, v270);
										'l76: loop {
											'b82: {
												v350 = any(&v345);
												if v350 {
													v357 = lt64(v346, v104);
													v358 = v357;
													v359 = and_r(v345, v358);
													v360 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v362 = and_r(v357, v360);
													v363 = and_r(v345, v362);
													v364 = any(&v363);
													if v364 {
														'b87: {
															v367 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v363, v24);
															v369 = bsl_w(v363, add64(v347, v367), v347);
															v370 = lt64(splat64(0u64 as u64), v346);
															v372 = and_r(v370, eq64(v367, splat64(0u64 as u64)));
															v375 = orr_r(v372, ge64(v369, splat64(8192u64 as u64)));
															v376 = and_r(v363, v375);
															v377 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v348);
															v378 = orr_r(v349, v376);
															v379 = bic_r(v363, v378);
															v380 = any(&v379);
															if v380 {
																v383 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v379, v24);
																break 'b87;
															} else {
																break 'b87;
															}
														}
														if v380 {
															v388 = bsl_w(v379, add64(v346, splat64(1u64 as u64)), v346);
															(v345, v346, v347, v348, v349) = (v379, v388, v369, v377, v378);
															continue 'l76;
														} else {
															(v352, v353) = (v378, v377);
															break 'b82;
														}
													} else {
														(v352, v353) = (v349, v348);
														break 'b82;
													}
												} else {
													(v352, v353) = (v349, v348);
													break 'b82;
												}
											}
											v354 = bic_r(v331, v352);
											v355 = any(&v354);
											if v355 {
												v391 = i36df1c0ebde9b4ca(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v354, v66, v67, v42);
												v393 = bsl_w(v354, v391, v271);
												v394 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v354, v42, v42);
												v396 = lt64(v103, v42);
												v397 = bic_r(v354, v396);
												v399 = lt64(v394, v103);
												v400 = bic_r(v397, v399);
												v403 = bsl_w(v354, bsl_w(v397, bsl_w(v400, v103, v394), v42), v272);
												(v338, v339, v340, v341) = (v353, v352, v393, v403);
												break 'b77;
											} else {
												(v338, v339, v340, v341) = (v353, v352, v271, v272);
												break 'b77;
											}
										}
									} else {
										(v338, v339, v340, v341) = (v269, v270, v271, v272);
										break 'b77;
									}
								}
								v342 = bsl_r(v332, splat(if false { u32::MAX } else { 0 }), v338);
								v343 = orr_r(v339, v332);
								(v191, v192, v193, v194) = (v343, v342, v340, v341);
								break 'b38;
							} else {
								(v191, v192, v193, v194) = (v270, v269, v271, v272);
								break 'b38;
							}
						} else {
							(v191, v192, v193, v194) = (v202, v201, v203, v204);
							break 'b38;
						}
					} else {
						(v191, v192, v193, v194) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v195 = bic_r(v110, v191);
				v196 = any(&v195);
				if v196 {
					v406 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v407 = ceq_r(v406, R([vdupq_n_u32(0); 1]));
					v408 = v407;
					v409 = bic_r(v195, v408);
					v410 = ld_u32(((cx.fp as u64 + 1032)) as *const u8, iota(0), 24);
					v413 = orr_r(v407, cne_r(v410, a2));
					v414 = and_r(v195, v413);
					v415 = bsl_r(v414, splat(if false { u32::MAX } else { 0 }), v192);
					v416 = orr_r(v191, v414);
					v417 = bic_r(v195, v416);
					v418 = any(&v417);
					if v418 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v42)[last(&v417)] as u64));
						v422 = a3.wrapping_add(8u64);
						(((v422 as u64)) as *mut u64).write_unaligned((l64(v193)[last(&v417)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v194)[last(&v417)] as u64));
						v427 = bsl_r(v417, splat(if true { u32::MAX } else { 0 }), v415);
						v45 = v427;
						break 'b5;
					} else {
						v45 = v415;
						break 'b5;
					}
				} else {
					v45 = v192;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `wv_fits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85ab7ce3712b9f15(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v21 = (l64(a0)[first(&v2)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = (l64(a1)[first(&v2)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a3)[first(&v2)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v41 = and_r(v40, splat(255u32 as u32));
			v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v46 = iae424fd3f518e375(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v41, a6);
			v48 = ceq_r(v46, R([vdupq_n_u32(0); 1]));
			v49 = and_r(v2, v48);
			v50 = bic_r(v2, v49);
			v51 = any(&v50);
			if v51 {
				(v59, v60, v61, v62) = (v50, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l6: loop {
					'b11: {
						v63 = any(&v59);
						if v63 {
							v71 = clt_r(v60, v45);
							v72 = and_r(v59, v71);
							v73 = any(&v72);
							if v73 {
								'b14: {
									v79 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v60))));
									v81 = add64(a0, cat_w(v79, R([vdupq_n_u32(0); 1])));
									v82 = lda_u32(v81, v72);
									v84 = ceq_r(v82, splat(3u32 as u32));
									v85 = and_r(v72, v84);
									v86 = any(&v85);
									if v86 {
										v89 = ib5cbe0d6059f9fb9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, v60);
										v93 = lda_u32(add64(a0, cat_w(add_r(v79, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v85);
										v96 = ib5cbe0d6059f9fb9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v98 = ne64(v89, v96);
										v99 = and_r(v85, v98);
										v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v61);
										v101 = orr_r(v62, v99);
										v102 = bic_r(v85, v101);
										(v105, v106, v107) = (v102, v101, v100);
										break 'b14;
									} else {
										(v105, v106, v107) = (v10, v62, v61);
										break 'b14;
									}
								}
								'b19: {
									v108 = bic_r(v72, v105);
									v109 = bic_r(v108, v106);
									v110 = any(&v109);
									if v110 {
										'b20: {
											v112 = lda_u32(v81, v109);
											v113 = ceq_r(v112, splat(2u32 as u32));
											v115 = orr_r(v113, ceq_r(v112, splat(4u32 as u32)));
											v117 = orr_r(v115, ceq_r(v112, splat(5u32 as u32)));
											v118 = v117;
											v119 = and_r(v109, v118);
											v120 = any(&v119);
											if v120 {
												v128 = ib5cbe0d6059f9fb9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, v41, a6, v60);
												v129 = if04377861b8b9fc8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, a3, a4, v79);
												v131 = bsl_r(v119, ne64(v128, v129), v117);
												v134 = v131;
												break 'b20;
											} else {
												v134 = v117;
												break 'b20;
											}
										}
										v135 = v134;
										v136 = and_r(v109, v135);
										v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v107);
										v138 = orr_r(v106, v136);
										(v123, v124) = (v138, v137);
										break 'b19;
									} else {
										(v123, v124) = (v106, v107);
										break 'b19;
									}
								}
								v125 = bic_r(v72, v123);
								v126 = any(&v125);
								if v126 {
									v141 = bsl_r(v125, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62) = (v125, v141, v124, v123);
									continue 'l6;
								} else {
									(v65, v66) = (v123, v124);
									break 'b11;
								}
							} else {
								(v65, v66) = (v62, v61);
								break 'b11;
							}
						} else {
							(v65, v66) = (v62, v61);
							break 'b11;
						}
					}
					v67 = bic_r(v50, v65);
					v68 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
					v55 = v68;
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = i646e2748c7d5ffc7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2, v30, a4, a5, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85cba30b8a56661a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v43: u32;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v167: R<1>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v163: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v43 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66) = (v60, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v67 = any(&v65);
				if v67 {
					v71 = clt_r(v66, splat(v45 as u32));
					v72 = and_r(v65, v71);
					v73 = any(&v72);
					if v73 {
						'b13: {
							v79 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v81 = mul64(cat_w(v79, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v82 = add64(splat64(a4 as u64), v81);
							v83 = add64(splat64(a5 as u64), v81);
							v86 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v87 = add64(v82, splat64(v86 as u64));
							v88 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))) as *const u8, ix_on(v72, v79), 4);
							v89 = ceq_r(v88, splat(0u32 as u32));
							v90 = v89;
							v91 = bic_r(v72, v90);
							v92 = any(&v91);
							if v92 {
								v96 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v91, v79), 4);
								v97 = cne_r(v96, splat(0u32 as u32));
								v98 = v97;
								v99 = bic_r(v91, v98);
								v101 = ld_u32(base_on(&v99, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v99, v79), 4);
								v104 = bsl_r(v91, orr_r(v97, cne_r(v101, splat(0u32 as u32))), v89);
								v107 = v104;
								break 'b13;
							} else {
								v107 = v89;
								break 'b13;
							}
						}
						'b16: {
							v108 = v107;
							v109 = and_r(v72, v108);
							v110 = any(&v109);
							if v110 {
								v112 = (l64(v82)[first(&v109)] as u64);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v112, a3, 0u32);
								v116 = v109;
								break 'b16;
							} else {
								v116 = v35;
								break 'b16;
							}
						}
						'b21: {
							v117 = bic_r(v72, v116);
							v118 = bic_r(v117, v59);
							v119 = any(&v118);
							if v119 {
								'b22: {
									v124 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v127 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v128 = (l64(v124)[first(&v118)] as u64);
									v129 = (l64(v127)[first(&v118)] as u64);
									v130 = (l64(v82)[first(&v118)] as u64);
									v131 = (l64(v83)[first(&v118)] as u64);
									v132 = ib1750e701fd960ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v51, v128, v129, a3, v130, v131);
									v133 = v132;
									v134 = bic_r(v118, v133);
									{ let i = words1(v79); stj_u32(v118, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v137 = and_r(v118, v133);
									v138 = any(&v137);
									if v138 {
										v146 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v147 = add64(v82, splat64(v146 as u64));
										v148 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v137, v79), 4);
										{ let i = words1(v79); stj_u32(v137, add_r(v148, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v138 {
										v154 = (l64(v124)[first(&v137)] as u64);
										v155 = (l64(v127)[first(&v137)] as u64);
										v156 = (l64(v82)[first(&v137)] as u64);
										v157 = (l64(v83)[first(&v137)] as u64);
										v158 = ief3097be4cacf543(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v51, v154, v155, a3, v156, v157);
										v161 = v158;
										break 'b27;
									} else {
										v161 = splat(v43 as u32);
										break 'b27;
									}
								}
								v163 = (words1(bsl_r(v134, splat(0u32 as u32), v161))[first(&v118)] as u32);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v130, a3, v163);
								break 'b21;
							} else {
								break 'b21;
							}
						}
						v141 = bic_r(v72, v59);
						v142 = any(&v141);
						if v142 {
							v167 = bsl_r(v141, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v141, v167);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			if v61 {
				i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wv_terms_from`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85cff4f838442132(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: bool;
	let mut v48: bool;
	let mut v50: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v60: bool;
	let mut v63: u32;
	let mut v66: u32;
	v5 = k;
	v15 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v16 = (v15 == 1u32);
	(v18, v19) = (0u32, true);
	'l1: loop {
		'b4: {
			v21 = 384u32.wrapping_add(8u32.wrapping_mul(v18));
			v24 = (((a1.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
			if v16 {
				v34 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
				v37 = v34;
				break 'b4;
			} else {
				v37 = 0u32;
				break 'b4;
			}
		}
		'b7: {
			v38 = v24.wrapping_add(v37);
			v42 = (((a1.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 < v42)) {
				v47 = false;
				break 'b7;
			} else {
				v47 = v19;
				break 'b7;
			}
		}
		'b12: {
			v48 = any(&v5);
			if v48 {
				v50 = v18.wrapping_add(1u32);
				if v48 {
					if ((v50 < 8u32)) {
						(v18, v19) = (v50, v47);
						continue 'l1;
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
		'b17: {
			v27 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			if v28 {
				v60 = v28;
				break 'b17;
			} else {
				v60 = v47;
				break 'b17;
			}
		}
		'b20: {
			if v60 {
				v63 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
				v66 = v63;
				break 'b20;
			} else {
				v66 = 0u32;
				break 'b20;
			}
		}
		return v66;
	}
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85eb4c1bf2c7f1cc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85f440adcbae90b3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i861fe7743936779b(cx: Cx) {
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
	i89ed3accec6910e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i862537cc68cb9a89(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	v0 = k;
	v13 = fla(cx.fp as u64 + 7936, 216);
	cpy(at((cx.fp as u64 + 7936), iota(0), 216), l64(a0), &v0, 176);
	v15 = fla(cx.fp as u64 + 8112, 216);
	v16 = lda_u64(a1, v0);
	v18 = eq64(v16, splat64(18446744073709551615u64 as u64));
	v19 = bic_r(v0, v18);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v19, (lo::<1, 2>(v16)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8112)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 8116, 216);
	v25 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v27 = eq64(v25, splat64(18446744073709551615u64 as u64));
	v28 = bic_r(v0, v27);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v28, (lo::<1, 2>(v25)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8116)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 8120, 216);
	v34 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v36 = eq64(v34, splat64(18446744073709551615u64 as u64));
	v37 = bic_r(v0, v36);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v37, (lo::<1, 2>(v34)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8120)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 8124, 216);
	v43 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v45 = eq64(v43, splat64(18446744073709551615u64 as u64));
	v46 = bic_r(v0, v45);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v46, (lo::<1, 2>(v43)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8124)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 8128, 216);
	v52 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v54 = eq64(v52, splat64(18446744073709551615u64 as u64));
	v55 = bic_r(v0, v54);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v55, (lo::<1, 2>(v52)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8128)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v59 = fla(cx.fp as u64 + 8132, 216);
	v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v63 = eq64(v61, splat64(18446744073709551615u64 as u64));
	v64 = bic_r(v0, v63);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v64, (lo::<1, 2>(v61)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8132)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v68 = fla(cx.fp as u64 + 8136, 216);
	v70 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v72 = eq64(v70, splat64(18446744073709551615u64 as u64));
	v73 = bic_r(v0, v72);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v73, (lo::<1, 2>(v70)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8136)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v77 = fla(cx.fp as u64 + 8140, 216);
	v79 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v81 = eq64(v79, splat64(18446744073709551615u64 as u64));
	v82 = bic_r(v0, v81);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v82, (lo::<1, 2>(v79)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8140)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v86 = fla(cx.fp as u64 + 8144, 216);
	v88 = lda_u64(add64(a1, splat64(64u64 as u64)), v0);
	v90 = eq64(v88, splat64(18446744073709551615u64 as u64));
	v91 = bic_r(v0, v90);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v91, (lo::<1, 2>(v88)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8144)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v95 = fla(cx.fp as u64 + 14848, 216);
	cpy(at((cx.fp as u64 + 14848), iota(0), 216), at((cx.fp as u64 + 7936), iota(0), 216), &v0, 216);
	return ;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865ad42d55e66f2b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25600, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28928, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
	v69 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
	v73 = cne_r(v71, splat(0u32 as u32));
	v74 = bic_r(v3, v73);
	v75 = fla(cx.fp as u64 + 25676, 104);
	v76 = ld_u32(((cx.fp as u64 + 25676)) as *const u8, iota(0), 104);
	v77 = mul_r(splat(2u32 as u32), v76);
	v78 = fla(cx.fp as u64 + 25692, 104);
	v79 = ld_u32(((cx.fp as u64 + 25692)) as *const u8, iota(0), 104);
	return bsl_r(v74, mul_r(v77, v79), splat(0u32 as u32));
}

/// `fx_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86601d59d354c50b(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u32, a5: u32) {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	v3 = k;
	v10 = fla(cx.fp as u64 + 1536, 48);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64 + 1536)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v12 = fla(cx.fp as u64 + 1544, 48);
	{ let i = words1(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64 + 1544)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 1552, 48);
	{ let i = words1(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64 + 1552)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 1560, 48);
	{ let i = words1(iota(0)); stj_u32(v3, splat(a3 as u32), |j| (((cx.fp as u64 + 1560)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 1564, 48);
	{ let i = words1(iota(0)); stj_u32(v3, splat(a4 as u32), |j| (((cx.fp as u64 + 1564)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 1568, 48);
	v22 = lda_u32(add64(a1, splat64(352u64 as u64)), v3);
	{ let i = words1(iota(0)); stj_u32(v3, v22, |j| (((cx.fp as u64 + 1568)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 1572, 48);
	v26 = lda_u32(add64(a1, splat64(364u64 as u64)), v3);
	{ let i = words1(iota(0)); stj_u32(v3, v26, |j| (((cx.fp as u64 + 1572)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 1576, 48);
	v30 = lda_u32(add64(a1, splat64(368u64 as u64)), v3);
	{ let i = words1(iota(0)); stj_u32(v3, v30, |j| (((cx.fp as u64 + 1576)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 1580, 48);
	{ let i = words1(iota(0)); stj_u32(v3, splat(a5 as u32), |j| (((cx.fp as u64 + 1580)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 3072, 48);
	cpy(at((cx.fp as u64 + 3072), iota(0), 48), at((cx.fp as u64 + 1536), iota(0), 48), &v3, 48);
	return ;
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86b2bfda5cd505fd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(204u64 as u64));
			v14 = lda_u32(v13, v0);
			v16 = ceq_r(v14, splat(4294967295u32 as u32));
			v17 = and_r(v0, v16);
			v18 = bic_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v25 = lda_u32(v13, v18);
					v26 = (words1(v25)[first(&v18)] as u32);
					v27 = ic90e962bf523a495(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v18, a0, v26, 0u32, a1);
					v29 = ceq_r(v27, splat(4294967295u32 as u32));
					v30 = bic_r(v18, v29);
					v31 = any(&v30);
					if v31 {
						v34 = lda_u32(v13, v30);
						v35 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v30, a0, v34, v27, splat(1u32 as u32));
						v37 = bsl_r(v30, (lo::<1, 2>(v35)), splat(4294967295u32 as u32));
						v40 = v37;
						break 'b8;
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v41 = bsl_r(v18, v40, splat(4294967295u32 as u32));
				v23 = v41;
				break 'b5;
			} else {
				v23 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v21 = i7d4fcb5c29c3b418(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86b30e985feb197c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ifd7123af8df5f86b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = i88d466b536c412b0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = ie8ca579a8942bb24(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

