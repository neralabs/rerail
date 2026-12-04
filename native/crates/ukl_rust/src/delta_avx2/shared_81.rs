//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied632067408a2f8c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u64, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v31: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a2.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v19.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v23 == 0u32)) {
			v31 = splat(0u32 as u32);
			break 'b3;
		} else {
			v27 = v23.wrapping_sub(1u32);
			v28 = i47c9d3c7d89426cb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a3, a4, a5);
			v29 = and_r(v28, splat(v27 as u32));
			(v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), v29, splat(v17 as u32), v10);
			'l4: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(v34, splat(v27 as u32));
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35));
								v55 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v52), 1);
								v57 = ceq_r(v55, splat(0u32 as u32));
								v58 = and_r(v47, v57);
								v59 = bsl_r(v58, splat(0u32 as u32), v36);
								v60 = orr_r(v37, v58);
								v61 = bic_r(v47, v60);
								v62 = any(&v61);
								if v62 {
									'b15: {
										v67 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v55.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v68 = v67;
										v69 = and_r(v61, v68);
										v70 = any(&v69);
										if v70 {
											v79 = i7935a54dbbd6b025(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a3, v55, splat64(a4 as u64), a5);
											v80 = bsl_r(v69, v79, v67);
											v83 = v80;
											break 'b15;
										} else {
											v83 = v67;
											break 'b15;
										}
									}
									v84 = v83;
									v85 = and_r(v61, v84);
									v86 = bsl_r(v85, v55, v59);
									v87 = orr_r(v60, v85);
									v88 = bic_r(v61, v87);
									v91 = bsl_r(v88, and_r(add_r(v35, splat(1u32 as u32)), splat(v27 as u32)), v35);
									(v73, v74, v75) = (v87, v91, v86);
									break 'b14;
								} else {
									(v73, v74, v75) = (v60, v35, v59);
									break 'b14;
								}
							}
							v76 = bic_r(v47, v73);
							v77 = any(&v76);
							if v77 {
								v94 = bsl_r(v76, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36, v37) = (v76, v94, v74, v75, v73);
								continue 'l4;
							} else {
								(v40, v41) = (v73, v75);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied65e4dd53a13bc0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i4529b1537d7974c4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ife6555a9012045c9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i4df0b849b206e891(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied72713971a49eae(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v22: R<1>;
	let mut v43: R<1>;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(a5 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = i64148e5bb506cdd7(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v27, a0, a1, a2, v15);
					v32 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v27, splat64(a3 as u64), a4, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedb0fceaacb3c4d7(cx: Cx) {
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
	i8d6a7ed3a156765a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd46a58f2e87c9f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, splat(0u32 as u32), v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, a2);
					v42 = and_r(v39, clt_r(v35, v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v59 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v59, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i46559a50e5440e72(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd524efba1a787d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64 + 3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i29b01635f7e9d19e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede1d64caa3529e4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb7a245936e39f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v15: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v38: u64;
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
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v129: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v131: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v239: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v160: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v241: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v188: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v201: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v320: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: R<2>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v332: bool;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v296: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v715: R<2>;
	let mut v717: R<1>;
	let mut v719: R<2>;
	let mut v720: R<1>;
	let mut v722: R<1>;
	let mut v725: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v732: R<1>;
	let mut v733: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v334: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<2>;
	let mut v533: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v741: R<1>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<2>;
	let mut v753: R<1>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v368: bool;
	let mut v555: bool;
	let mut v534: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<2>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v762: bool;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v370: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v764: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v819: R<1>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<2>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v564: R<2>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v578: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v591: R<2>;
	let mut v599: R<2>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v776: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v785: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v798: R<2>;
	let mut v806: R<2>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v765: R<1>;
	let mut v766: R<2>;
	let mut v767: R<1>;
	let mut v834: bool;
	let mut v402: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v428: R<2>;
	let mut v605: R<1>;
	let mut v622: R<1>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v812: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v836: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v637: bool;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v837: R<2>;
	let mut v838: R<1>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v508: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v639: R<2>;
	let mut v853: bool;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v667: R<1>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v674: R<2>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v691: R<2>;
	let mut v699: R<2>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v462: bool;
	let mut v705: R<1>;
	let mut v891: R<1>;
	let mut v895: R<2>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v855: R<1>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v873: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v908: R<1>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<2>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v504: R<1>;
	'b5: {
		v7 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v38 = (l64(a0)[first(&v7)] as u64);
		v40 = eq64(a0, splat64(v38 as u64));
		v41 = bic_r(v7, v40);
		v42 = (l64(a1)[first(&v7)] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v7, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a3)[first(&v7)] as u64);
		v49 = eq64(a3, splat64(v47 as u64));
		v50 = bic_r(v7, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			'b8: {
				v57 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v61 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v65 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v69 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v73 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v77 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v81 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v85 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
				v86 = ceq_r(v57, splat(1u32 as u32));
				v87 = ceq_r(v57, splat(3u32 as u32));
				v89 = orr_r(v86, v87);
				v90 = and_r(v7, v89);
				v91 = any(&v90);
				if v91 {
					v98 = ceq_r(v61, splat(0u32 as u32));
					v99 = and_r(v90, v98);
					v100 = bic_r(v90, v99);
					v101 = any(&v100);
					if v101 {
						v111 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v112 = cat_w(v61, R([vdupq_n_u32(0); 1]));
						v114 = lo::<1, 2>(bsl_w(v100, { let w0 = l64(v111); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
						v115 = add64(v111, splat64(63u64 as u64));
						v117 = add64(bsl_w(v100, { let w0 = l64(v115); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
						v120 = lt64(v117, cat_w(v65, R([vdupq_n_u32(0); 1])));
						v121 = bic_r(v100, v120);
						v123 = bsl_r(v121, v65, (lo::<1, 2>(v117)));
						(v126, v127, v128) = (v100, v114, splat64(0u64 as u64));
						'l9: loop {
							'b18: {
								v129 = any(&v126);
								if v129 {
									v136 = clt_r(v127, v123);
									v137 = and_r(v126, v136);
									v138 = any(&v137);
									if v138 {
										'b27: {
											v141 = i32c0f2caf83a0193(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, a0, a3, v127);
											v142 = v141;
											v144 = sub64(v142, v77);
											v145 = v87;
											v146 = and_r(v137, v145);
											v147 = any(&v146);
											if v147 {
												v150 = cat_w(v127, R([vdupq_n_u32(0); 1]));
												v153 = mul64(v150, cat_w((lo::<1, 2>(v81)), R([vdupq_n_u32(0); 1])));
												v154 = cat_w(v127, R([vdupq_n_u32(0); 1]));
												v160 = shl64(mul64(v154, sar64(v81, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
												v165 = sub64(v144, add64(v160, shr64(v153, (16u64 as u32) % 64)));
												v168 = bsl_w(v146, sub64(v165, v85), v144);
												v171 = v168;
												break 'b27;
											} else {
												v171 = v144;
												break 'b27;
											}
										}
										v173 = mul64(cat_w(v127, R([vdupq_n_u32(0); 1])), v112);
										v175 = ge64(v173, add64(v111, splat64(64u64 as u64)));
										v179 = orr_r(v175, ge64(v111, add64(v173, v112)));
										v180 = and_r(v137, v179);
										v181 = bic_r(v137, v180);
										v183 = ge64(v173, v111);
										v184 = bic_r(v181, v183);
										v188 = shlv64(v171, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v173, v111))), R([vdupq_n_u32(0); 1]))), splat(63)));
										v196 = bsl_w(v137, orr_r(v128, bsl_w(v181, bsl_w(v184, shrv64(v171, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v111, v173))), R([vdupq_n_u32(0); 1]))), splat(63))), v188), splat64(0u64 as u64))), v128);
										v197 = bic_r(v137, v99);
										v198 = any(&v197);
										if v198 {
											v201 = bsl_r(v197, add_r(v127, splat(1u32 as u32)), v127);
											(v126, v127, v128) = (v197, v201, v196);
											continue 'l9;
										} else {
											v131 = v196;
											break 'b18;
										}
									} else {
										v131 = v128;
										break 'b18;
									}
								} else {
									v131 = v128;
									break 'b18;
								}
							}
							v132 = bsl_w(v100, v131, splat64(0u64 as u64));
							v133 = orr_r(v99, v100);
							(v104, v105, v106) = (v133, v131, v132);
							break 'b8;
						}
					} else {
						(v104, v105, v106) = (v99, splat64(0u64 as u64), splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v104, v105, v106) = (v15, splat64(0u64 as u64), splat64(v26 as u64));
					break 'b8;
				}
			}
			v107 = bic_r(v7, v104);
			v108 = any(&v107);
			if v108 {
				'b20: {
					v205 = ceq_r(v57, splat(2u32 as u32));
					v206 = and_r(v107, v205);
					v207 = any(&v206);
					if v207 {
						v211 = ceq_r(a4, splat(0u32 as u32));
						v212 = bic_r(v206, v211);
						v213 = bsl_r(v212, v69, v61);
						v215 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v216 = cat_w(v213, R([vdupq_n_u32(0); 1]));
						v218 = lo::<1, 2>(bsl_w(v206, { let w0 = l64(v215); let w1 = l64(v216); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
						v219 = add64(v215, splat64(63u64 as u64));
						v221 = add64(bsl_w(v206, { let w0 = l64(v219); let w1 = l64(v216); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
						v224 = lt64(v221, cat_w(v73, R([vdupq_n_u32(0); 1])));
						v225 = bic_r(v206, v224);
						v227 = bsl_r(v225, v73, (lo::<1, 2>(v221)));
						(v236, v237, v238) = (v206, v218, v105);
						'l19: loop {
							'b30: {
								v239 = any(&v236);
								if v239 {
									v247 = clt_r(v237, v227);
									v248 = and_r(v236, v247);
									v249 = any(&v248);
									if v249 {
										'b40: {
											v252 = ib5c446537c4d6aa5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v248, a0, a3, v237);
											v253 = and_r(v248, v211);
											v254 = bic_r(v248, v211);
											v255 = any(&v253);
											if v255 {
												v258 = i32c0f2caf83a0193(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v253, a0, a3, v252);
												v259 = v258;
												v261 = sub64(v259, v77);
												v264 = v261;
												break 'b40;
											} else {
												v264 = splat64(v26 as u64);
												break 'b40;
											}
										}
										v266 = bsl_w(v254, cat_w(v252, R([vdupq_n_u32(0); 1])), v264);
										v268 = mul64(cat_w(v237, R([vdupq_n_u32(0); 1])), v216);
										v270 = ge64(v268, add64(v215, splat64(64u64 as u64)));
										v274 = orr_r(v270, ge64(v215, add64(v268, v216)));
										v275 = and_r(v248, v274);
										v276 = bic_r(v248, v275);
										v278 = ge64(v268, v215);
										v279 = bic_r(v276, v278);
										v283 = shlv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v268, v215))), R([vdupq_n_u32(0); 1]))), splat(63)));
										v291 = bsl_w(v248, orr_r(v238, bsl_w(v276, bsl_w(v279, shrv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v215, v268))), R([vdupq_n_u32(0); 1]))), splat(63))), v283), splat64(0u64 as u64))), v238);
										v292 = bic_r(v248, v104);
										v293 = any(&v292);
										if v293 {
											v296 = bsl_r(v292, add_r(v237, splat(1u32 as u32)), v237);
											(v236, v237, v238) = (v292, v296, v291);
											continue 'l19;
										} else {
											v241 = v291;
											break 'b30;
										}
									} else {
										v241 = v238;
										break 'b30;
									}
								} else {
									v241 = v238;
									break 'b30;
								}
							}
							v242 = bic_r(v206, v104);
							v243 = bsl_w(v242, v241, v106);
							v244 = orr_r(v104, v242);
							(v230, v231, v232) = (v244, v241, v243);
							break 'b20;
						}
					} else {
						(v230, v231, v232) = (v104, v105, v106);
						break 'b20;
					}
				}
				v233 = bic_r(v107, v230);
				v234 = any(&v233);
				if v234 {
					'b39: {
						v300 = ceq_r(v57, splat(4u32 as u32));
						v301 = and_r(v233, v300);
						v302 = any(&v301);
						if v302 {
							'b42: {
								v306 = lda_u64(add64(a0, splat64(248u64 as u64)), v301);
								v308 = ceq_r(a4, splat(0u32 as u32));
								v309 = and_r(v301, v308);
								v310 = any(&v309);
								if v310 {
									v320 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									(v329, v330, v331) = (v309, v73, splat(0u32 as u32));
									'l41: loop {
										'b55: {
											v332 = any(&v329);
											if v332 {
												v338 = cgt_r(sub_r(v330, v331), splat(1u32 as u32));
												v339 = and_r(v329, v338);
												v340 = any(&v339);
												if v340 {
													v344 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v330).0[r], vdupq_n_s32(-1))));
													v346 = lda_u32(add64(a3, splat64(24u64 as u64)), v339);
													v348 = lda_u32(add64(a3, splat64(28u64 as u64)), v339);
													v354 = lda_u64(add64(v306, cat_w(add_r(add_r(v346, mul_r(v344, v348)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v339);
													v356 = ge64(v320, v354);
													v357 = and_r(v339, v356);
													v358 = bic_r(v339, v356);
													v359 = bsl_r(v357, v344, v331);
													v360 = bsl_r(v358, v344, v330);
													v361 = bic_r(v339, v230);
													(v329, v330, v331) = (v361, v360, v359);
													continue 'l41;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										}
										v334 = bic_r(v309, v230);
										(v364, v365, v366, v367) = (v334, v331, v15, v231);
										'l61: loop {
											'b78: {
												v368 = any(&v364);
												if v368 {
													v375 = clt_r(v365, v73);
													v376 = and_r(v364, v375);
													v377 = any(&v376);
													if v377 {
														'b98: {
															v381 = lda_u32(add64(a3, splat64(24u64 as u64)), v376);
															v383 = lda_u32(add64(a3, splat64(28u64 as u64)), v376);
															v385 = add_r(v381, mul_r(v365, v383));
															v389 = lda_u64(add64(v306, cat_w(add_r(v385, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v376);
															v390 = add64(v320, splat64(64u64 as u64));
															v392 = ge64(v389, v390);
															v393 = and_r(v376, v392);
															v394 = orr_r(v366, v393);
															v395 = bic_r(v376, v394);
															v396 = bic_r(v395, v230);
															v397 = any(&v396);
															if v397 {
																v402 = lda_u64(add64(v306, cat_w(v385, R([vdupq_n_u32(0); 1]))), v396);
																v406 = lda_u64(add64(v306, cat_w(add_r(v385, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v396);
																v407 = v406;
																v408 = v402;
																v409 = sub64(v407, v408);
																v410 = { let w0 = l64(v409); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																v412 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v410)));
																v413 = mul_r(v365, splat(128u32 as u32));
																v414 = sub_r(v65, v413);
																v416 = clt_r(splat(128u32 as u32), v414);
																v417 = bic_r(v396, v416);
																v418 = bsl_r(v417, v414, splat(128u32 as u32));
																v420 = ceq_r(v412, splat(0u32 as u32));
																v421 = and_r(v396, v420);
																v422 = bic_r(v396, v394);
																v423 = bic_r(v422, v421);
																v424 = bic_r(v423, v230);
																v425 = any(&v424);
																if v425 {
																	'b110: {
																		v431 = ge64(v389, v320);
																		v432 = bic_r(v424, v431);
																		v433 = any(&v432);
																		if v433 {
																			v436 = sub64(v320, v389);
																			v437 = cat_w(v412, R([vdupq_n_u32(0); 1]));
																			v440 = bsl_r(v432, (lo::<1, 2>(bsl_w(v432, { let w0 = l64(v436); let w1 = l64(v437); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(0u32 as u32));
																			v443 = v440;
																			break 'b110;
																		} else {
																			v443 = splat(0u32 as u32);
																			break 'b110;
																		}
																	}
																	v444 = add64(v320, splat64(63u64 as u64));
																	v445 = sub64(v444, v389);
																	v446 = cat_w(v412, R([vdupq_n_u32(0); 1]));
																	v449 = add_r((lo::<1, 2>(bsl_w(v424, { let w0 = l64(v445); let w1 = l64(v446); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																	v451 = clt_r(v418, v449);
																	v452 = bic_r(v424, v451);
																	v453 = bsl_r(v452, v449, v418);
																	v455 = lt64(v444, v389);
																	v456 = and_r(v424, v455);
																	v457 = bsl_r(v456, splat(0u32 as u32), v453);
																	(v459, v460, v461) = (v424, v443, v367);
																	'l116: loop {
																		v462 = any(&v459);
																		if v462 {
																			v465 = clt_r(v460, v457);
																			v466 = and_r(v459, v465);
																			v467 = any(&v466);
																			if v467 {
																				v471 = i32c0f2caf83a0193(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v466, a0, a3, add_r(v413, v460));
																				v473 = sub64(v471, v408);
																				v476 = add64(v389, mul64(cat_w(v460, R([vdupq_n_u32(0); 1])), v446));
																				v477 = ge64(v476, v390);
																				v481 = orr_r(v477, ge64(v320, add64(v476, v446)));
																				v482 = and_r(v466, v481);
																				v483 = bic_r(v466, v482);
																				v485 = ge64(v476, v320);
																				v486 = bic_r(v483, v485);
																				v490 = shlv64(v473, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v476, v320))), R([vdupq_n_u32(0); 1]))), splat(63)));
																				v498 = bsl_w(v466, orr_r(v461, bsl_w(v483, bsl_w(v486, shrv64(v473, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v320, v476))), R([vdupq_n_u32(0); 1]))), splat(63))), v490), splat64(0u64 as u64))), v461);
																				v499 = bic_r(v466, v230);
																				v500 = any(&v499);
																				if v500 {
																					v504 = bsl_r(v499, add_r(v460, splat(1u32 as u32)), v460);
																					(v459, v460, v461) = (v499, v504, v498);
																					continue 'l116;
																				} else {
																					v428 = v498;
																					break 'b98;
																				}
																			} else {
																				v428 = v461;
																				break 'b98;
																			}
																		} else {
																			v428 = v461;
																			break 'b98;
																		}
																	}
																} else {
																	v428 = v367;
																	break 'b98;
																}
															} else {
																v428 = v367;
																break 'b98;
															}
														}
														if v397 {
															v508 = bsl_r(v396, add_r(v365, splat(1u32 as u32)), v365);
															(v364, v365, v366, v367) = (v396, v508, v394, v428);
															continue 'l61;
														} else {
															v370 = v428;
															break 'b78;
														}
													} else {
														v370 = v367;
														break 'b78;
													}
												} else {
													v370 = v367;
													break 'b78;
												}
											}
											v371 = bsl_w(v334, v370, v232);
											v372 = orr_r(v230, v334);
											(v323, v324, v325) = (v372, v370, v371);
											break 'b42;
										}
									}
								} else {
									(v323, v324, v325) = (v230, v231, v232);
									break 'b42;
								}
							}
							v326 = bic_r(v301, v323);
							v327 = any(&v326);
							if v327 {
								'b63: {
									v512 = cgt_r(v61, splat(0u32 as u32));
									v513 = and_r(v326, v512);
									v514 = any(&v513);
									if v514 {
										v518 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
										v519 = cat_w(v61, R([vdupq_n_u32(0); 1]));
										v521 = lo::<1, 2>(bsl_w(v513, { let w0 = l64(v518); let w1 = l64(v519); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v522 = add64(v518, splat64(63u64 as u64));
										v524 = add64(bsl_w(v513, { let w0 = l64(v522); let w1 = l64(v519); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
										v527 = lt64(v524, cat_w(v73, R([vdupq_n_u32(0); 1])));
										v528 = bic_r(v513, v527);
										v530 = bsl_r(v528, v73, (lo::<1, 2>(v524)));
										(v552, v553, v554) = (v513, v521, v324);
										'l62: loop {
											v555 = any(&v552);
											if v555 {
												v558 = clt_r(v553, v530);
												v559 = and_r(v552, v558);
												v560 = any(&v559);
												if v560 {
													v564 = mul64(cat_w(v553, R([vdupq_n_u32(0); 1])), v519);
													v566 = lda_u32(add64(a3, splat64(24u64 as u64)), v559);
													v568 = lda_u32(add64(a3, splat64(28u64 as u64)), v559);
													v573 = lda_u64(add64(v306, cat_w(add_r(v566, mul_r(v553, v568)), R([vdupq_n_u32(0); 1]))), v559);
													v574 = v573;
													v576 = sub64(v574, v77);
													v578 = ge64(v564, add64(v518, splat64(64u64 as u64)));
													v582 = orr_r(v578, ge64(v518, add64(v564, v519)));
													v583 = and_r(v559, v582);
													v584 = bic_r(v559, v583);
													v586 = ge64(v564, v518);
													v587 = bic_r(v584, v586);
													v591 = shlv64(v576, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v564, v518))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v599 = bsl_w(v559, orr_r(v554, bsl_w(v584, bsl_w(v587, shrv64(v576, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v518, v564))), R([vdupq_n_u32(0); 1]))), splat(63))), v591), splat64(0u64 as u64))), v554);
													v600 = bic_r(v559, v323);
													v601 = any(&v600);
													if v601 {
														v605 = bsl_r(v600, add_r(v553, splat(1u32 as u32)), v553);
														(v552, v553, v554) = (v600, v605, v599);
														continue 'l62;
													} else {
														v533 = v599;
														break 'b63;
													}
												} else {
													v533 = v554;
													break 'b63;
												}
											} else {
												v533 = v554;
												break 'b63;
											}
										}
									} else {
										v533 = v324;
										break 'b63;
									}
								}
								v534 = cat_w(v73, R([vdupq_n_u32(0); 1]));
								v540 = mul64(add64(shr64(add64(mul64(v534, cat_w(v61, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
								v542 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v543 = add64(v542, splat64(64u64 as u64));
								v545 = ge64(v540, v543);
								v546 = and_r(v326, v545);
								v547 = bsl_w(v546, v533, v325);
								v548 = orr_r(v323, v546);
								v549 = bic_r(v326, v548);
								v550 = any(&v549);
								if v550 {
									'b91: {
										v609 = lt64(v540, v542);
										v610 = and_r(v549, v609);
										v611 = bic_r(v549, v609);
										v612 = any(&v610);
										if v612 {
											v615 = sub64(v542, v540);
											v616 = cat_w(v69, R([vdupq_n_u32(0); 1]));
											v618 = lo::<1, 2>(bsl_w(v610, { let w0 = l64(v615); let w1 = l64(v616); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
											v621 = v618;
											break 'b91;
										} else {
											v621 = splat(v28 as u32);
											break 'b91;
										}
									}
									v622 = bsl_r(v611, splat(0u32 as u32), v621);
									v624 = sub64(add64(v542, splat64(63u64 as u64)), v540);
									v625 = cat_w(v69, R([vdupq_n_u32(0); 1]));
									v628 = add_r((lo::<1, 2>(bsl_w(v549, { let w0 = l64(v624); let w1 = l64(v625); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
									v630 = clt_r(v73, v628);
									v631 = bic_r(v549, v630);
									v632 = bsl_r(v631, v628, v73);
									(v634, v635, v636) = (v549, v622, v533);
									'l99: loop {
										'b113: {
											v637 = any(&v634);
											if v637 {
												v644 = clt_r(v635, v632);
												v645 = and_r(v634, v644);
												v646 = any(&v645);
												if v646 {
													v650 = lda_u32(add64(a3, splat64(24u64 as u64)), v645);
													v652 = lda_u32(add64(a3, splat64(28u64 as u64)), v645);
													v654 = add_r(v650, mul_r(v635, v652));
													v658 = lda_u64(add64(v306, cat_w(add_r(v654, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v645);
													v659 = v658;
													v662 = lda_u64(add64(v306, cat_w(v654, R([vdupq_n_u32(0); 1]))), v645);
													v664 = sub64(v659, v662);
													v665 = { let w0 = l64(v664); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
													v667 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v665)));
													v671 = lda_u64(add64(v306, cat_w(add_r(v654, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v645);
													v672 = shl64(v671, (7u64 as u32) % 64);
													v674 = orr_r(v672, cat_w(v667, R([vdupq_n_u32(0); 1])));
													v677 = add64(v540, mul64(cat_w(v635, R([vdupq_n_u32(0); 1])), v625));
													v678 = ge64(v677, v543);
													v682 = orr_r(v678, ge64(v542, add64(v677, v625)));
													v683 = and_r(v645, v682);
													v684 = bic_r(v645, v683);
													v686 = ge64(v677, v542);
													v687 = bic_r(v684, v686);
													v691 = shlv64(v674, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v677, v542))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v699 = bsl_w(v645, orr_r(v636, bsl_w(v684, bsl_w(v687, shrv64(v674, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v542, v677))), R([vdupq_n_u32(0); 1]))), splat(63))), v691), splat64(0u64 as u64))), v636);
													v700 = bic_r(v645, v548);
													v701 = any(&v700);
													if v701 {
														v705 = bsl_r(v700, add_r(v635, splat(1u32 as u32)), v635);
														(v634, v635, v636) = (v700, v705, v699);
														continue 'l99;
													} else {
														v639 = v699;
														break 'b113;
													}
												} else {
													v639 = v636;
													break 'b113;
												}
											} else {
												v639 = v636;
												break 'b113;
											}
										}
										v640 = bsl_w(v549, v639, v547);
										v641 = orr_r(v548, v549);
										(v313, v314, v315) = (v641, v639, v640);
										break 'b39;
									}
								} else {
									(v313, v314, v315) = (v548, v533, v547);
									break 'b39;
								}
							} else {
								(v313, v314, v315) = (v323, v324, v325);
								break 'b39;
							}
						} else {
							(v313, v314, v315) = (v230, v231, v232);
							break 'b39;
						}
					}
					v316 = bic_r(v233, v313);
					v317 = any(&v316);
					if v317 {
						'b60: {
							v709 = ceq_r(v57, splat(5u32 as u32));
							v710 = and_r(v316, v709);
							v711 = any(&v710);
							if v711 {
								'b65: {
									v715 = lda_u64(add64(a0, splat64(248u64 as u64)), v710);
									v717 = lda_u32(add64(a0, splat64(304u64 as u64)), v710);
									v719 = add64(v715, cat_w(v717, R([vdupq_n_u32(0); 1])));
									v720 = mul_r(splat(8u32 as u32), a5);
									v722 = lda_u32(add64(a0, splat64(312u64 as u64)), v710);
									v725 = add64(v719, cat_w(mul_r(v720, v722), R([vdupq_n_u32(0); 1])));
									v727 = ceq_r(a4, splat(1u32 as u32));
									v728 = and_r(v710, v727);
									v729 = any(&v728);
									if v729 {
										v738 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
										v739 = cat_w(v61, R([vdupq_n_u32(0); 1]));
										v741 = lo::<1, 2>(bsl_w(v728, { let w0 = l64(v738); let w1 = l64(v739); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v742 = add64(v738, splat64(63u64 as u64));
										v744 = add64(bsl_w(v728, { let w0 = l64(v742); let w1 = l64(v739); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
										v747 = lt64(v744, cat_w(v73, R([vdupq_n_u32(0); 1])));
										v748 = bic_r(v728, v747);
										v750 = bsl_r(v748, v73, (lo::<1, 2>(v744)));
										(v759, v760, v761) = (v728, v741, v314);
										'l64: loop {
											'b85: {
												v762 = any(&v759);
												if v762 {
													v770 = clt_r(v760, v750);
													v771 = and_r(v759, v770);
													v772 = any(&v771);
													if v772 {
														v776 = mul64(cat_w(v760, R([vdupq_n_u32(0); 1])), v739);
														v780 = lda_u64(add64(v725, cat_w(mul_r(splat(8u32 as u32), v760), R([vdupq_n_u32(0); 1]))), v771);
														v781 = v780;
														v783 = sub64(v781, v77);
														v785 = ge64(v776, add64(v738, splat64(64u64 as u64)));
														v789 = orr_r(v785, ge64(v738, add64(v776, v739)));
														v790 = and_r(v771, v789);
														v791 = bic_r(v771, v790);
														v793 = ge64(v776, v738);
														v794 = bic_r(v791, v793);
														v798 = shlv64(v783, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v776, v738))), R([vdupq_n_u32(0); 1]))), splat(63)));
														v806 = bsl_w(v771, orr_r(v761, bsl_w(v791, bsl_w(v794, shrv64(v783, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v738, v776))), R([vdupq_n_u32(0); 1]))), splat(63))), v798), splat64(0u64 as u64))), v761);
														v807 = bic_r(v771, v313);
														v808 = any(&v807);
														if v808 {
															v812 = bsl_r(v807, add_r(v760, splat(1u32 as u32)), v760);
															(v759, v760, v761) = (v807, v812, v806);
															continue 'l64;
														} else {
															v764 = v806;
															break 'b85;
														}
													} else {
														v764 = v761;
														break 'b85;
													}
												} else {
													v764 = v761;
													break 'b85;
												}
											}
											v765 = bic_r(v728, v313);
											v766 = bsl_w(v765, v764, v315);
											v767 = orr_r(v313, v765);
											(v753, v754, v755) = (v767, v764, v766);
											break 'b65;
										}
									} else {
										(v753, v754, v755) = (v313, v314, v315);
										break 'b65;
									}
								}
								v756 = bic_r(v710, v753);
								v757 = any(&v756);
								if v757 {
									v816 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v817 = cat_w(v69, R([vdupq_n_u32(0); 1]));
									v819 = lo::<1, 2>(bsl_w(v756, { let w0 = l64(v816); let w1 = l64(v817); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v820 = add64(v816, splat64(63u64 as u64));
									v822 = add64(bsl_w(v756, { let w0 = l64(v820); let w1 = l64(v817); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v825 = lt64(v822, cat_w(v65, R([vdupq_n_u32(0); 1])));
									v826 = bic_r(v756, v825);
									v828 = bsl_r(v826, v65, (lo::<1, 2>(v822)));
									(v831, v832, v833) = (v756, v819, v754);
									'l86: loop {
										'b102: {
											v834 = any(&v831);
											if v834 {
												v841 = clt_r(v832, v828);
												v842 = and_r(v831, v841);
												v843 = any(&v842);
												if v843 {
													v846 = i32c0f2caf83a0193(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v842, a0, a3, v832);
													v847 = v846;
													(v850, v851, v852) = (v842, splat(0u32 as u32), v73);
													'l109: loop {
														'b121: {
															v853 = any(&v850);
															if v853 {
																v885 = clt_r(v851, v852);
																v886 = and_r(v850, v885);
																v887 = any(&v886);
																if v887 {
																	v891 = R(core::array::from_fn(|r| vshlq_u32(add_r(v851, v852).0[r], vdupq_n_s32(-1))));
																	v895 = lda_u64(add64(v725, cat_w(mul_r(splat(8u32 as u32), v891), R([vdupq_n_u32(0); 1]))), v886);
																	v898 = lt64s(v895, v847);
																	v899 = and_r(v886, v898);
																	v900 = bic_r(v886, v898);
																	v902 = bsl_r(v899, add_r(v891, splat(1u32 as u32)), v851);
																	v903 = bsl_r(v900, v891, v852);
																	v904 = bic_r(v886, v753);
																	(v850, v851, v852) = (v904, v902, v903);
																	continue 'l109;
																} else {
																	break 'b121;
																}
															} else {
																break 'b121;
															}
														}
														v855 = bic_r(v842, v753);
														v857 = mul64(cat_w(v832, R([vdupq_n_u32(0); 1])), v817);
														v858 = cat_w(v851, R([vdupq_n_u32(0); 1]));
														v860 = ge64(v857, add64(v816, splat64(64u64 as u64)));
														v864 = orr_r(v860, ge64(v816, add64(v857, v817)));
														v865 = and_r(v855, v864);
														v866 = bic_r(v855, v865);
														v868 = ge64(v857, v816);
														v869 = bic_r(v866, v868);
														v873 = shlv64(v858, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v857, v816))), R([vdupq_n_u32(0); 1]))), splat(63)));
														v881 = bsl_w(v855, orr_r(v833, bsl_w(v866, bsl_w(v869, shrv64(v858, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v816, v857))), R([vdupq_n_u32(0); 1]))), splat(63))), v873), splat64(0u64 as u64))), v833);
														v882 = any(&v855);
														if v882 {
															v908 = bsl_r(v855, add_r(v832, splat(1u32 as u32)), v832);
															(v831, v832, v833) = (v855, v908, v881);
															continue 'l86;
														} else {
															v836 = v881;
															break 'b102;
														}
													}
												} else {
													v836 = v833;
													break 'b102;
												}
											} else {
												v836 = v833;
												break 'b102;
											}
										}
										v837 = bsl_w(v756, v836, v755);
										v838 = orr_r(v753, v756);
										(v732, v733) = (v838, v837);
										break 'b60;
									}
								} else {
									(v732, v733) = (v753, v755);
									break 'b60;
								}
							} else {
								(v732, v733) = (v313, v315);
								break 'b60;
							}
						}
						v734 = bic_r(v316, v732);
						v735 = bsl_w(v734, splat64(0u64 as u64), v733);
						v95 = v735;
						break 'b5;
					} else {
						v95 = v315;
						break 'b5;
					}
				} else {
					v95 = v232;
					break 'b5;
				}
			} else {
				v95 = v106;
				break 'b5;
			}
		} else {
			v93 = i032f4aae7aee8517(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v38, v42, a2, v47, a4, a5, a6);
			v95 = v93;
			break 'b5;
		}
	}
	return v95;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedf4e02cad6827a3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = shr64(a1, (32u64 as u32) % 64);
	v10 = and_r(a1, splat64(4294967295u64 as u64));
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, v10);
	v19 = add64(v17, mul64(v8, v9));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, v10);
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee30798a87ecade1(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee33512e725af3c0(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `probe_built`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee5ec6016a56228a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v48: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	'b5: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a4)[first(&v2)] as u64);
		v18 = eq64(a4, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				sta_u64(a4, v2, splat64(0u64 as u64));
				v25 = ceq_r(a3, splat(0u32 as u32));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					v33 = i413350abd7c330be(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v26, a0, a1, a2, a3);
					(v36, v37) = (v26, v33);
					break 'b6;
				} else {
					(v36, v37) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v38 = bic_r(v2, v36);
			v39 = any(&v38);
			if v39 {
				(v43, v44, v45) = (v38, a1, splat64(0u64 as u64));
				'l9: loop {
					'b14: {
						v46 = any(&v43);
						if v46 {
							v51 = cne_r(v44, splat(4294967295u32 as u32));
							v52 = and_r(v43, v51);
							v53 = any(&v52);
							if v53 {
								'b17: {
									v56 = fla(cx.fp as u64 + 7168, 80);
									v57 = fla(cx.fp as u64 + 9728, 80);
									v58 = (l64(a0)[first(&v52)] as u64);
									v60 = eq64(a0, splat64(v58 as u64));
									v61 = bic_r(v52, v60);
									v62 = any(&v61);
									if v62 {
										i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v52, a0, v44);
										v66 = fla(cx.fp as u64 + 21504, 80);
										cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 21504), iota(0), 80), &v52, 80);
										break 'b17;
									} else {
										if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v52, v58, v44);
										v70 = fla(cx.fp as u64 + 21504, 80);
										cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 21504), iota(0), 80), &v52, 80);
										break 'b17;
									}
								}
								'b20: {
									cpy(at((cx.fp as u64 + 7168), iota(0), 80), at((cx.fp as u64 + 9728), iota(0), 80), &v52, 80);
									v75 = bsl_w(v52, add64(v45, splat64(1u64 as u64)), v45);
									v76 = i0b0b84a57b819e47(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v52, v56, a2, a3);
									v78 = ceq_r(v76, R([vdupq_n_u32(0); 1]));
									v79 = and_r(v52, v78);
									v80 = any(&v79);
									if v80 {
										v82 = fla(cx.fp as u64 + 7216, 80);
										v83 = ld_u32(((cx.fp as u64 + 7216)) as *const u8, iota(0), 80);
										v84 = fla(cx.fp as u64 + 7212, 80);
										v85 = ld_u32(((cx.fp as u64 + 7212)) as *const u8, iota(0), 80);
										v87 = cat_w(sub_r(v83, v85), R([vdupq_n_u32(0); 1]));
										v88 = lda_u64(a4, v79);
										sta_u64(a4, v79, add64(v88, v87));
										break 'b20;
									} else {
										break 'b20;
									}
								}
								v93 = fla(cx.fp as u64 + 7220, 80);
								v94 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
								v95 = bsl_r(v52, v94, v44);
								v96 = bic_r(v52, v36);
								(v43, v44, v45) = (v96, v95, v75);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
					v48 = bsl_w(v38, v45, v37);
					v31 = v48;
					break 'b5;
				}
			} else {
				v31 = v37;
				break 'b5;
			}
		} else {
			v29 = i93758ecefb3f6df4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, a3, v16);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieea620fbc8e48a76(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	v1 = k;
	v15 = (l64(a0)[first(&v1)] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v1, v17);
	v19 = (l64(a1)[first(&v1)] as u64);
	v21 = eq64(a1, splat64(v19 as u64));
	v22 = bic_r(v1, v21);
	v23 = orr_r(v18, v22);
	v24 = (l64(a2)[first(&v1)] as u64);
	v26 = eq64(a2, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = orr_r(v23, v27);
	v29 = any(&v28);
	if v29 {
		'b5: {
			v31 = fla(cx.fp as u64 + 3584, 480);
			cpy(at((cx.fp as u64 + 3584), iota(0), 480), l64(a2), &v1, 480);
			v33 = fla(cx.fp as u64 + 3804, 480);
			v34 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
			v35 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v36 = lda_u64(a1, v1);
			v38 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
			v42 = add64(v36, cat_w(add_r(v38, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 1])));
			v43 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 480);
			v44 = cge_r(v35, v43);
			v45 = v44;
			v46 = bic_r(v1, v45);
			v47 = any(&v46);
			if v47 {
				v51 = fla(cx.fp as u64 + 20224, 480);
				cpy(at((cx.fp as u64 + 20224), iota(0), 480), at((cx.fp as u64 + 3584), iota(0), 480), &v46, 480);
				v53 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v46, a0, v51, v35);
				v57 = lda_u32(add64(a0, cat_w(add_r(v53, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v59 = bsl_r(v46, cne_r(v57, splat(0u32 as u32)), v44);
				v62 = v59;
				break 'b5;
			} else {
				v62 = v44;
				break 'b5;
			}
		}
		'b8: {
			v63 = v62;
			v64 = bic_r(v1, v63);
			v65 = any(&v64);
			if v65 {
				v67 = add64(v31, splat64(232u64 as u64));
				v68 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 480);
				v69 = bsl_r(v64, { let w0 = words1(a3); let w1 = words1(v68); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
				v70 = add64(v31, splat64(56u64 as u64));
				v71 = cat_w(v35, R([vdupq_n_u32(0); 1]));
				v73 = add64(v70, mul64(v71, splat64(32u64 as u64)));
				v74 = add64(v31, splat64(16u64 as u64));
				v77 = lda_u32(add64(v74, mul64(v71, splat64(4u64 as u64))), v64);
				v78 = i3d30e8bb984302ce(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v64, v67, v69, v73, v77);
				v79 = bsl_w(v64, v78, splat64(0u64 as u64));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(0u64 as u64);
				break 'b8;
			}
		}
		sta_u64(v42, v1, v82);
		return ;
	} else {
		i7739b445f44300f2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3);
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieec1b461b3a6f07c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v138: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v167: R<1>;
	let mut v152: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v210: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v24 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
		v26 = add64(shrv64(v22, and_r(lo::<1, 2>(v24), splat(63))), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v27)));
		v35 = sub64(v22, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v24), splat(63))));
		v36 = add_r(a2, v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<1, 2>(shrv64(v35, and_r(lo::<1, 2>(cat_w(v39, R([vdupq_n_u32(0); 1]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<1, 2>(v35)), v52);
		v57 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = i09983e0c485200f1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(a1, and_r((lo::<1, 2>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, a1), 1);
				v83 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, a1, a2, a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				v88 = cne_r(and_r(ceq_r(v82, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v89 = and_r(v67, v88);
				v90 = bic_r(v67, v88);
				v91 = any(&v89);
				if v91 {
					'b14: {
						v98 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v84), 1);
						v99 = bsl_r(v89, v98, splat(0u32 as u32));
						v101 = bsl_w(v89, cat_w(v99, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v102 = add_r(a1, splat(4u32 as u32));
						v105 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v102), 1);
						v106 = bsl_r(v89, v105, splat(0u32 as u32));
						v110 = cne_r(and_r(ceq_r(v106, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v111 = and_r(v89, v110);
						v112 = bic_r(v89, v110);
						v113 = bsl_w(v111, v101, splat64(0u64 as u64));
						v114 = any(&v112);
						if v114 {
							'b17: {
								v128 = cne_r(and_r(ceq_r(v106, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v129 = and_r(v112, v128);
								v130 = bic_r(v112, v128);
								v133 = bsl_w(v129, sx64(v99), splat64(0u64 as u64));
								v134 = any(&v130);
								if v134 {
									'b19: {
										v144 = bsl_r(v130, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v106.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v147 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v130, v144), 1);
										v148 = bsl_r(v130, v147, splat(0u32 as u32));
										if v134 {
											(v154, v155, v156, v157, v158) = (v130, splat(0u32 as u32), v148, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v155, v156), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v154, v162);
													v164 = bic_r(v154, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v155, R(core::array::from_fn(|r| vshlq_u32(sub_r(v156, v155).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v176 = add_r(add_r(v144, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v179 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v176), 1);
														v181 = and_r(cle_r(v179, a3), splat(1));
														v182 = add_r(v173, splat(1u32 as u32));
														v184 = cne_r(v181, splat((0i64 as i32) as u32));
														v185 = bic_r(v163, v184);
														v186 = bsl_r(v185, v155, v182);
														v187 = bsl_r(v185, v173, v156);
														v188 = bsl_r(v163, v186, v155);
														v189 = bsl_r(v163, v187, v156);
														(v192, v193) = (v188, v189);
														break 'b24;
													} else {
														(v192, v193) = (v155, v156);
														break 'b24;
													}
												}
												v194 = bsl_r(v164, v192, v157);
												v195 = orr_r(v158, v164);
												v196 = bic_r(v154, v195);
												v197 = any(&v196);
												if v197 {
													(v154, v155, v156, v157, v158) = (v196, v192, v193, v194, v195);
													continue 'l18;
												} else {
													v167 = v194;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v134 {
										v203 = add_r(add_r(v144, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v206 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v130, v203), 1);
										v210 = bsl_w(v130, orr_r(shl64(cat_w(v206, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v101), v133);
										v151 = v210;
										break 'b17;
									} else {
										v151 = v133;
										break 'b17;
									}
								} else {
									v151 = v133;
									break 'b17;
								}
							}
							v152 = bsl_w(v112, v151, v113);
							v137 = v152;
							break 'b14;
						} else {
							v137 = v113;
							break 'b14;
						}
					}
					v138 = bsl_w(v89, v137, splat64(0u64 as u64));
					v117 = v138;
					break 'b11;
				} else {
					v117 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v120 = ld_u64(base_on(&v90, 0u64.wrapping_add((a0 as u64))), ix_on(v90, v84), 1);
			v122 = bsl_w(v67, bsl_w(v90, v120, v117), v77);
			v94 = v122;
			break 'b8;
		} else {
			v94 = v77;
			break 'b8;
		}
	}
	return v94;
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieec77426a57d29ae(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v1);
			v20 = i4f71221a7a5d2b49(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v17, v18, v19, a1);
			(v26, v27, v28, v29) = (v1, v20, v5, splat64((0i64 as i64) as u64));
			'l3: loop {
				v30 = any(&v26);
				if v30 {
					v33 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v26, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v39 = ceq_r(v27, a2);
							v40 = and_r(v34, v39);
							v41 = orr_r(v28, v40);
							v42 = bic_r(v34, v41);
							v43 = any(&v42);
							if v43 {
								v46 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, v27);
								v47 = v46;
								v48 = and_r(v42, v47);
								v50 = bsl_w(v48, add64(v29, splat64((1i64 as i64) as u64)), v29);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v29;
								break 'b11;
							}
						}
						if v43 {
							v55 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, a1, v27);
							v56 = bsl_r(v42, v55, v27);
							(v26, v27, v28, v29) = (v42, v56, v41, v53);
							continue 'l3;
						} else {
							v24 = v53;
							break 'b4;
						}
					} else {
						v24 = v29;
						break 'b4;
					}
				} else {
					v24 = v29;
					break 'b4;
				}
			}
		} else {
			v22 = i5c8bdaa52afb781d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef0ac403bdfc1d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief0453d77d9ac769(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief3097be4cacf543(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v4, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v4, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v38);
		v40 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v4, 64);
		v42 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v4);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v52 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v47);
				v56 = lda_u32(add64(v50, splat64(24u64 as u64)), v47);
				v58 = clt_r(v56, v54);
				v59 = bic_r(v47, v58);
				v60 = bsl_r(v59, splat(0u32 as u32), v54);
				v61 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v62 = fla(cx.fp as u64 + 25600, 216);
				v63 = (l64(v11)[first(&v47)] as u64);
				v65 = eq64(v11, splat64(v63 as u64));
				v66 = bic_r(v47, v65);
				v67 = any(&v66);
				if v67 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v11);
					v73 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v63);
					v77 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v80 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v81 = fla(cx.fp as u64 + 32512, 216);
				if v67 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v11);
					v84 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v63);
					v88 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			v92 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v93 = add_r(v80, v92);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v95 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(4u64 as u64)), v47);
			v98 = mul_r(v93, v97);
			v100 = lda_u32(add64(v61, splat64(32u64 as u64)), v47);
			v102 = clt_r(v100, v98);
			v103 = bic_r(v47, v102);
			v106 = bsl_r(v47, add_r(v60, bsl_r(v103, splat(0u32 as u32), v98)), splat(0u32 as u32));
			v70 = v106;
			break 'b8;
		} else {
			v70 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v70;
}

