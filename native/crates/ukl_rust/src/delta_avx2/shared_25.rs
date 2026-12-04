//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i403b2c225898192e(cx: Cx) {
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
	i999fc376f11ed427(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40409016b43e81e4(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408837f5dc9cea8a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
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
	v11 = i60ed08dacb1bee91(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i60ed08dacb1bee91(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `cache_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4092ed7f8cba6117(cx: Cx, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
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
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								if0e275549d887948(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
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
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40adf3d1dbd529ce(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i2ef1f73a0ba3769e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = icaad5011058a5048(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40c7d0fa8cbaad38(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(8u64 as u64));
			v16 = lda_u64(v15, v1);
			v18 = lda_u32(add64(v16, splat64(8u64 as u64)), v1);
			v19 = lda_u64(v15, v1);
			v20 = i169cb36a20f02523(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v19);
			(v26, v27, v28) = (v1, v18, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v37 = clt_r(v27, v28);
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v43 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v28).0[r], vdupq_n_s32(-1))));
							v44 = lda_u64(v15, v38);
							v45 = i13534b90398b1d89(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, v44, 0u32, v43, splat(0u32 as u32), 0u64);
							v48 = lt64s(v45, a1);
							v49 = and_r(v38, v48);
							v50 = bic_r(v38, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v27);
							v53 = bsl_r(v50, v43, v28);
							(v26, v27, v28) = (v38, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v31 = clt_r(v27, v20);
					v32 = v31;
					v33 = and_r(v1, v32);
					v34 = any(&v33);
					if v34 {
						v56 = lda_u64(v15, v33);
						v57 = i13534b90398b1d89(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v33, v56, 0u32, v27, splat(0u32 as u32), 0u64);
						v60 = bsl_r(v33, eq64(v57, a1), v31);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v31;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v27);
				v24 = v66;
				break 'b4;
			}
		} else {
			v22 = i8b356cb69399c9c1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40dd3f4f563993ef(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: i64;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: i64;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b3: {
		v2 = k;
		v10 = a0.wrapping_add(200u64);
		v11 = (((v10 as u64)) as *const i64).read_unaligned();
		v12 = (v11 == (0i64 as i64));
		if v12 {
			v19 = splat(if v12 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = i08665a1ef45f22f5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1);
			v17 = cne_r(and_r(v15, splat(65535u32 as u32)), splat(18u32 as u32));
			v19 = v17;
			break 'b3;
		}
	}
	'b8: {
		v20 = v19;
		v21 = and_r(v2, v20);
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = i5f04e697229a5c6d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0, a1, 2u32);
				v26 = cne_r(v25, splat(4294967295u32 as u32));
				v27 = v26;
				v28 = and_r(v22, v27);
				v29 = any(&v28);
				if v29 {
					v34 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v28, a0, v25);
					v35 = (((v10 as u64)) as *const i64).read_unaligned();
					v37 = bsl_r(v28, eq64(v34, splat64(v35 as u64)), v26);
					v40 = v37;
					break 'b9;
				} else {
					v40 = v26;
					break 'b9;
				}
			}
			v41 = bsl_r(v22, v40, splat(if false { u32::MAX } else { 0 }));
			v32 = v41;
			break 'b8;
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v32;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40dddafd015cfc3d(cx: Cx) {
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
	i8890422aa9dc5f10(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40def9c6e6698b67(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40f1a953885ac72f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v158: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v136 = bic_r(v60, v113);
							if v115 {
								'b28: {
									v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
									v144 = a2.wrapping_add(((v84.wrapping_mul(v50) as u64)));
									v145 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v114, 176);
									v147 = fla(cx.fp as u64 + 27904, 144);
									v148 = fla(cx.fp as u64 + 32512, 144);
									v149 = (l64(v145)[first(&v114)] as u64);
									v151 = eq64(v145, splat64(v149 as u64));
									v152 = bic_r(v114, v151);
									v153 = any(&v152);
									if v153 {
										ia327000c628b74ee(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, v141, v144);
										v162 = fla(cx.fp as u64 + 52224, 144);
										cpy(at((cx.fp as u64 + 32512), iota(0), 144), at((cx.fp as u64 + 52224), iota(0), 144), &v114, 144);
										break 'b28;
									} else {
										ic3bf94733f23b89a(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v149, v141, v144);
										v166 = fla(cx.fp as u64 + 52224, 144);
										cpy(at((cx.fp as u64 + 32512), iota(0), 144), at((cx.fp as u64 + 52224), iota(0), 144), &v114, 144);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 27904), iota(0), 144), at((cx.fp as u64 + 32512), iota(0), 144), &v114, 144);
								v171 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v172 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, splat(v171 as u32));
								v173 = fla(cx.fp as u64 + 28040, 144);
								v174 = cne_r(ld_u8(((cx.fp as u64 + 28040)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v175 = v174;
								v176 = bic_r(v114, v175);
								v177 = bsl_r(v176, splat(1u32 as u32), splat(0u32 as u32));
								v156 = v177;
								break 'b27;
							} else {
								v156 = splat(v43 as u32);
								break 'b27;
							}
						}
						v158 = (words1(bsl_r(v136, splat(0u32 as u32), v156))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v158);
						if v61 {
							v179 = v84.wrapping_add(1u32);
							if v61 {
								if ((v179 < v46)) {
									v84 = v179;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i413350abd7c330be(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b4: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25) = (v3, a1, splat64(0u64 as u64));
			'l3: loop {
				v26 = any(&v23);
				if v26 {
					v29 = cne_r(v24, splat(4294967295u32 as u32));
					v30 = and_r(v23, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v34 = fla(cx.fp as u64 + 6912, 80);
							v35 = fla(cx.fp as u64 + 9472, 80);
							v36 = (l64(a0)[first(&v30)] as u64);
							v38 = eq64(a0, splat64(v36 as u64));
							v39 = bic_r(v30, v38);
							v40 = any(&v39);
							if v40 {
								i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, a0, v24);
								v44 = fla(cx.fp as u64 + 22016, 80);
								cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v30, 80);
								break 'b11;
							} else {
								if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, v36, v24);
								v48 = fla(cx.fp as u64 + 22016, 80);
								cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v30, 80);
								break 'b11;
							}
						}
						'b14: {
							cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v30, 80);
							v53 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
							v54 = fla(cx.fp as u64 + 6976, 80);
							v55 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v56 = v55;
							v57 = and_r(v30, v56);
							v58 = bic_r(v30, v56);
							v59 = cgt_r(a3, splat(0u32 as u32));
							v60 = v59;
							v61 = and_r(v57, v60);
							v62 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
							v67 = lda_u64(add64(v62, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v53)), R([vdupq_n_u32(0); 1]))), v61);
							v70 = and_r(and_r(v59, ne64(v67, splat64(0u64 as u64))), splat(1));
							v71 = any(&v58);
							if v71 {
								v73 = i4aab9a0ed5fc5b64(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v58, v34, a2, a3);
								v75 = bsl_r(v58, and_r(v73, splat(1)), v70);
								v78 = v75;
								break 'b14;
							} else {
								v78 = v70;
								break 'b14;
							}
						}
						v80 = cne_r(v78, R([vdupq_n_u32(0); 1]));
						v81 = bic_r(v30, v80);
						v82 = fla(cx.fp as u64 + 6960, 80);
						v83 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 80);
						v84 = fla(cx.fp as u64 + 6956, 80);
						v85 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 80);
						v90 = bsl_w(v30, add64(v25, bsl_w(v81, cat_w(sub_r(v83, v85), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v25);
						v91 = fla(cx.fp as u64 + 6964, 80);
						v92 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
						v93 = bsl_r(v30, v92, v24);
						(v23, v24, v25) = (v30, v93, v90);
						continue 'l3;
					} else {
						v21 = v25;
						break 'b4;
					}
				} else {
					v21 = v25;
					break 'b4;
				}
			}
		} else {
			v19 = i9673429f9013ff7d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i414711476fe3ea60(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v37: u64;
	let mut v41: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = fla(cx.fp as u64 + 7168, 216);
	ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0);
	v20 = fla(cx.fp as u64 + 38400, 216);
	cpy(at((cx.fp as u64 + 7168), iota(0), 216), at((cx.fp as u64 + 38400), iota(0), 216), &v4, 216);
	v22 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 216);
	v23 = (((cx.fp as u64 + 7168).wrapping_add(first(&v4) as u64 * 216)) as *const u32).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, v14, v17, v23);
	v25 = (((v12 as u64)) as *const u64).read_unaligned();
	v29 = a1.wrapping_add((((((v25 as u32)).wrapping_add(12u32)) as u64)));
	v30 = fla(cx.fp as u64 + 14080, 248);
	i4a93b96dbfff435d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, a1);
	v32 = fla(cx.fp as u64 + 39936, 248);
	cpy(at((cx.fp as u64 + 14080), iota(0), 248), at((cx.fp as u64 + 39936), iota(0), 248), &v4, 248);
	v34 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v30);
	(((v29 as u64)) as *mut u32).write_unaligned((words1(v34)[last(&v4)] as u32));
	v37 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v37 as u32)), 0u32, 0u32);
	v41 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v41 as u32)), 0u32, 0u32);
	return ;
}

/// `po_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41476622d1f26f19(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
	let mut v7: R<1>;
	let mut v17: R<1>;
	let mut v34: bool;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v85: u32;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v91: R<1>;
	let mut v97: bool;
	let mut v116: bool;
	let mut v99: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v137: bool;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v155: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v678: u32;
	let mut v679: R<1>;
	let mut v676: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v680: u64;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v308: R<1>;
	let mut v693: R<2>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v290: R<1>;
	let mut v329: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: u64;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v331: R<1>;
	let mut v702: u32;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v381: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<2>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v258: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v372: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v630: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v586: R<1>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v655: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: u64;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: u64;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v665: R<2>;
	let mut v667: R<1>;
	let mut v473: R<2>;
	let mut v477: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v492: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v508: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v522: R<1>;
	let mut v562: R<1>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v559: R<1>;
	let mut v533: R<1>;
	let mut v560: R<1>;
	'b5: {
		v7 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v34 = false;
		v35 = (l64(a0)[first(&v7)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v7, v37);
		v39 = (l64(a1)[first(&v7)] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v7, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a4)[first(&v7)] as u64);
		v46 = eq64(a4, splat64(v44 as u64));
		v47 = bic_r(v7, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a5)[first(&v7)] as u64);
		v51 = eq64(a5, splat64(v49 as u64));
		v52 = bic_r(v7, v51);
		v53 = orr_r(v48, v52);
		v54 = (l64(a6)[first(&v7)] as u64);
		v56 = eq64(a6, splat64(v54 as u64));
		v57 = bic_r(v7, v56);
		v58 = orr_r(v53, v57);
		v59 = (l64(a8)[first(&v7)] as u64);
		v61 = eq64(a8, splat64(v59 as u64));
		v62 = bic_r(v7, v61);
		v63 = orr_r(v58, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v67 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
				v68 = add64(a1, splat64(52u64 as u64));
				v69 = lda_u32(v68, v7);
				v71 = ceq_r(v69, splat(64u32 as u32));
				v72 = bic_r(v7, v71);
				v73 = lda_u32(v68, v72);
				v77 = bsl_w(v72, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v73, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
				if a7 {
					v85 = 0u32;
					'l6: loop {
						sta_u8(add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), splat(v85 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
						v91 = add_r(v67, splat(152u32 as u32));
						sta_u32(add64(a6, cat_w(add_r(v91, splat(4u32.wrapping_mul(v85) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
						v97 = any(&v7);
						if v97 {
							v99 = v85.wrapping_add(1u32);
							if v97 {
								if ((v99 < 64u32)) {
									v85 = v99;
									continue 'l6;
								} else {
									(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
									break 'b7;
								}
							} else {
								(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
								break 'b7;
							}
						} else {
							(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b7;
						}
					}
				} else {
					(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b7;
				}
			}
			'l7: loop {
				'b16: {
					v116 = any(&v107);
					if v116 {
						v122 = ne64(v108, v77);
						v123 = and_r(v107, v122);
						v124 = any(&v123);
						if v124 {
							(v129, v130, v131, v132, v133, v134, v135, v136) = (v123, splat(0u32 as u32), v108, v109, v110, v111, v112, splat(if false { u32::MAX } else { 0 }));
							'l19: loop {
								'b28: {
									v137 = any(&v129);
									if v137 {
										v148 = lda_u32(v68, v129);
										v150 = clt_r(v130, v148);
										v151 = and_r(v129, v150);
										v152 = any(&v151);
										if v152 {
											'b39: {
												v155 = cat_w(v130, R([vdupq_n_u32(0); 1]));
												v159 = ne64(and_r(shrv64(v131, and_r(lo::<1, 2>(v155), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
												v160 = and_r(v151, v159);
												v161 = bic_r(v151, v160);
												v162 = bic_r(v161, v132);
												v163 = any(&v162);
												if v163 {
													'b45: {
														v166 = fla(cx.fp as u64 + 13056, 4);
														v167 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v162, a0, a1, v130, v131, v166);
														v168 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(8 * r))));
														v169 = ceq_r(v168, splat(0u32 as u32));
														v170 = v169;
														v171 = bic_r(v162, v170);
														v172 = any(&v171);
														if v172 {
															v184 = i9219595984fa69d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v171, a0, a1, v130, v131);
															v186 = bsl_r(v171, ceq_r(v184, R([vdupq_n_u32(0); 1])), v169);
															v189 = v186;
															break 'b45;
														} else {
															v189 = v169;
															break 'b45;
														}
													}
													v190 = v189;
													v191 = and_r(v162, v190);
													v192 = orr_r(v160, v191);
													v193 = bic_r(v162, v192);
													v194 = bic_r(v193, v132);
													v195 = any(&v194);
													if v195 {
														'b63: {
															v197 = fla(cx.fp as u64 + 13312, 48);
															v198 = fla(cx.fp as u64 + 14848, 48);
															v199 = (l64(a0)[first(&v194)] as u64);
															v201 = eq64(a0, splat64(v199 as u64));
															v202 = bic_r(v194, v201);
															v203 = (l64(a1)[first(&v194)] as u64);
															v205 = eq64(a1, splat64(v203 as u64));
															v206 = bic_r(v194, v205);
															v207 = orr_r(v202, v206);
															v208 = any(&v207);
															if v208 {
																i9fd042d7d6ba9bf6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v194, a0, a1, v130, v131);
																v212 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v194, 48);
																break 'b63;
															} else {
																ia8591ffb4c0d9920(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v194, v199, v203, v130, v131);
																v216 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v194, 48);
																break 'b63;
															}
														}
														cpy(at((cx.fp as u64 + 13312), iota(0), 48), at((cx.fp as u64 + 14848), iota(0), 48), &v194, 48);
														v220 = fla(cx.fp as u64 + 13356, 48);
														v221 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
														v223 = ceq_r(v221, splat(0u32 as u32));
														v224 = and_r(v194, v223);
														v225 = bsl_r(v224, splat(if false { u32::MAX } else { 0 }), v133);
														v226 = orr_r(v132, v224);
														v227 = bic_r(v194, v192);
														v228 = bic_r(v227, v226);
														v229 = any(&v228);
														if v229 {
															'b81: {
																v231 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v228, v197, v134, v135);
																v232 = bsl_w(v228, v231, v134);
																v233 = fla(cx.fp as u64 + 13320, 48);
																v234 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 48);
																v235 = ge64(splat64(4294967295u64 as u64), v135);
																v238 = and_r(v235, ge64(splat64(4294967295u64 as u64), v234));
																v239 = and_r(v228, v238);
																v241 = shr64(mul64(v135, v234), (16u64 as u32) % 64);
																v242 = bic_r(v228, v192);
																v243 = bic_r(v242, v239);
																v244 = any(&v243);
																if v244 {
																	v248 = ge64(v135, v234);
																	v249 = bic_r(v243, v248);
																	v250 = bsl_w(v249, v234, v135);
																	v251 = bsl_w(v249, v135, v234);
																	v253 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v243, shr64(v250, (16u64 as u32) % 64), v251);
																	v254 = bsl_w(v243, v253, v241);
																	v257 = v254;
																	break 'b81;
																} else {
																	v257 = v241;
																	break 'b81;
																}
															}
															'b94: {
																v258 = bsl_w(v228, v257, v135);
																if a7 {
																	v263 = add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), v130), R([vdupq_n_u32(0); 1])));
																	v264 = fla(cx.fp as u64 + 13352, 48);
																	v265 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
																	sta_u8(v263, v228, and_r(v265, splat(0xff)));
																	v268 = add_r(v67, splat(152u32 as u32));
																	v272 = add64(a6, cat_w(add_r(v268, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1])));
																	v273 = fla(cx.fp as u64 + 13336, 48);
																	v274 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	v276 = lt64(splat64(4294967295u64 as u64), v274);
																	v277 = bic_r(v228, v276);
																	v278 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	sta_u32(v272, v228, bsl_r(v277, (lo::<1, 2>(v278)), splat(4294967295u32 as u32)));
																	break 'b94;
																} else {
																	break 'b94;
																}
															}
															v286 = bsl_w(v228, orr_r(v131, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v155), splat(63)))), v131);
															v287 = bsl_r(v228, splat(if true { u32::MAX } else { 0 }), v136);
															(v175, v176, v177, v178, v179, v180) = (v226, v286, v225, v232, v258, v287);
															break 'b39;
														} else {
															(v175, v176, v177, v178, v179, v180) = (v226, v131, v225, v134, v135, v136);
															break 'b39;
														}
													} else {
														(v175, v176, v177, v178, v179, v180) = (v132, v131, v133, v134, v135, v136);
														break 'b39;
													}
												} else {
													(v175, v176, v177, v178, v179, v180) = (v132, v131, v133, v134, v135, v136);
													break 'b39;
												}
											}
											v181 = bic_r(v151, v175);
											v182 = any(&v181);
											if v182 {
												v290 = bsl_r(v181, add_r(v130, splat(1u32 as u32)), v130);
												(v129, v130, v131, v132, v133, v134, v135, v136) = (v181, v290, v176, v175, v177, v178, v179, v180);
												continue 'l19;
											} else {
												(v139, v140, v141, v142, v143, v144) = (v175, v180, v176, v177, v178, v179);
												break 'b28;
											}
										} else {
											(v139, v140, v141, v142, v143, v144) = (v132, v136, v131, v133, v134, v135);
											break 'b28;
										}
									} else {
										(v139, v140, v141, v142, v143, v144) = (v132, v136, v131, v133, v134, v135);
										break 'b28;
									}
								}
								'b42: {
									v145 = bic_r(v123, v139);
									v146 = any(&v145);
									if v146 {
										v293 = v140;
										v294 = and_r(v145, v293);
										v295 = bic_r(v145, v294);
										v296 = bic_r(v295, v139);
										v297 = any(&v296);
										if v297 {
											v310 = fla(cx.fp as u64 + 13056, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v312 = fla(cx.fp as u64 + 13064, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v314 = fla(cx.fp as u64 + 13072, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v316 = fla(cx.fp as u64 + 13080, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v318 = fla(cx.fp as u64 + 13088, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v320 = fla(cx.fp as u64 + 13096, 48);
											{ let i = words1(iota(0)); stj_u32(v296, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v322 = fla(cx.fp as u64 + 13100, 48);
											{ let i = words1(iota(0)); stj_u32(v296, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											(v326, v327, v328) = (v296, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											'l48: loop {
												'b60: {
													v329 = any(&v326);
													if v329 {
														v333 = lda_u32(v68, v326);
														v334 = clt_r(v327, v333);
														v337 = and_r(v334, ceq_r(v328, R([vdupq_n_u32(0); 1])));
														v338 = and_r(v326, v337);
														v339 = any(&v338);
														if v339 {
															'b71: {
																v345 = eq64(and_r(shrv64(v141, and_r(lo::<1, 2>(cat_w(v327, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v346 = v345;
																v347 = and_r(v338, v346);
																v348 = any(&v347);
																if v348 {
																	v351 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v347, a0, a1, v327);
																	v352 = bsl_r(v347, v351, v345);
																	v355 = v352;
																	break 'b71;
																} else {
																	v355 = v345;
																	break 'b71;
																}
															}
															'b82: {
																v356 = v355;
																v357 = and_r(v338, v356);
																v358 = any(&v357);
																if v358 {
																	v360 = i9219595984fa69d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v357, a0, a1, v327, v141);
																	v361 = bsl_r(v357, v360, v355);
																	v364 = v361;
																	break 'b82;
																} else {
																	v364 = v355;
																	break 'b82;
																}
															}
															v365 = v364;
															v366 = and_r(v338, v365);
															v367 = bsl_r(v366, splat(if true { u32::MAX } else { 0 }), v328);
															v368 = bic_r(v338, v139);
															v369 = any(&v368);
															if v369 {
																v372 = bsl_r(v368, add_r(v327, splat(1u32 as u32)), v327);
																(v326, v327, v328) = (v368, v372, v367);
																continue 'l48;
															} else {
																v331 = v367;
																break 'b60;
															}
														} else {
															v331 = v328;
															break 'b60;
														}
													} else {
														v331 = v328;
														break 'b60;
													}
												}
												(v375, v376, v377, v378, v379, v380) = (v296, splat(0u32 as u32), v139, v142, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
												'l66: loop {
													'b80: {
														v381 = any(&v375);
														if v381 {
															v391 = clt_r(v376, splat(64u32 as u32));
															v392 = and_r(v375, v391);
															v393 = any(&v392);
															if v393 {
																'b91: {
																	v397 = ceq_r(a3, splat(2u32 as u32));
																	v398 = and_r(v392, v397);
																	v399 = bic_r(v392, v397);
																	v401 = lda_u64(add64(a1, splat64(16u64 as u64)), v398);
																	v406 = lda_u8(add64(v401, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v376), R([vdupq_n_u32(0); 1]))), v398);
																	v408 = bsl_r(v399, v376, v406);
																	v409 = lda_u32(v68, v392);
																	v410 = cge_r(v408, v409);
																	v415 = orr_r(v410, ne64(and_r(shrv64(v141, and_r(lo::<1, 2>(cat_w(v408, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																	v416 = v415;
																	v417 = bic_r(v392, v416);
																	v418 = any(&v417);
																	if v418 {
																		v421 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v417, a0, a1, v408);
																		v423 = bsl_r(v417, ceq_r(v421, R([vdupq_n_u32(0); 1])), v415);
																		v426 = v423;
																		break 'b91;
																	} else {
																		v426 = v415;
																		break 'b91;
																	}
																}
																'b101: {
																	v427 = v426;
																	v428 = and_r(v392, v427);
																	v429 = bic_r(v392, v428);
																	v430 = bic_r(v429, v377);
																	v431 = any(&v430);
																	if v431 {
																		'b103: {
																			v433 = v331;
																			v434 = and_r(v430, v433);
																			v435 = any(&v434);
																			if v435 {
																				v445 = i9219595984fa69d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v434, a0, a1, v408, v141);
																				v447 = bsl_r(v434, ceq_r(v445, R([vdupq_n_u32(0); 1])), v331);
																				v450 = v447;
																				break 'b103;
																			} else {
																				v450 = v331;
																				break 'b103;
																			}
																		}
																		v451 = v450;
																		v452 = and_r(v430, v451);
																		v453 = orr_r(v428, v452);
																		v454 = bic_r(v430, v453);
																		v455 = bic_r(v454, v377);
																		v456 = any(&v455);
																		if v456 {
																			'b113: {
																				v458 = fla(cx.fp as u64 + 15616, 48);
																				v459 = fla(cx.fp as u64 + 17152, 48);
																				v460 = (l64(a0)[first(&v455)] as u64);
																				v462 = eq64(a0, splat64(v460 as u64));
																				v463 = bic_r(v455, v462);
																				v464 = (l64(a1)[first(&v455)] as u64);
																				v466 = eq64(a1, splat64(v464 as u64));
																				v467 = bic_r(v455, v466);
																				v468 = orr_r(v463, v467);
																				v469 = any(&v468);
																				if v469 {
																					i9fd042d7d6ba9bf6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v455, a0, a1, v408, v141);
																					v473 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v455, 48);
																					break 'b113;
																				} else {
																					ia8591ffb4c0d9920(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v455, v460, v464, v408, v141);
																					v477 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v455, 48);
																					break 'b113;
																				}
																			}
																			cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 17152), iota(0), 48), &v455, 48);
																			v481 = fla(cx.fp as u64 + 15660, 48);
																			v482 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			v484 = ceq_r(v482, splat(0u32 as u32));
																			v485 = and_r(v455, v484);
																			v486 = bsl_r(v485, splat(if false { u32::MAX } else { 0 }), v378);
																			v487 = orr_r(v377, v485);
																			v488 = bic_r(v455, v453);
																			v489 = bic_r(v488, v487);
																			v490 = any(&v489);
																			if v490 {
																				'b120: {
																					v492 = fla(cx.fp as u64 + 18688, 4);
																					v493 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v489, a0, a1, v408, v141, v492);
																					v494 = cne_r(v493, splat(0u32 as u32));
																					v495 = and_r(v494, splat(1));
																					v497 = ceq_r(v379, splat(4294967295u32 as u32));
																					v498 = bic_r(v489, v497);
																					v499 = any(&v498);
																					if v499 {
																						'b123: {
																							v503 = cne_r(a3, splat(1u32 as u32));
																							v504 = bic_r(v498, v503);
																							v505 = any(&v504);
																							if v505 {
																								'b128: {
																									v515 = and_r(v494, ceq_r(v380, R([vdupq_n_u32(0); 1])));
																									v516 = v515;
																									v517 = bic_r(v504, v516);
																									v518 = any(&v517);
																									if v518 {
																										'b129: {
																											v525 = ceq_r(v495, and_r(v380, splat(1)));
																											v526 = v525;
																											v527 = and_r(v517, v526);
																											v528 = any(&v527);
																											if v528 {
																												v535 = fla(cx.fp as u64 + 19968, 48);
																												cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v527, 48);
																												v537 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																												v538 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v527, v537, 65536u64);
																												v539 = fla(cx.fp as u64 + 19976, 48);
																												v540 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																												v541 = add64(v538, v540);
																												v543 = lt64(v541, v538);
																												v544 = bic_r(v527, v543);
																												v545 = bsl_w(v544, v541, splat64(18446744073709551615u64 as u64));
																												cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v527, 48);
																												v547 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																												v548 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v527, v547, 65536u64);
																												v549 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																												v550 = add64(v548, v549);
																												v552 = lt64(v550, v548);
																												v553 = bic_r(v527, v552);
																												v556 = bsl_r(v527, lt64(v545, bsl_w(v553, v550, splat64(18446744073709551615u64 as u64))), v525);
																												v559 = v556;
																												break 'b129;
																											} else {
																												v559 = v525;
																												break 'b129;
																											}
																										}
																										v560 = bsl_r(v517, v559, v515);
																										v531 = v560;
																										break 'b128;
																									} else {
																										v531 = v515;
																										break 'b128;
																									}
																								}
																								v533 = bsl_r(v504, and_r(v531, splat(1)), splat((0i64 as i32) as u32));
																								v521 = v533;
																								break 'b123;
																							} else {
																								v521 = splat((0i64 as i32) as u32);
																								break 'b123;
																							}
																						}
																						v522 = bsl_r(v498, v521, splat((1i64 as i32) as u32));
																						v508 = v522;
																						break 'b120;
																					} else {
																						v508 = splat((1i64 as i32) as u32);
																						break 'b120;
																					}
																				}
																				v510 = cne_r(v508, R([vdupq_n_u32(0); 1]));
																				v511 = and_r(v489, v510);
																				v512 = any(&v511);
																				if v512 {
																					v562 = bsl_r(v511, v408, v379);
																					v563 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v563, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v565 = fla(cx.fp as u64 + 15624, 48);
																					v566 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v566, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v568 = fla(cx.fp as u64 + 15632, 48);
																					v569 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v569, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v571 = fla(cx.fp as u64 + 15640, 48);
																					v572 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v572, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v574 = fla(cx.fp as u64 + 15648, 48);
																					v575 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v575, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v577 = fla(cx.fp as u64 + 15656, 48);
																					v578 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u32(v511, v578, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v580 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u32(v511, v580, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v582 = bsl_r(v511, v494, v380);
																					(v438, v439, v440, v441) = (v487, v486, v562, v582);
																					break 'b101;
																				} else {
																					(v438, v439, v440, v441) = (v487, v486, v379, v380);
																					break 'b101;
																				}
																			} else {
																				(v438, v439, v440, v441) = (v487, v486, v379, v380);
																				break 'b101;
																			}
																		} else {
																			(v438, v439, v440, v441) = (v377, v378, v379, v380);
																			break 'b101;
																		}
																	} else {
																		(v438, v439, v440, v441) = (v377, v378, v379, v380);
																		break 'b101;
																	}
																}
																v442 = bic_r(v392, v438);
																v443 = any(&v442);
																if v443 {
																	v586 = bsl_r(v442, add_r(v376, splat(1u32 as u32)), v376);
																	(v375, v376, v377, v378, v379, v380) = (v442, v586, v438, v439, v440, v441);
																	continue 'l66;
																} else {
																	(v383, v384, v385, v386) = (v438, v440, v439, v441);
																	break 'b80;
																}
															} else {
																(v383, v384, v385, v386) = (v377, v379, v378, v380);
																break 'b80;
															}
														} else {
															(v383, v384, v385, v386) = (v377, v379, v378, v380);
															break 'b80;
														}
													}
													v387 = bic_r(v296, v383);
													v388 = any(&v387);
													if v388 {
														v590 = ceq_r(v384, splat(4294967295u32 as u32));
														v591 = and_r(v387, v590);
														v592 = bsl_r(v591, splat(if false { u32::MAX } else { 0 }), v385);
														v593 = orr_r(v383, v591);
														v594 = bic_r(v387, v294);
														v595 = bic_r(v594, v593);
														v596 = any(&v595);
														if v596 {
															'b102: {
																v600 = ceq_r(v386, R([vdupq_n_u32(0); 1]));
																v601 = and_r(v595, v600);
																v603 = bsl_r(v601, add_r(v113, splat(1u32 as u32)), v113);
																v604 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v595, v310, v143, v144);
																v605 = bsl_w(v595, v604, v143);
																v606 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 48);
																v607 = ge64(splat64(4294967295u64 as u64), v144);
																v610 = and_r(v607, ge64(splat64(4294967295u64 as u64), v606));
																v611 = and_r(v595, v610);
																v613 = shr64(mul64(v144, v606), (16u64 as u32) % 64);
																v614 = bic_r(v595, v294);
																v615 = bic_r(v614, v611);
																v616 = any(&v615);
																if v616 {
																	v620 = ge64(v144, v606);
																	v621 = bic_r(v615, v620);
																	v622 = bsl_w(v621, v606, v144);
																	v623 = bsl_w(v621, v144, v606);
																	v625 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v615, shr64(v622, (16u64 as u32) % 64), v623);
																	v626 = bsl_w(v615, v625, v613);
																	v629 = v626;
																	break 'b102;
																} else {
																	v629 = v613;
																	break 'b102;
																}
															}
															'b110: {
																v630 = bsl_w(v595, v629, v144);
																if a7 {
																	v635 = add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), v384), R([vdupq_n_u32(0); 1])));
																	v636 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
																	sta_u8(v635, v595, and_r(v636, splat(0xff)));
																	v639 = add_r(v67, splat(152u32 as u32));
																	v643 = add64(a6, cat_w(add_r(v639, mul_r(splat(4u32 as u32), v384)), R([vdupq_n_u32(0); 1])));
																	v644 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	v646 = lt64(splat64(4294967295u64 as u64), v644);
																	v647 = bic_r(v595, v646);
																	v648 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	sta_u32(v643, v595, bsl_r(v647, (lo::<1, 2>(v648)), splat(4294967295u32 as u32)));
																	v655 = add64(a6, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v114), R([vdupq_n_u32(0); 1])));
																	sta_u8(v655, v595, and_r(v384, splat(0xff)));
																	break 'b110;
																} else {
																	break 'b110;
																}
															}
															v661 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v384, R([vdupq_n_u32(0); 1]))), splat(63)));
															v663 = bsl_w(v595, orr_r(v115, v661), v115);
															v665 = bsl_w(v595, orr_r(v141, v661), v141);
															v667 = bsl_r(v595, add_r(v114, splat(1u32 as u32)), v114);
															(v300, v301, v302, v303, v304, v305, v306, v307) = (v593, v665, v592, v605, v630, v603, v667, v663);
															break 'b42;
														} else {
															(v300, v301, v302, v303, v304, v305, v306, v307) = (v593, v141, v592, v143, v144, v113, v114, v115);
															break 'b42;
														}
													} else {
														(v300, v301, v302, v303, v304, v305, v306, v307) = (v383, v141, v385, v143, v144, v113, v114, v115);
														break 'b42;
													}
												}
											}
										} else {
											(v300, v301, v302, v303, v304, v305, v306, v307) = (v139, v141, v142, v143, v144, v113, v114, v115);
											break 'b42;
										}
									} else {
										(v300, v301, v302, v303, v304, v305, v306, v307) = (v139, v141, v142, v143, v144, v113, v114, v115);
										break 'b42;
									}
								}
								v308 = bic_r(v123, v300);
								(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v308, v301, v300, v302, v303, v304, v305, v306, v307);
								continue 'l7;
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v118 = bic_r(v7, v109);
				v119 = any(&v118);
				if v119 {
					'b31: {
						if a7 {
							if v119 {
								(v678, v679) = (0u32, v114);
								'l36: loop {
									'b49: {
										v680 = (v678 as u64);
										v684 = eq64(and_r(shr64(v115, (v680 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v685 = and_r(v118, v684);
										v686 = any(&v685);
										if v686 {
											v693 = add64(a6, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v679), R([vdupq_n_u32(0); 1])));
											sta_u8(v693, v685, splat(((v678 as u8)) as u32));
											v697 = bsl_r(v685, add_r(v679, splat(1u32 as u32)), v679);
											v700 = v697;
											break 'b49;
										} else {
											v700 = v679;
											break 'b49;
										}
									}
									if v119 {
										v702 = v678.wrapping_add(1u32);
										if v119 {
											if ((v702 < 64u32)) {
												(v678, v679) = (v702, v700);
												continue 'l36;
											} else {
												break 'b31;
											}
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								}
							} else {
								break 'b31;
							}
						} else {
							break 'b31;
						}
					}
					sta_u64(a4, v118, v111);
					sta_u32(a5, v118, v113);
					sta_u32(a8, v118, v114);
					v676 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v110);
					v81 = v676;
					break 'b5;
				} else {
					v81 = v110;
					break 'b5;
				}
			}
		} else {
			v79 = i9f5526838c466bac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v35, v39, a2, a3, v44, v49, v54, a7, v59);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i414e6e860b945221(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 47104);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla(cx.fp as u64 + 19968, 144);
			v108 = fla(cx.fp as u64 + 24576, 144);
			ic3bf94733f23b89a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v95, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v114);
			v116 = v115.wrapping_add(352u64);
			v117 = fla(cx.fp as u64 + 20096, 144);
			v118 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
			(((v116 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v118, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v95)] as u64));
			v122 = fla(cx.fp as u64 + 20084, 144);
			v123 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
			v124 = (((cx.fp as u64 + 20084).wrapping_add(first(&v95) as u64 * 144)) as *const u32).read_unaligned();
			if0e275549d887948(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v115, v124);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i419858bf6d1ec71d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i99cafc37fd2375a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41abb8709723c5a6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a3)[first(&v0)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
				v28 = ceq_r(v26, splat(4294967295u32 as u32));
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					sta_u32(a3, v29, a1);
					(v39, v40) = (v29, 3u32);
					break 'b6;
				} else {
					(v39, v40) = (v5, v9);
					break 'b6;
				}
			}
			v41 = bic_r(v0, v39);
			v42 = any(&v41);
			if v42 {
				v44 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v41, a0, v26);
				sta_u64(a2, v41, v44);
				v46 = bsl_r(v41, splat(4294967295u32 as u32), splat(v40 as u32));
				v34 = v46;
				break 'b5;
			} else {
				v34 = splat(v40 as u32);
				break 'b5;
			}
		} else {
			v32 = ie20edd886ec180e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, v14, v19);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41c2c68777156717(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v79: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v80: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(208u64 as u64));
			v19 = fla(cx.fp as u64 + 11264, 48);
			cpy(at((cx.fp as u64 + 11264), iota(0), 48), l64(v18), &v0, 48);
			v21 = fla(cx.fp as u64 + 11308, 48);
			v22 = ld_u32(((cx.fp as u64 + 11308)) as *const u8, iota(0), 48);
			v23 = ceq_r(v22, splat(2u32 as u32));
			v24 = v23;
			v25 = and_r(v0, v24);
			v26 = fla(cx.fp as u64 + 11300, 48);
			v27 = ld_u32(((cx.fp as u64 + 11300)) as *const u8, iota(0), 48);
			v29 = and_r(v23, ceq_r(v27, splat(1u32 as u32)));
			v30 = v29;
			v31 = and_r(v0, v30);
			v32 = fla(cx.fp as u64 + 11296, 48);
			v33 = ld_u32(((cx.fp as u64 + 11296)) as *const u8, iota(0), 48);
			v36 = and_r(v29, cne_r(v33, splat(0u32 as u32)));
			v37 = and_r(v0, v36);
			v38 = bic_r(v0, v37);
			v39 = any(&v38);
			if v39 {
				v45 = fla(cx.fp as u64 + 9472, 4);
				{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = i59cc62298e32b57b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, a1, a2, v45);
				v49 = ceq_r(v47, splat(4294967295u32 as u32));
				v50 = and_r(v38, v49);
				v51 = orr_r(v37, v50);
				v52 = bic_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					v56 = fla(cx.fp as u64 + 16896, 48);
					cpy(at((cx.fp as u64 + 16896), iota(0), 48), l64(v18), &v52, 48);
					v58 = ld_u64(((cx.fp as u64 + 16896)) as *const u8, iota(0), 48);
					v59 = fla(cx.fp as u64 + 16920, 48);
					v60 = ld_u32(((cx.fp as u64 + 16920)) as *const u8, iota(0), 48);
					v65 = lda_u32(add64(v58, mul64(cat_w(add_r(v60, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
					v66 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v52, a0, v65);
					v67 = add64(a0, splat64(224u64 as u64));
					v68 = lda_u64(v67, v52);
					v71 = lda_u32(add64(v68, cat_w(v47, R([vdupq_n_u32(0); 1]))), v52);
					(v74, v75, v76) = (v52, v71, splat(0u32 as u32));
					'l8: loop {
						'b13: {
							v77 = any(&v74);
							if v77 {
								v83 = cne_r(v75, splat(0u32 as u32));
								v84 = and_r(v74, v83);
								v85 = any(&v84);
								if v85 {
									v88 = sub_r(v75, splat(1u32 as u32));
									v89 = i2efa915cf7cd826c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v84, a0, a1, v66, v88);
									v90 = v89;
									v91 = and_r(v84, v90);
									v93 = bsl_r(v91, add_r(v76, splat(1u32 as u32)), v76);
									v94 = bic_r(v84, v51);
									v95 = any(&v94);
									if v95 {
										v98 = lda_u64(v67, v94);
										v99 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(8 * r))));
										v104 = lda_u32(add64(v98, cat_w(add_r(v99, mul_r(splat(4u32 as u32), v88)), R([vdupq_n_u32(0); 1]))), v94);
										v105 = bsl_r(v94, v104, v75);
										(v74, v75, v76) = (v94, v105, v93);
										continue 'l8;
									} else {
										v79 = v93;
										break 'b13;
									}
								} else {
									v79 = v76;
									break 'b13;
								}
							} else {
								v79 = v76;
								break 'b13;
							}
						}
						v80 = bsl_r(v52, v79, splat(0u32 as u32));
						v43 = v80;
						break 'b5;
					}
				} else {
					v43 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v43 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v41 = ic6a21180347f0fa6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `state_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41db49bb015cbc90(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v59: R<1>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	(((a3 as u64)) as *mut u64).write_unaligned(0u64);
	v11 = a3.wrapping_add(8u64);
	(((v11 as u64)) as *mut u64).write_unaligned(0u64);
	v13 = a3.wrapping_add(16u64);
	(((v13 as u64)) as *mut u64).write_unaligned(0u64);
	(v16, v17, v18) = (v1, a1, v8);
	'l1: loop {
		v19 = any(&v16);
		if v19 {
			v22 = cne_r(v17, splat(4294967295u32 as u32));
			v23 = and_r(v16, v22);
			v24 = any(&v23);
			if v24 {
				'b10: {
					v27 = fla(cx.fp as u64 + 6656, 80);
					v28 = fla(cx.fp as u64 + 9216, 80);
					if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v23, a0, v17);
					v30 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v23, 80);
					cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v23, 80);
					v33 = fla(cx.fp as u64 + 6720, 80);
					v34 = cne_r(ld_u8(((cx.fp as u64 + 6720)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v36 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
					v37 = and_r(v23, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i14b0f1b8764a64ee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v37, v27, a2, splat64(a3 as u64));
							v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
							v44 = and_r(v37, v43);
							v45 = any(&v44);
							if v45 {
								(((a3 as u64)) as *mut u64).write_unaligned(0u64);
								(((v11 as u64)) as *mut u64).write_unaligned(0u64);
								(((v13 as u64)) as *mut u64).write_unaligned(0u64);
								break 'b11;
							} else {
								break 'b11;
							}
						}
						v59 = orr_r(v18, v37);
						v48 = v59;
						break 'b10;
					} else {
						v48 = v18;
						break 'b10;
					}
				}
				v49 = bic_r(v23, v48);
				v50 = fla(cx.fp as u64 + 6708, 80);
				v51 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
				v52 = bsl_r(v49, v51, v17);
				(v16, v17, v18) = (v49, v52, v48);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41fba157416ebc7f(cx: Cx) {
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
	ib727c985f03734b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4201384fd7795ba0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i420ae72271531397(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = idf3c0080ef912844(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i8346f09381b91219(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 1]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 1]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = idf3c0080ef912844(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i8346f09381b91219(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = icb6fd4e0be66dbad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

