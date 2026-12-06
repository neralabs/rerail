//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b4be701d3859570(cx: Cx) {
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
	ic04bcd93d32b364f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bbda38c3d4e59f0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `cand_id`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c482b38e76d919a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((cx.fp as u64).wrapping_add(6912), 80);
									v65 = fla((cx.fp as u64).wrapping_add(9472), 80);
									v66 = (l64(a0)[first(&v60) & 7] as u64);
									v68 = eq64(a0, splat64(v66 as u64));
									v69 = bic_r(v60, v68);
									v70 = any(&v69);
									if v70 {
										i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, a0, v45);
										v74 = fla((cx.fp as u64).wrapping_add(22016), 80);
										cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									} else {
										i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, v66, v45);
										v78 = fla((cx.fp as u64).wrapping_add(22016), 80);
										cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									}
								}
								'b17: {
									cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v60, 80);
									v83 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = i34b8ecb3e1c06378(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v88, a0, v64, v47);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c7813e437009ecf(cx: Cx) {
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
	i39cfaa9644e7f3ad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ic_data`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d1093a506059b97(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d268ed20b0d7836(cx: Cx) {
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
	i2a5e9a0ef6c65dc6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d55e13f202a2336(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v93: i64;
	let mut v94: i64;
	let mut v95: bool;
	let mut v98: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v165: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v83: u32;
	let mut v87: u32;
	let mut v174: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v184: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v102: bool;
	let mut v129: i64;
	let mut v130: i64;
	let mut v131: bool;
	let mut v134: bool;
	let mut v178: i64;
	let mut v181: u64;
	let mut v182: bool;
	let mut v187: i64;
	let mut v190: i32;
	let mut v194: u32;
	let mut v196: u32;
	let mut v338: bool;
	let mut v109: i64;
	let mut v110: i64;
	let mut v111: bool;
	let mut v114: bool;
	let mut v201: u32;
	let mut v209: u32;
	let mut v217: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v118: u32;
	let mut v122: u32;
	let mut v213: u8;
	let mut v218: bool;
	let mut v349: R<1>;
	let mut v351: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v340: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v119: u32;
	let mut v120: bool;
	let mut v224: u64;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v372: bool;
	let mut v138: bool;
	let mut v154: u32;
	let mut v157: u32;
	let mut v222: bool;
	let mut v248: u32;
	let mut v251: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v145: i64;
	let mut v146: i64;
	let mut v147: bool;
	let mut v150: bool;
	let mut v158: u32;
	let mut v159: u32;
	let mut v237: u32;
	let mut v262: bool;
	let mut v260: u32;
	let mut v386: u32;
	let mut v387: u64;
	let mut v388: u32;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v268: u8;
	let mut v270: bool;
	let mut v273: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v295: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v257: u32;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v305: u32;
	let mut v306: i32;
	let mut v307: bool;
	let mut v310: bool;
	let mut v258: u32;
	let mut v277: bool;
	let mut v292: u32;
	let mut v283: u8;
	let mut v285: bool;
	let mut v288: bool;
	let mut v293: u32;
	let mut v314: bool;
	let mut v317: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v324: u32;
	let mut v325: i32;
	let mut v326: bool;
	let mut v329: bool;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v28 = a0.wrapping_add(184u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(340u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			'b6: {
				v61 = (((v40 & ((!7u32)))) as i64);
				v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
				v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v69 = (0u32 < v44);
				if v69 {
					v93 = (((v29.wrapping_add(((v68.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v94 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v95 = (v93 < v94);
					v98 = v95;
					break 'b6;
				} else {
					v98 = v69;
					break 'b6;
				}
			}
			'b15: {
				if v98 {
					v83 = 0u32;
					'l14: loop {
						v84 = v83.wrapping_add(1u32);
						v85 = any(&v6);
						if v85 {
							'b36: {
								v102 = (v84 < v44);
								if v102 {
									v109 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v84)) as u64))) as u64)) as *const i64).read_unaligned();
									v110 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v111 = (v109 < v110);
									v114 = v111;
									break 'b36;
								} else {
									v114 = v102;
									break 'b36;
								}
							}
							if v114 {
								v83 = v84;
								continue 'l14;
							} else {
								v87 = v84;
								break 'b15;
							}
						} else {
							v87 = v84;
							break 'b15;
						}
					}
				} else {
					v87 = 0u32;
					break 'b15;
				}
			}
			'b29: {
				v88 = (v87 < v44);
				if v88 {
					v129 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v87)) as u64))) as u64)) as *const i64).read_unaligned();
					v130 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v131 = (v129 == v130);
					v134 = v131;
					break 'b29;
				} else {
					v134 = v88;
					break 'b29;
				}
			}
			'b49: {
				if v134 {
					v118 = v87;
					'l48: loop {
						v119 = v118.wrapping_add(1u32);
						v120 = any(&v6);
						if v120 {
							'b79: {
								v138 = (v119 < v44);
								if v138 {
									v145 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const i64).read_unaligned();
									v146 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v147 = (v145 == v146);
									v150 = v147;
									break 'b79;
								} else {
									v150 = v138;
									break 'b79;
								}
							}
							if v150 {
								v118 = v119;
								continue 'l48;
							} else {
								v122 = v119;
								break 'b49;
							}
						} else {
							v122 = v119;
							break 'b49;
						}
					}
				} else {
					v122 = v87;
					break 'b49;
				}
			}
			'b70: {
				if ((v87 > 0u32)) {
					v154 = v87.wrapping_sub(1u32);
					v157 = v154;
					break 'b70;
				} else {
					v157 = 0u32;
					break 'b70;
				}
			}
			v158 = v157.wrapping_mul(64u32);
			v159 = v122.wrapping_mul(64u32);
			if ((v159 < v39)) {
				(v72, v73) = (v159, v158);
				break 'b5;
			} else {
				(v72, v73) = (v39, v158);
				break 'b5;
			}
		} else {
			(v72, v73) = (v39, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v75 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v76 = v34.wrapping_add(72u32);
		v80 = (((v29.wrapping_add(((v76.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v80 != 0u32)) {
			v165 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
			if ((v165 >= v75)) {
				'b25: {
					if ((0u32 < v75)) {
						(v176, v177) = (2685821657736338717u64, 0u32);
						'l24: loop {
							v178 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, v177);
							v181 = ((v176 ^ ((v178 as u64)))).wrapping_mul(15485907386658061715u64);
							v182 = any(&v6);
							if v182 {
								v201 = v177.wrapping_add(1u32);
								if v182 {
									if ((v201 < v75)) {
										(v176, v177) = (v181, v201);
										continue 'l24;
									} else {
										v184 = v181;
										break 'b25;
									}
								} else {
									v184 = v181;
									break 'b25;
								}
							} else {
								v184 = v181;
								break 'b25;
							}
						}
					} else {
						v184 = 2685821657736338717u64;
						break 'b25;
					}
				}
				'b42: {
					v187 = (((v76 & ((!0u32)))) as i64);
					v190 = (((v29.wrapping_add(((v76 as u64))) as u64)) as *const i32).read_unaligned();
					v194 = (v187.wrapping_add((((v190 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v196 = (v184.wrapping_shr(56u64 as u32) as u32);
					if ((v73 < v72)) {
						v209 = v73;
						'l41: loop {
							'b63: {
								v213 = (((v29.wrapping_add(((v194.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v213 as u32)) == v196)) {
									v224 = (((v28 as u64)) as *const u64).read_unaligned();
									v225 = (((v45 as u64)) as *const u32).read_unaligned();
									v230 = (((v224.wrapping_add(((v225.wrapping_add(4u32.wrapping_mul(v209)) as u64))) as u64)) as *const u32).read_unaligned();
									v231 = ib02282101c1b52fe(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v230, v75);
									if ((v231 == (0i64 as i32))) {
										v217 = v209;
										break 'b42;
									} else {
										break 'b63;
									}
								} else {
									break 'b63;
								}
							}
							v222 = any(&v6);
							if v222 {
								v237 = v209.wrapping_add(1u32);
								if v222 {
									if ((v237 < v72)) {
										v209 = v237;
										continue 'l41;
									} else {
										v217 = v72;
										break 'b42;
									}
								} else {
									v217 = v72;
									break 'b42;
								}
							} else {
								v217 = v72;
								break 'b42;
							}
						}
					} else {
						v217 = v72;
						break 'b42;
					}
				}
				v218 = any(&v6);
				if v218 {
					'b75: {
						if ((v217 < v72)) {
							'b86: {
								v248 = v217.wrapping_add(1u32);
								if v218 {
									'b92: {
										v262 = (v248 < v72);
										if v262 {
											v268 = (((v29.wrapping_add(((v194.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
											v270 = (((v268 as u32)) == v196);
											v273 = v270;
											break 'b92;
										} else {
											v273 = v262;
											break 'b92;
										}
									}
									if v273 {
										v257 = v248;
										'l101: loop {
											v258 = v257.wrapping_add(1u32);
											if v218 {
												'b110: {
													v277 = (v258 < v72);
													if v277 {
														v283 = (((v29.wrapping_add(((v194.wrapping_add(v258) as u64))) as u64)) as *const u8).read_unaligned();
														v285 = (((v283 as u32)) == v196);
														v288 = v285;
														break 'b110;
													} else {
														v288 = v277;
														break 'b110;
													}
												}
												if v288 {
													v257 = v258;
													continue 'l101;
												} else {
													v260 = v258;
													break 'b86;
												}
											} else {
												v260 = v258;
												break 'b86;
											}
										}
									} else {
										v260 = v248;
										break 'b86;
									}
								} else {
									v260 = v248;
									break 'b86;
								}
							}
							if v218 {
								'b102: {
									v295 = (v260 > v248);
									if v295 {
										v298 = v260.wrapping_sub(1u32);
										v299 = (((v28 as u64)) as *const u64).read_unaligned();
										v300 = (((v45 as u64)) as *const u32).read_unaligned();
										v305 = (((v299.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v298)) as u64))) as u64)) as *const u32).read_unaligned();
										v306 = ib02282101c1b52fe(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v305, v75);
										v307 = (v306 != (0i64 as i32));
										v310 = v307;
										break 'b102;
									} else {
										v310 = v295;
										break 'b102;
									}
								}
								if v310 {
									v292 = v260;
									'l109: loop {
										v293 = v292.wrapping_sub(1u32);
										if v218 {
											'b117: {
												v314 = (v293 > v248);
												if v314 {
													v317 = v293.wrapping_sub(1u32);
													v318 = (((v28 as u64)) as *const u64).read_unaligned();
													v319 = (((v45 as u64)) as *const u32).read_unaligned();
													v324 = (((v318.wrapping_add(((v319.wrapping_add(4u32.wrapping_mul(v317)) as u64))) as u64)) as *const u32).read_unaligned();
													v325 = ib02282101c1b52fe(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v324, v75);
													v326 = (v325 != (0i64 as i32));
													v329 = v326;
													break 'b117;
												} else {
													v329 = v314;
													break 'b117;
												}
											}
											if v329 {
												v292 = v293;
												continue 'l109;
											} else {
												v251 = v293;
												break 'b75;
											}
										} else {
											v251 = v293;
											break 'b75;
										}
									}
								} else {
									v251 = v260;
									break 'b75;
								}
							} else {
								v251 = v260;
								break 'b75;
							}
						} else {
							v251 = v217;
							break 'b75;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v217);
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v251);
					(v172, v173) = (v12, v6);
					break 'b13;
				} else {
					(v172, v173) = (v6, v12);
					break 'b13;
				}
			} else {
				(v172, v173) = (v6, v12);
				break 'b13;
			}
		} else {
			(v172, v173) = (v6, v12);
			break 'b13;
		}
	}
	v174 = any(&v172);
	if v174 {
		(v335, v336, v337) = (v172, splat(v73 as u32), splat(v72 as u32));
		'l26: loop {
			'b45: {
				v338 = any(&v335);
				if v338 {
					v343 = clt_r(v336, v337);
					v344 = and_r(v335, v343);
					v345 = any(&v344);
					if v345 {
						v349 = R(core::array::from_fn(|r| vshlq_u32(add_r(v336, v337).0[r], vdupq_n_s32(-1))));
						v351 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v352 = (((v28 as u64)) as *const u64).read_unaligned();
						v353 = (((v45 as u64)) as *const u32).read_unaligned();
						v355 = add_r(splat(v353 as u32), mul_r(splat(4u32 as u32), v349));
						v358 = ld_u32((0u64.wrapping_add((v352 as u64))) as *const u8, ix_on(v344, v355), 1);
						v359 = i19dfd0fd042a66c5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v344, splat64(a0 as u64), splat64(v28 as u64), v358, splat(v351 as u32));
						v361 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v359.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v362 = and_r(v344, v361);
						v363 = bic_r(v344, v361);
						v365 = bsl_r(v362, add_r(v349, splat(1u32 as u32)), v336);
						v366 = bsl_r(v363, v349, v337);
						v367 = bic_r(v344, v173);
						(v335, v336, v337) = (v367, v365, v366);
						continue 'l26;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			v340 = bic_r(v172, v173);
			(v370, v371) = (v340, v336);
			'l56: loop {
				'b78: {
					v372 = any(&v370);
					if v372 {
						'b87: {
							v379 = clt_r(v371, splat(v39 as u32));
							v380 = v379;
							v381 = and_r(v370, v380);
							v382 = any(&v381);
							if v382 {
								v386 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
								v387 = (((v28 as u64)) as *const u64).read_unaligned();
								v388 = (((v45 as u64)) as *const u32).read_unaligned();
								v390 = add_r(splat(v388 as u32), mul_r(splat(4u32 as u32), v371));
								v393 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v381, v390), 1);
								v394 = i19dfd0fd042a66c5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v381, splat64(a0 as u64), splat64(v28 as u64), v393, splat(v386 as u32));
								v396 = bsl_r(v381, ceq_r(v394, splat((0i64 as i32) as u32)), v379);
								v399 = v396;
								break 'b87;
							} else {
								v399 = v379;
								break 'b87;
							}
						}
						v400 = v399;
						v401 = and_r(v370, v400);
						v402 = any(&v401);
						if v402 {
							v405 = bsl_r(v401, add_r(v371, splat(1u32 as u32)), v371);
							v406 = bic_r(v401, v173);
							(v370, v371) = (v406, v405);
							continue 'l56;
						} else {
							break 'b78;
						}
					} else {
						break 'b78;
					}
				}
				if any(&v340) { (((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v336)[last(&v340)] as u32)); }
				if any(&v340) { (((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v371)[last(&v340)] as u32)); }
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d7225ca7ac49cf3(cx: Cx) {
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
	if9de17972228b28e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d9307394a2b05b1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: i32;
	let mut v15: bool;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: bool;
	let mut v25: R<1>;
	let mut v30: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = 0i32;
		v15 = false;
		v16 = 0u32;
		v18 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v19 = i72f6f69a3b805ec8(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		if ((!v19)) {
			v25 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if ((v18 == 4294967295u32)) {
					v30 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v28 = if55b963ca46e1310(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a3, a4, v18);
					v30 = v28;
					break 'b6;
				}
			}
			(v32, v33, v34, v35, v36) = (v3, splat(a1 as u32), splat(v16 as u32), splat(if v15 { u32::MAX } else { 0 }), v10);
			'l7: loop {
				'b12: {
					v37 = any(&v32);
					if v37 {
						v43 = cne_r(v33, splat(a2 as u32));
						v44 = and_r(v32, v43);
						v45 = any(&v44);
						if v45 {
							'b15: {
								v48 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v49 = fla((cx.fp as u64).wrapping_add(12032), 80);
								i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v44, a0, v33);
								v51 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v44, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v44, 80);
								v55 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v56 = bsl_r(v44, v55, v34);
								v57 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v44, 80);
								v59 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v60 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v61 = v60;
								v62 = and_r(v44, v61);
								v63 = bic_r(v44, v61);
								v64 = any(&v62);
								if v64 {
									v67 = i4c2e69a4efd0921b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v62, v57, splat64(a3 as u64), splat(a4 as u32));
									v69 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v67.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v72 = v69;
									break 'b15;
								} else {
									v72 = splat(v14 as u32);
									break 'b15;
								}
							}
							'b18: {
								v73 = any(&v63);
								if v73 {
									v75 = i1016ad30f1d8c140(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v63, v57, v30, splat(a4 as u32));
									v77 = bsl_r(v63, and_r(v75, splat(1)), v72);
									v80 = v77;
									break 'b18;
								} else {
									v80 = v72;
									break 'b18;
								}
							}
							v82 = cne_r(v80, R([vdupq_n_u32(0); 1]));
							v83 = and_r(v44, v82);
							v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v35);
							v85 = orr_r(v36, v83);
							v86 = bic_r(v44, v85);
							v87 = bsl_r(v86, v56, v33);
							(v32, v33, v34, v35, v36) = (v86, v87, v56, v84, v85);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v39 = bic_r(v3, v36);
				v40 = bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v35);
				v25 = v40;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da4f3c33dd14daf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v24: u32;
	let mut v37: R<1>;
	let mut v28: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	'b3: {
		v1 = k;
		v12 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v17, a3, 1u32);
		v19 = (v18 as u32);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v19 < v24)) {
			v37 = splat(v19 as u32);
			break 'b3;
		} else {
			v28 = v19.wrapping_sub(v24);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v35 = v24.wrapping_add(v28.wrapping_mul(v33));
			(v39, v40, v41) = (v1, v1, splat(v12 as u32));
			'l4: loop {
				v42 = any(&v39);
				if v42 {
					v44 = iota(cx.lid0 % 32);
					v45 = (words1(v44)[first(&v39) & 7] as u32);
					v47 = ceq_r(v44, splat(v45 as u32));
					v48 = and_r(v39, v47);
					v49 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v48, a0, a1, a2, 0u32, a3);
					v50 = bsl_r(v48, splat(v49 as u32), v41);
					v51 = bic_r(v39, v48);
					(v39, v40, v41) = (v51, v48, v50);
					continue 'l4;
				} else {
					v53 = add_r(splat(v35 as u32), v41);
					v37 = v53;
					break 'b3;
				}
			}
		}
	}
	return v37;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da6c46b8c1c47e1(cx: Cx) {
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
	i68cf6a3d9d4baa5d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ix_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1df40160b29dd57c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v21: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v8 = fla((cx.fp as u64).wrapping_add(7168), 288);
		v9 = fla((cx.fp as u64).wrapping_add(16384), 20);
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			id0181e09b80f60eb(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, a0);
			v17 = fla((cx.fp as u64).wrapping_add(44032), 20);
			cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(44032), &v1, 20);
			break 'b3;
		} else {
			i353be8166d70a423(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, v10);
			v21 = (cx.fp as u64).wrapping_add(44032);
			cpy(at((cx.fp as u64).wrapping_add(16384), iota(0), 20), [(v21 as u64); 8], &v1, 20);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64).wrapping_add(7168), iota(0), 288), at((cx.fp as u64).wrapping_add(16384), iota(0), 20), &v1, 20);
		v25 = fla((cx.fp as u64).wrapping_add(7188), 288);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words1(iota(0)); stj_u32(v1, (lo::<1, 2>(v27)), |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
		v30 = add64(v8, splat64(40u64 as u64));
		v31 = fla((cx.fp as u64).wrapping_add(17152), 248);
		v32 = (l64(a1)[first(&v1) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			i5f1ceed9a2c9ba6e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, a0, a1);
			v40 = fla((cx.fp as u64).wrapping_add(51712), 248);
			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(51712), &v1, 248);
			break 'b6;
		} else {
			i4fdee5528c7df925(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, v10, v32);
			v44 = fla((cx.fp as u64).wrapping_add(51712), 248);
			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(51712), &v1, 248);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64).wrapping_add(17152), iota(0), 248), &v1, 248);
	v48 = fla((cx.fp as u64).wrapping_add(7192), 288);
	v49 = iefe6ffdfba3e5185(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v1, v30);
	{ let i = words1(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(7196), 288);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(7188)) as *const u8, iota(0), 288);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(7196)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(7200), 288);
	{ let i = words1(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64).wrapping_add(7200)) as *const u8, iota(0), 288);
				v68 = ld_u32(((cx.fp as u64).wrapping_add(7192)) as *const u8, iota(0), 288);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64).wrapping_add(7200)) as *const u8, iota(0), 288);
					{ let i = words1(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla((cx.fp as u64).wrapping_add(25088), 288);
		cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(7168), &v1, 288);
		return ;
	}
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1dffe243cd73b96b(cx: Cx) {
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
	icfc39c132c9ff301(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e37859a5b497009(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i95b46e2a3a61deff(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = ifc2716fe24ff9889(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e4424a106ccab1d(cx: Cx) {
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
	id81728d21d5d42e0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e6ecc623586b89d(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e907207c98d5119(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `unheld_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ed5ef9f6a0bcdfa(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	let mut v107: u32;
	let mut v109: u64;
	let mut v114: u64;
	let mut v115: i32;
	let mut v104: R<2>;
	let mut v124: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = i694b1ec482453e3a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = R(core::array::from_fn(|r| vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1))));
								v58 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a3, v57, 0u32);
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v47, a0, a1, a2, v103);
											i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v47, a6, a7, v103, v104);
											if v48 {
												v124 = v103.wrapping_add(1u32);
												if v48 {
													if ((v124 < a4)) {
														v103 = v124;
														continue 'l25;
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
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v107 = ((-1i64 as i32) as u32);
							v109 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v114 = a6.wrapping_add(((v109.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64)));
							v115 = (v107 as i32);
							(((v114 as u64)) as *mut i32).write_unaligned(v115);
							i8135392156049cef(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v47, a6, a7, v115);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ef1d2cb3983a3e7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v10 = 0u32;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v33 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v34 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v33, a3, 1u32);
			v35 = lo::<1, 2>(v34);
			v40 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = clt_r(v35, v40);
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v35, v40);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v44);
				v58 = add_r(v40, mul_r(v51, v56));
				(v61, v62, v63) = (v44, v44, splat(v10 as u32));
				'l6: loop {
					v64 = any(&v61);
					if v64 {
						v66 = iota(cx.lid0 % 32);
						v67 = (words1(v66)[first(&v61) & 7] as u32);
						v69 = ceq_r(v66, splat(v67 as u32));
						v70 = and_r(v61, v69);
						v71 = (l64(a0)[first(&v70) & 7] as u64);
						v72 = (l64(a1)[first(&v70) & 7] as u64);
						v73 = (l64(a2)[first(&v70) & 7] as u64);
						v74 = (words1(a3)[first(&v70) & 7] as u32);
						v75 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v70, v71, v72, v73, 0u32, v74);
						v76 = bsl_r(v70, splat(v75 as u32), v63);
						v77 = bic_r(v61, v70);
						(v61, v62, v63) = (v77, v70, v76);
						continue 'l6;
					} else {
						v80 = bsl_r(v44, add_r(v58, v63), v35);
						v49 = v80;
						break 'b5;
					}
				}
			} else {
				v49 = v35;
				break 'b5;
			}
		} else {
			v47 = i199ecf350f39180a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `merge_pscan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f1efb70f19190d2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i3c88daa9dd37c179(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			iafd706ddad957e34(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(60416), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(60416), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i75bf04c1002798e6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v140, a30, a31, a27, v78);
			i60e73378df2514dd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v141, a30, a31, a28);
			return ;
		}
	}
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f2cbef78739ecbd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v70: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v76: R<1>;
	let mut v83: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, 0u32, splat(v11 as u32), v5);
			'l3: loop {
				'b7: {
					v34 = add64(a0, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v28)) as u64)) as u64));
					v35 = lda_u32(v34, v27);
					v37 = ne64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v38 = v37;
					v39 = and_r(v27, v38);
					v40 = any(&v39);
					if v40 {
						v45 = lda_u32(v34, v39);
						v48 = bsl_r(v39, eq64(cat_w(v45, R([vdupq_n_u32(0); 1])), a1), v37);
						v51 = v48;
						break 'b7;
					} else {
						v51 = v37;
						break 'b7;
					}
				}
				'b12: {
					v52 = v51;
					v53 = and_r(v27, v52);
					v54 = any(&v53);
					if v54 {
						'b13: {
							if ((v28 == 0u32)) {
								v70 = splat(5u32 as u32);
								break 'b13;
							} else {
								'b18: {
									v68 = (v28 == 2u32);
									if v68 {
										v78 = splat(if v68 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v76 = bsl_r(v53, splat(if ((v28 == 3u32)) { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }));
										v78 = v76;
										break 'b18;
									}
								}
								v79 = v78;
								v80 = bic_r(v53, v79);
								v81 = bsl_r(v80, splat(3u32 as u32), splat(4u32 as u32));
								v70 = v81;
								break 'b13;
							}
						}
						v72 = bsl_r(v53, ceq_r(v70, a2), v51);
						v59 = v72;
						break 'b12;
					} else {
						v59 = v51;
						break 'b12;
					}
				}
				'b21: {
					v60 = v59;
					v61 = and_r(v27, v60);
					v62 = bsl_r(v61, splat(v28 as u32), v29);
					v63 = orr_r(v30, v61);
					v64 = bic_r(v27, v63);
					v65 = any(&v64);
					if v65 {
						v83 = v28.wrapping_add(1u32);
						if v65 {
							if ((v83 < 7u32)) {
								(v27, v28, v29, v30) = (v64, v83, v62, v63);
								continue 'l3;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v42 = bic_r(v1, v63);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v62);
				v25 = v43;
				break 'b4;
			}
		} else {
			v23 = ib92bd2f6dbeb89b9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `k0_regex`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f31d1d89890b482(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>, a5: R<2>, a6: bool, a7: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v17: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v74: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: i64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v60: i64;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: R<1>;
	let mut v136: u64;
	let mut v137: i64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: i64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: bool;
	let mut v176: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: i64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: i64;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: u64;
	let mut v197: u64;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v202: R<1>;
	let mut v203: u32;
	let mut v204: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v206: R<1>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: u64;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v240: u64;
	let mut v241: R<1>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v245: u64;
	let mut v246: R<1>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v271: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v272: bool;
	let mut v346: u32;
	let mut v280: bool;
	let mut v274: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v336: i64;
	let mut v337: i64;
	let mut v338: R<2>;
	let mut v339: i64;
	let mut v341: R<2>;
	let mut v292: u64;
	let mut v293: u64;
	let mut v294: u64;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: u64;
	let mut v309: u64;
	let mut v314: u32;
	let mut v315: i64;
	let mut v316: u64;
	let mut v321: u32;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v332: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v36 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v2, a0, a4, 30u32);
		v38 = cne_r(v36, splat(4294967295u32 as u32));
		v39 = and_r(v2, v38);
		v40 = any(&v39);
		if v40 {
			v42 = a0.wrapping_add(8u64);
			v43 = (((v42 as u64)) as *const u64).read_unaligned();
			v44 = a0.wrapping_add(40u64);
			v45 = (((v42 as u64)) as *const u64).read_unaligned();
			v46 = i169d9d8373896066(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v39, v43, v44, v45, v36);
			(v70, v71, v72, v73) = (v39, v46, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				v74 = any(&v70);
				if v74 {
					v77 = cne_r(v71, splat(4294967295u32 as u32));
					v78 = and_r(v70, v77);
					v79 = any(&v78);
					if v79 {
						v82 = i0c233e87d8aa9942(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v78, a0, v71);
						v83 = v82;
						v84 = and_r(v78, v83);
						v86 = ceq_r(v72, splat(0u32 as u32));
						v87 = and_r(v84, v86);
						v88 = bsl_r(v87, v71, v73);
						v90 = bsl_r(v84, add_r(v72, splat(1u32 as u32)), v72);
						if v79 {
							v93 = (((v42 as u64)) as *const u64).read_unaligned();
							v94 = (((v42 as u64)) as *const u64).read_unaligned();
							v95 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v78, v93, v44, v94, v71);
							v96 = (((v42 as u64)) as *const u64).read_unaligned();
							v97 = (((v42 as u64)) as *const u64).read_unaligned();
							v98 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v78, v96, v44, v97, v36);
							v100 = clt_r(v95, v98);
							v101 = bic_r(v78, v100);
							v102 = bsl_r(v101, splat(4294967295u32 as u32), v95);
							(v70, v71, v72, v73) = (v78, v102, v90, v88);
							continue 'l3;
						} else {
							(v49, v50) = (v90, v88);
							break 'b4;
						}
					} else {
						(v49, v50) = (v72, v73);
						break 'b4;
					}
				} else {
					(v49, v50) = (v72, v73);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (splat(0u32 as u32), splat(4294967295u32 as u32));
			break 'b4;
		}
	}
	'b11: {
		v51 = ne64(a5, splat64((0i64 as i64) as u64));
		v52 = v51;
		v53 = and_r(v2, v52);
		v55 = (((base_on(&v53, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
		v56 = eq64(a5, splat64(v55 as u64));
		v57 = v56;
		v58 = bic_r(v53, v57);
		v59 = a0.wrapping_add(256u64);
		v60 = (((base_on(&v58, (v59 as u64)) as u64)) as *const i64).read_unaligned();
		v61 = eq64(a5, splat64(v60 as u64));
		v66 = and_r(v51, orr_r(v56, and_r(v61, ceq_r(v49, splat(3u32 as u32)))));
		v67 = and_r(v2, v66);
		v68 = any(&v67);
		if v68 {
			(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v67)] as u32));
			(v108, v109) = (v67, 19u32);
			break 'b11;
		} else {
			(v108, v109) = (v14, v17);
			break 'b11;
		}
	}
	'b18: {
		v110 = bic_r(v2, v108);
		v111 = any(&v110);
		if v111 {
			'b19: {
				v113 = ceq_r(v50, splat(4294967295u32 as u32));
				v114 = v113;
				v115 = bic_r(v110, v114);
				v116 = any(&v115);
				if v116 {
					v121 = fla((cx.fp as u64).wrapping_add(3072), 24);
					v122 = i347b4ec3034ae411(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v115, splat64(a0 as u64), v50, v121);
					v124 = bsl_r(v115, ceq_r(v122, R([vdupq_n_u32(0); 1])), v113);
					v127 = v124;
					break 'b19;
				} else {
					v127 = v113;
					break 'b19;
				}
			}
			v128 = v127;
			v129 = and_r(v110, v128);
			v130 = bsl_r(v129, splat(4294967295u32 as u32), splat(v109 as u32));
			v131 = orr_r(v108, v129);
			v132 = bic_r(v110, v131);
			v133 = any(&v132);
			if v133 {
				'b24: {
					v135 = and_r(v132, v52);
					v136 = a0.wrapping_add(248u64);
					v137 = (((base_on(&v135, (v136 as u64)) as u64)) as *const i64).read_unaligned();
					v138 = eq64(a5, splat64(v137 as u64));
					v139 = v138;
					v140 = bic_r(v135, v139);
					v141 = (((base_on(&v140, (v59 as u64)) as u64)) as *const i64).read_unaligned();
					v144 = and_r(v51, orr_r(v138, eq64(a5, splat64(v141 as u64))));
					v145 = v144;
					v146 = and_r(v132, v145);
					v147 = any(&v146);
					if v147 {
						v150 = fla((cx.fp as u64).wrapping_add(3072), 24);
						v151 = ie396cb48dddb802e(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v146, v150);
						v152 = bsl_r(v146, v151, v144);
						v155 = v152;
						break 'b24;
					} else {
						v155 = v144;
						break 'b24;
					}
				}
				'b27: {
					v156 = v155;
					v157 = and_r(v132, v156);
					v158 = any(&v157);
					if v158 {
						(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v157)] as u32));
						v161 = bsl_r(v157, splat(20u32 as u32), v130);
						v162 = orr_r(v131, v157);
						(v165, v166) = (v162, v161);
						break 'b27;
					} else {
						(v165, v166) = (v131, v130);
						break 'b27;
					}
				}
				v167 = bic_r(v132, v165);
				v168 = any(&v167);
				if v168 {
					'b32: {
						v170 = (!a6);
						if v170 {
							v176 = splat(if v170 { u32::MAX } else { 0 });
							break 'b32;
						} else {
							v174 = eq64(a5, splat64((0i64 as i64) as u64));
							v176 = v174;
							break 'b32;
						}
					}
					v177 = v176;
					v178 = bic_r(v167, v177);
					v179 = (((base_on(&v178, (v136 as u64)) as u64)) as *const i64).read_unaligned();
					v180 = ne64(a5, splat64(v179 as u64));
					v181 = v180;
					v182 = and_r(v178, v181);
					v183 = (((base_on(&v182, (v59 as u64)) as u64)) as *const i64).read_unaligned();
					v187 = orr_r(v176, and_r(v180, ne64(a5, splat64(v183 as u64))));
					v188 = and_r(v167, v187);
					v189 = bsl_r(v188, splat(4294967295u32 as u32), v166);
					v190 = orr_r(v165, v188);
					v191 = bic_r(v167, v190);
					v192 = any(&v191);
					if v192 {
						v194 = a0.wrapping_add(8u64);
						v195 = (((v194 as u64)) as *const u64).read_unaligned();
						v196 = a0.wrapping_add(40u64);
						v197 = (((v194 as u64)) as *const u64).read_unaligned();
						v198 = i2ec0da03e4fcce93(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v191, v195, v196, v197, a2);
						v199 = a2.wrapping_add(1u32);
						(v202, v203) = (v191, v199);
						'l35: loop {
							'b40: {
								v204 = any(&v202);
								if v204 {
									v209 = clt_r(splat(v203 as u32), v198);
									v210 = and_r(v202, v209);
									v211 = any(&v210);
									if v211 {
										'b45: {
											v214 = a0.wrapping_add(24u64);
											v215 = (((v214 as u64)) as *const u64).read_unaligned();
											v216 = (((v194 as u64)) as *const u64).read_unaligned();
											v217 = (((v194 as u64)) as *const u64).read_unaligned();
											v218 = ibcf05300c506a4cd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v210, v216, v196, v217, v203);
											v220 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v218));
											v223 = ld_u32((0u64.wrapping_add((v215 as u64))) as *const u8, ix_on(v210, v220), 1);
											v226 = cne_r(and_r(v223, splat(65535u32 as u32)), splat(42u32 as u32));
											v227 = and_r(v210, v226);
											v228 = bic_r(v210, v227);
											v229 = bic_r(v228, v190);
											v230 = any(&v229);
											if v230 {
												v233 = fla((cx.fp as u64).wrapping_add(3072), 24);
												v234 = fla((cx.fp as u64).wrapping_add(7168), 24);
												zrob((cx.fp as u64).wrapping_add(7168), &v229, 24);
												v236 = (((a0 as u64)) as *const u64).read_unaligned();
												{ let i = words1(iota(0)); stj_u64(v229, splat64(v236 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
												v238 = fla((cx.fp as u64).wrapping_add(7176), 24);
												v239 = (((v194 as u64)) as *const u64).read_unaligned();
												v240 = (((v194 as u64)) as *const u64).read_unaligned();
												v241 = i623cc071af7b9e9c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v229, v239, v196, v240, v203);
												{ let i = words1(iota(0)); stj_u32(v229, v241, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
												v243 = fla((cx.fp as u64).wrapping_add(7180), 24);
												v244 = (((v194 as u64)) as *const u64).read_unaligned();
												v245 = (((v194 as u64)) as *const u64).read_unaligned();
												v246 = i110d52e140c9fedb(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v229, v244, v196, v245, v203);
												{ let i = words1(iota(0)); stj_u32(v229, v246, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
												v248 = fla((cx.fp as u64).wrapping_add(7184), 24);
												{ let i = words1(iota(0)); stj_u8(v229, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
												v250 = fla((cx.fp as u64).wrapping_add(8192), 24);
												cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(7168), &v229, 24);
												v252 = fla((cx.fp as u64).wrapping_add(4608), 24);
												cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(8192), &v229, 24);
												v254 = i42ee5530a1cbb121(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v229, v233, v252);
												v256 = ceq_r(v254, splat(4294967295u32 as u32));
												v257 = and_r(v229, v256);
												v258 = orr_r(v227, v257);
												v259 = bic_r(v229, v258);
												v260 = bic_r(v259, v190);
												v261 = any(&v260);
												if v261 {
													(v269, v270, v271) = (v260, v199, splat(if false { u32::MAX } else { 0 }));
													'l46: loop {
														'b53: {
															v272 = any(&v269);
															if v272 {
																'b54: {
																	v280 = (v270 < v203);
																	if v280 {
																		v284 = bsl_r(v269, ceq_r(v271, R([vdupq_n_u32(0); 1])), splat(if v280 { u32::MAX } else { 0 }));
																		v287 = v284;
																		break 'b54;
																	} else {
																		v287 = splat(if v280 { u32::MAX } else { 0 });
																		break 'b54;
																	}
																}
																v288 = v287;
																v289 = and_r(v269, v288);
																v290 = any(&v289);
																if v290 {
																	'b61: {
																		v292 = (((v214 as u64)) as *const u64).read_unaligned();
																		v293 = (((v194 as u64)) as *const u64).read_unaligned();
																		v294 = (((v194 as u64)) as *const u64).read_unaligned();
																		v295 = ibcf05300c506a4cd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v289, v293, v196, v294, v270);
																		v297 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v295));
																		v300 = ld_u32((0u64.wrapping_add((v292 as u64))) as *const u8, ix_on(v289, v297), 1);
																		v302 = ceq_r(and_r(v300, splat(65535u32 as u32)), splat(42u32 as u32));
																		v303 = v302;
																		v304 = and_r(v289, v303);
																		v305 = any(&v304);
																		if v305 {
																			v308 = a0.wrapping_add(16u64);
																			v309 = (((v308 as u64)) as *const u64).read_unaligned();
																			v314 = (((v309.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v270)) as u64))) as u64)) as *const u32).read_unaligned();
																			v315 = (v314 as i64);
																			v316 = (((v308 as u64)) as *const u64).read_unaligned();
																			v321 = (((v316.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v203)) as u64))) as u64)) as *const u32).read_unaligned();
																			v324 = bsl_r(v304, splat(if ((v315 == ((v321 as i64)))) { u32::MAX } else { 0 }), v302);
																			v327 = v324;
																			break 'b61;
																		} else {
																			v327 = v302;
																			break 'b61;
																		}
																	}
																	v328 = bsl_r(v289, v327, v271);
																	v329 = bic_r(v289, v190);
																	v330 = any(&v329);
																	if v330 {
																		v332 = v270.wrapping_add(1u32);
																		(v269, v270, v271) = (v329, v332, v328);
																		continue 'l46;
																	} else {
																		v274 = v328;
																		break 'b53;
																	}
																} else {
																	v274 = v271;
																	break 'b53;
																}
															} else {
																v274 = v271;
																break 'b53;
															}
														}
														v276 = ceq_r(v274, R([vdupq_n_u32(0); 1]));
														v277 = and_r(v260, v276);
														v278 = any(&v277);
														if v278 {
															v336 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
															v337 = (a2 as i64);
															v338 = sx64(a3);
															v339 = ((-1i64 as i32) as i64);
															v341 = cat_w(add_r(v49, v254), R([vdupq_n_u32(0); 1]));
															i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v277, a1, 2u32, splat64(v336 as u64), splat64(v337 as u64), v338, splat64(v339 as u64), v341, splat64(((v203 as i64)) as u64));
															break 'b45;
														} else {
															break 'b45;
														}
													}
												} else {
													break 'b45;
												}
											} else {
												break 'b45;
											}
										}
										v264 = bic_r(v210, v190);
										v265 = any(&v264);
										if v265 {
											v346 = v203.wrapping_add(1u32);
											(v202, v203) = (v264, v346);
											continue 'l35;
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								} else {
									break 'b40;
								}
							}
							v206 = bsl_r(v191, splat(4294967295u32 as u32), v189);
							v119 = v206;
							break 'b18;
						}
					} else {
						v119 = v189;
						break 'b18;
					}
				} else {
					v119 = v166;
					break 'b18;
				}
			} else {
				v119 = v130;
				break 'b18;
			}
		} else {
			v119 = splat(v109 as u32);
			break 'b18;
		}
	}
	return v119;
}

/// `cache_open_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f5c112dd5293ba7(cx: Cx) {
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
	id97fe964dedbe2ed(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f8cf850b9d3e30c(cx: Cx) {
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
	i82f1b34b8bd003e0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fd1e7fef0947efa(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v7 = fla((cx.fp as u64).wrapping_add(9216), 4);
		v8 = fla((cx.fp as u64).wrapping_add(9472), 4);
		v9 = i8bdb07ca3f101684(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, splat(a2 as u32), v7, v8);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)) as *const u32).add(8 * r))));
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)) as *const u32).add(8 * r))));
				v22 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9216)) as *const u32).add(8 * r))));
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i56dbc83efde5f186(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v26, a0, v23, splat64(0u64 as u64), splat(0u32 as u32));
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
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