/// `text_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief3d5f8ab56fa4d7(cx: Cx, k: R<1>, a0: u64, a1: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v37: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = fla(cx.fp as u64 + 1536, 40);
	v15 = (cx.fp as u64 + 8448);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v15 as u64) as *mut u8, 24); }
	v17 = (cx.fp as u64 + 8472);
	(((v17 as u64)) as *mut u32).write_unaligned(v11);
	v19 = (cx.fp as u64 + 8476);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = (cx.fp as u64 + 8480);
	(((v21 as u64)) as *mut u32).write_unaligned(0u32);
	v23 = (cx.fp as u64 + 8484);
	(((v23 as u64)) as *mut u32).write_unaligned(0u32);
	v25 = (cx.fp as u64 + 9728);
	{ let f = [(v15 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v25 as u64) as *mut u8, 40); }
	v27 = (cx.fp as u64 + 2816);
	{ let f = [(v25 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v27 as u64) as *mut u8, 40); }
	cpy(at((cx.fp as u64 + 1536), iota(0), 40), [(v27 as u64); 8], &v1, 40);
	v30 = fla(cx.fp as u64 + 4096, 40);
	{ let f = [(a1 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v15 as u64) as *mut u8, 24); }
	(((v17 as u64)) as *mut u32).write_unaligned(v13);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	(((v21 as u64)) as *mut u32).write_unaligned(0u32);
	(((v23 as u64)) as *mut u32).write_unaligned(0u32);
	{ let f = [(v15 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v25 as u64) as *mut u8, 40); }
	v37 = (cx.fp as u64 + 5376);
	{ let f = [(v25 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v37 as u64) as *mut u8, 40); }
	cpy(at((cx.fp as u64 + 4096), iota(0), 40), [(v37 as u64); 8], &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i0dfb3249cbad28c8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v14);
		v45 = i0dfb3249cbad28c8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v30);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `po_line_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief40c81cef7e2e66(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) {
	let mut v3: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v95: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	'b3: {
		v3 = k;
		v21 = fla(cx.fp as u64 + 8192, 64);
		{ let i = words1(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64 + 8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v23 = fla(cx.fp as u64 + 8200, 64);
		{ let i = words1(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64 + 8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v25 = fla(cx.fp as u64 + 8208, 64);
		{ let i = words1(iota(0)); stj_u64(v3, a3, |j| (((cx.fp as u64 + 8208)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 8216, 64);
		v30 = lda_u32(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 1]))), v3);
		{ let i = words1(iota(0)); stj_u64(v3, sx64(v30), |j| (((cx.fp as u64 + 8216)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v34 = fla(cx.fp as u64 + 8224, 64);
		v38 = lda_u32(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		{ let i = words1(iota(0)); stj_u64(v3, sx64(v38), |j| (((cx.fp as u64 + 8224)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		v42 = add64(a0, splat64(176u64 as u64));
		v43 = lda_u32(v42, v3);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u32(v42, v46);
			v50 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
			v51 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
			v52 = (words1(v49)[first(&v46)] as u32);
			v53 = i14252f43852a78b4(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, a0, v52, v50, v51);
			v54 = bsl_r(v46, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = fla(cx.fp as u64 + 8232, 64);
		v60 = ceq_r(v57, splat(4294967295u32 as u32));
		v61 = bic_r(v3, v60);
		v62 = any(&v61);
		if v62 {
			v64 = lda_u32(v42, v61);
			v65 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v61, a0, v64, v57, splat(2u32 as u32));
			v66 = bsl_w(v61, v65, splat64((0i64 as i64) as u64));
			v69 = v66;
			break 'b6;
		} else {
			v69 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	{ let i = words1(iota(0)); stj_u64(v3, v69, |j| (((cx.fp as u64 + 8232)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = fla(cx.fp as u64 + 8240, 64);
	v75 = lda_u32(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v77 = ceq_r(v75, splat(2u32 as u32));
	v78 = bic_r(v3, v77);
	{ let i = words1(iota(0)); stj_u32(v3, bsl_r(v78, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v81 = fla(cx.fp as u64 + 8248, 64);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((cx.fp as u64 + 8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v85 = fla(cx.fp as u64 + 8244, 64);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
	v88 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
	v89 = i91467244a3ac41fd(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v87, v88, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
	(v91, v92) = (v3, v89);
	'l7: loop {
		'b12: {
			v93 = any(&v91);
			if v93 {
				v99 = cne_r(v92, splat(4294967295u32 as u32));
				v100 = and_r(v91, v99);
				v101 = any(&v100);
				if v101 {
					v104 = ld_u32(((cx.fp as u64 + 8244)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v100, add_r(v104, splat(1u32 as u32)), |j| (((cx.fp as u64 + 8244)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v101 {
						v109 = ld_u64(((cx.fp as u64 + 8216)) as *const u8, iota(0), 64);
						v110 = ld_u64(((cx.fp as u64 + 8224)) as *const u8, iota(0), 64);
						v111 = add64(a0, splat64(180u64 as u64));
						v112 = lda_u32(v111, v100);
						v113 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, a0, v112, v92, splat(2u32 as u32));
						v114 = lda_u32(v111, v100);
						v115 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, a0, v114, v92, splat(3u32 as u32));
						v116 = i91467244a3ac41fd(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v100, a0, v109, v110, splat(if false { u32::MAX } else { 0 }), v113, v115);
						v117 = bsl_r(v100, v116, v92);
						(v91, v92) = (v100, v117);
						continue 'l7;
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
		v95 = fla(cx.fp as u64 + 10752, 64);
		cpy(at((cx.fp as u64 + 10752), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v3, 64);
		return ;
	}
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief44711e1af2c529(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief4f0b6d3379ca5e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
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
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words1(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefb7c6fe3462034b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 216);
		v9 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 55296, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v14 = fla(cx.fp as u64 + 21248, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7636, 216);
		v19 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v20 = fla(cx.fp as u64 + 23296, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 38400, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 38400, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 35328, 64);
		cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v39 = ld_u64(((cx.fp as u64 + 35328)) as *const u8, iota(0), 64);
		v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
		v43 = cne_r(v41, splat(0u32 as u32));
		v44 = bic_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			'b9: {
				v47 = fla(cx.fp as u64 + 25600, 288);
				v48 = (l64(v8)[first(&v44)] as u64);
				v50 = eq64(v8, splat64(v48 as u64));
				v51 = bic_r(v44, v50);
				v53 = splat(if ((v36 == v36)) { u32::MAX } else { 0 });
				v54 = bic_r(v44, v53);
				v55 = orr_r(v51, v54);
				v56 = any(&v55);
				if v56 {
					i14b86ea956d4d611(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v44, v8, splat64(v36 as u64));
					v62 = fla(cx.fp as u64 + 60416, 288);
					cpy(at((cx.fp as u64 + 25600), iota(0), 288), at((cx.fp as u64 + 60416), iota(0), 288), &v44, 288);
					break 'b9;
				} else {
					icc6e3a4e719ce27f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v44, v48, v36);
					v66 = fla(cx.fp as u64 + 60416, 288);
					cpy(at((cx.fp as u64 + 25600), iota(0), 288), at((cx.fp as u64 + 60416), iota(0), 288), &v44, 288);
					break 'b9;
				}
			}
			v69 = fla(cx.fp as u64 + 35328, 288);
			cpy(at((cx.fp as u64 + 35328), iota(0), 288), at((cx.fp as u64 + 25600), iota(0), 288), &v44, 288);
			v71 = fla(cx.fp as u64 + 35340, 288);
			v72 = ld_u32(((cx.fp as u64 + 35340)) as *const u8, iota(0), 288);
			v73 = fla(cx.fp as u64 + 35352, 288);
			v74 = ld_u32(((cx.fp as u64 + 35352)) as *const u8, iota(0), 288);
			v75 = mul_r(v72, v74);
			v76 = fla(cx.fp as u64 + 35344, 288);
			v77 = ld_u32(((cx.fp as u64 + 35344)) as *const u8, iota(0), 288);
			v78 = fla(cx.fp as u64 + 35356, 288);
			v79 = ld_u32(((cx.fp as u64 + 35356)) as *const u8, iota(0), 288);
			v81 = add_r(v75, mul_r(v77, v79));
			v82 = fla(cx.fp as u64 + 35348, 288);
			v83 = ld_u32(((cx.fp as u64 + 35348)) as *const u8, iota(0), 288);
			v84 = fla(cx.fp as u64 + 35360, 288);
			v85 = ld_u32(((cx.fp as u64 + 35360)) as *const u8, iota(0), 288);
			v88 = bsl_r(v44, add_r(v81, mul_r(v83, v85)), splat(0u32 as u32));
			v59 = v88;
			break 'b8;
		} else {
			v59 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v59;
}

