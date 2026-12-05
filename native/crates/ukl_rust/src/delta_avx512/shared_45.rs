//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_claim`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic301324cfee4941e(cx: Cx) {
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
	i606f6b3ca3d28bf7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic38cde4992d0599b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i73f775e444c5575b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ad4cab15aa2f66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3da18a88b423117(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: bool;
	let mut v11: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v35: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = false;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v11);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v35, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v35, v34);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v59, v58);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v11, v10);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4215604efc63699(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = a3;
		v10 = and_r(v1, v9);
		v11 = lda_u32(a1, v10);
		v14 = and_r(a3, ceq_r(v11, splat(0u32 as u32)));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = lda_u32(add64(a1, splat64(16u64 as u64)), v15);
			v22 = i0bc519beca73ede6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v15, a0, add_r(v20, a2), 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v25);
}

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4488d9f2a93ea91(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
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
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic47be5b03d509a22(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, splat(a1 as u32));
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, splat(a1 as u32), v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add64(a0, splat64(44u64 as u64));
							v39 = lda_u32(v38, v34);
							v40 = add_r(v39, v19);
							v41 = lda_u32(v38, v34);
							v43 = i8d88fb77e1ac95b6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v40, add_r(v41, a2));
							v44 = bsl_r(v34, v43, v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v56 = add_r(v19, splat(1u32 as u32));
						(v18, v19, v20, v21) = (v28, v56, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ce09ef4e4ca123(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic52a541b0b1835ca(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v39: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v40: R<1>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v5 = R([vdupq_n_u32(0); 1]);
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, v4, v5);
			'l3: loop {
				'b9: {
					v15 = (cx.fp as u64).wrapping_add(8960);
					ie730fe2d3e71e2a2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, v12);
					v17 = (cx.fp as u64).wrapping_add(20992);
					core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
					v20 = (((v15.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v22 = (((v15.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v24 = (((v15.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v20)) {
						'b10: {
							if ((a2 < v22)) {
								v39 = v12;
								break 'b10;
							} else {
								v39 = 4294967295u32;
								break 'b10;
							}
						}
						v40 = orr_r(v14, v0);
						(v42, v43, v44) = (v40, v12, v39);
						break 'b9;
					} else {
						(v42, v43, v44) = (v14, v24, v13);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v42);
				v46 = any(&v45);
				if v46 {
					if ((v43 != 4294967295u32)) {
						(v12, v13, v14) = (v43, v44, v42);
						continue 'l3;
					} else {
						(v27, v28) = (v42, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v42, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, v4);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic52d5b7fb5e34424(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14080);
		ibd99d4745754a7b9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v15 = (((v10.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(22784);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `blk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic59ec7a5fd4ec438(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v101: R<2>;
	let mut v113: bool;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v125: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v138: R<2>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v162: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v175: R<2>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v199: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v212: R<2>;
	let mut v224: bool;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v236: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v249: R<2>;
	let mut v261: bool;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v273: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<1>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v286: R<2>;
	let mut v298: bool;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v310: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v323: R<2>;
	let mut v335: bool;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<2>;
	let mut v347: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v360: R<2>;
	let mut v372: bool;
	let mut v374: R<2>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v396: R<2>;
	let mut v384: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v397: R<2>;
	let mut v409: bool;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v433: R<2>;
	let mut v421: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v434: R<2>;
	let mut v446: bool;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v470: R<2>;
	let mut v458: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<1>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v471: R<2>;
	let mut v483: bool;
	let mut v485: R<2>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v495: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<1>;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v508: R<2>;
	let mut v520: bool;
	let mut v522: R<2>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v534: R<2>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v544: R<2>;
	let mut v532: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v545: R<2>;
	let mut v557: bool;
	let mut v559: R<2>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v581: R<2>;
	let mut v569: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v588: R<1>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v582: R<2>;
	let mut v594: bool;
	let mut v596: R<2>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v618: R<2>;
	let mut v606: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: R<1>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v619: R<2>;
	let mut v631: bool;
	let mut v633: R<2>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v642: R<2>;
	let mut v645: R<2>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v655: R<2>;
	let mut v643: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v662: R<1>;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v656: R<2>;
	let mut v668: bool;
	let mut v670: R<2>;
	let mut v672: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v679: R<2>;
	let mut v682: R<2>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v692: R<2>;
	let mut v680: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v699: R<1>;
	let mut v701: R<2>;
	let mut v704: R<2>;
	let mut v693: R<2>;
	let mut v705: bool;
	let mut v707: R<2>;
	let mut v709: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v716: R<2>;
	let mut v719: R<2>;
	let mut v721: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v729: R<2>;
	let mut v717: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v736: R<1>;
	let mut v738: R<2>;
	let mut v741: R<2>;
	let mut v730: R<2>;
	let mut v742: bool;
	let mut v744: R<2>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v753: R<2>;
	let mut v756: R<2>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v766: R<2>;
	let mut v754: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v773: R<1>;
	let mut v775: R<2>;
	let mut v778: R<2>;
	let mut v767: R<2>;
	let mut v779: bool;
	let mut v781: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = lda_u64(a0, v21);
		v49 = ibac287bf207d4039(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, a1);
		v51 = lda_u64(add64(v49, splat64(16u64 as u64)), v21);
		v52 = add64(a0, splat64(168u64 as u64));
		v53 = lda_u64(v52, v21);
		v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v21);
		v57 = lo::<1, 2>(shr64(v51, (32u64 as u32) % 64));
		v59 = ceq_r(v55, v57);
		v60 = and_r(v21, v59);
		v61 = bic_r(v21, v59);
		v62 = any(&v60);
		if v62 {
			v65 = lda_u64(add64(a0, splat64(8u64 as u64)), v60);
			v66 = lda_u64(v52, v60);
			v68 = lda_u32(add64(v66, splat64(4u64 as u64)), v60);
			v70 = sub64(v65, cat_w(v68, R([vdupq_n_u32(0); 1])));
			v73 = v70;
			break 'b3;
		} else {
			v73 = splat64(v29 as u64);
			break 'b3;
		}
	}
	'b8: {
		v74 = any(&v61);
		if v74 {
			'b11: {
				v76 = lda_u64(v52, v61);
				v78 = lda_u32(add64(v76, splat64(0u64 as u64)), v61);
				v80 = ceq_r(v78, splat(0u32 as u32));
				v81 = bic_r(v61, v80);
				v82 = any(&v81);
				if v82 {
					'b12: {
						v90 = lda_u64(v52, v81);
						v92 = lda_u32(add64(v90, splat64(8u64 as u64)), v81);
						v94 = ceq_r(v92, v57);
						v95 = and_r(v81, v94);
						v96 = bic_r(v81, v94);
						v97 = any(&v95);
						if v97 {
							v104 = lda_u64(add64(a0, splat64(16u64 as u64)), v95);
							v105 = lda_u64(v52, v95);
							v107 = lda_u32(add64(v105, splat64(12u64 as u64)), v95);
							v109 = sub64(v104, cat_w(v107, R([vdupq_n_u32(0); 1])));
							v112 = v109;
							break 'b12;
						} else {
							v112 = splat64(v29 as u64);
							break 'b12;
						}
					}
					'b17: {
						v113 = any(&v96);
						if v113 {
							'b20: {
								v115 = lda_u64(v52, v96);
								v117 = lda_u32(add64(v115, splat64(8u64 as u64)), v96);
								v119 = ceq_r(v117, splat(0u32 as u32));
								v120 = bic_r(v96, v119);
								v121 = any(&v120);
								if v121 {
									'b21: {
										v127 = lda_u64(v52, v120);
										v129 = lda_u32(add64(v127, splat64(16u64 as u64)), v120);
										v131 = ceq_r(v129, v57);
										v132 = and_r(v120, v131);
										v133 = bic_r(v120, v131);
										v134 = any(&v132);
										if v134 {
											v141 = lda_u64(add64(a0, splat64(24u64 as u64)), v132);
											v142 = lda_u64(v52, v132);
											v144 = lda_u32(add64(v142, splat64(20u64 as u64)), v132);
											v146 = sub64(v141, cat_w(v144, R([vdupq_n_u32(0); 1])));
											v149 = v146;
											break 'b21;
										} else {
											v149 = splat64(v29 as u64);
											break 'b21;
										}
									}
									'b26: {
										v150 = any(&v133);
										if v150 {
											'b29: {
												v152 = lda_u64(v52, v133);
												v154 = lda_u32(add64(v152, splat64(16u64 as u64)), v133);
												v156 = ceq_r(v154, splat(0u32 as u32));
												v157 = bic_r(v133, v156);
												v158 = any(&v157);
												if v158 {
													'b30: {
														v164 = lda_u64(v52, v157);
														v166 = lda_u32(add64(v164, splat64(24u64 as u64)), v157);
														v168 = ceq_r(v166, v57);
														v169 = and_r(v157, v168);
														v170 = bic_r(v157, v168);
														v171 = any(&v169);
														if v171 {
															v178 = lda_u64(add64(a0, splat64(32u64 as u64)), v169);
															v179 = lda_u64(v52, v169);
															v181 = lda_u32(add64(v179, splat64(28u64 as u64)), v169);
															v183 = sub64(v178, cat_w(v181, R([vdupq_n_u32(0); 1])));
															v186 = v183;
															break 'b30;
														} else {
															v186 = splat64(v29 as u64);
															break 'b30;
														}
													}
													'b35: {
														v187 = any(&v170);
														if v187 {
															'b38: {
																v189 = lda_u64(v52, v170);
																v191 = lda_u32(add64(v189, splat64(24u64 as u64)), v170);
																v193 = ceq_r(v191, splat(0u32 as u32));
																v194 = bic_r(v170, v193);
																v195 = any(&v194);
																if v195 {
																	'b39: {
																		v201 = lda_u64(v52, v194);
																		v203 = lda_u32(add64(v201, splat64(32u64 as u64)), v194);
																		v205 = ceq_r(v203, v57);
																		v206 = and_r(v194, v205);
																		v207 = bic_r(v194, v205);
																		v208 = any(&v206);
																		if v208 {
																			v215 = lda_u64(add64(a0, splat64(40u64 as u64)), v206);
																			v216 = lda_u64(v52, v206);
																			v218 = lda_u32(add64(v216, splat64(36u64 as u64)), v206);
																			v220 = sub64(v215, cat_w(v218, R([vdupq_n_u32(0); 1])));
																			v223 = v220;
																			break 'b39;
																		} else {
																			v223 = splat64(v29 as u64);
																			break 'b39;
																		}
																	}
																	'b44: {
																		v224 = any(&v207);
																		if v224 {
																			'b47: {
																				v226 = lda_u64(v52, v207);
																				v228 = lda_u32(add64(v226, splat64(32u64 as u64)), v207);
																				v230 = ceq_r(v228, splat(0u32 as u32));
																				v231 = bic_r(v207, v230);
																				v232 = any(&v231);
																				if v232 {
																					'b48: {
																						v238 = lda_u64(v52, v231);
																						v240 = lda_u32(add64(v238, splat64(40u64 as u64)), v231);
																						v242 = ceq_r(v240, v57);
																						v243 = and_r(v231, v242);
																						v244 = bic_r(v231, v242);
																						v245 = any(&v243);
																						if v245 {
																							v252 = lda_u64(add64(a0, splat64(48u64 as u64)), v243);
																							v253 = lda_u64(v52, v243);
																							v255 = lda_u32(add64(v253, splat64(44u64 as u64)), v243);
																							v257 = sub64(v252, cat_w(v255, R([vdupq_n_u32(0); 1])));
																							v260 = v257;
																							break 'b48;
																						} else {
																							v260 = splat64(v29 as u64);
																							break 'b48;
																						}
																					}
																					'b53: {
																						v261 = any(&v244);
																						if v261 {
																							'b56: {
																								v263 = lda_u64(v52, v244);
																								v265 = lda_u32(add64(v263, splat64(40u64 as u64)), v244);
																								v267 = ceq_r(v265, splat(0u32 as u32));
																								v268 = bic_r(v244, v267);
																								v269 = any(&v268);
																								if v269 {
																									'b57: {
																										v275 = lda_u64(v52, v268);
																										v277 = lda_u32(add64(v275, splat64(48u64 as u64)), v268);
																										v279 = ceq_r(v277, v57);
																										v280 = and_r(v268, v279);
																										v281 = bic_r(v268, v279);
																										v282 = any(&v280);
																										if v282 {
																											v289 = lda_u64(add64(a0, splat64(56u64 as u64)), v280);
																											v290 = lda_u64(v52, v280);
																											v292 = lda_u32(add64(v290, splat64(52u64 as u64)), v280);
																											v294 = sub64(v289, cat_w(v292, R([vdupq_n_u32(0); 1])));
																											v297 = v294;
																											break 'b57;
																										} else {
																											v297 = splat64(v29 as u64);
																											break 'b57;
																										}
																									}
																									'b62: {
																										v298 = any(&v281);
																										if v298 {
																											'b65: {
																												v300 = lda_u64(v52, v281);
																												v302 = lda_u32(add64(v300, splat64(48u64 as u64)), v281);
																												v304 = ceq_r(v302, splat(0u32 as u32));
																												v305 = bic_r(v281, v304);
																												v306 = any(&v305);
																												if v306 {
																													'b66: {
																														v312 = lda_u64(v52, v305);
																														v314 = lda_u32(add64(v312, splat64(56u64 as u64)), v305);
																														v316 = ceq_r(v314, v57);
																														v317 = and_r(v305, v316);
																														v318 = bic_r(v305, v316);
																														v319 = any(&v317);
																														if v319 {
																															v326 = lda_u64(add64(a0, splat64(64u64 as u64)), v317);
																															v327 = lda_u64(v52, v317);
																															v329 = lda_u32(add64(v327, splat64(60u64 as u64)), v317);
																															v331 = sub64(v326, cat_w(v329, R([vdupq_n_u32(0); 1])));
																															v334 = v331;
																															break 'b66;
																														} else {
																															v334 = splat64(v29 as u64);
																															break 'b66;
																														}
																													}
																													'b71: {
																														v335 = any(&v318);
																														if v335 {
																															'b74: {
																																v337 = lda_u64(v52, v318);
																																v339 = lda_u32(add64(v337, splat64(56u64 as u64)), v318);
																																v341 = ceq_r(v339, splat(0u32 as u32));
																																v342 = bic_r(v318, v341);
																																v343 = any(&v342);
																																if v343 {
																																	'b75: {
																																		v349 = lda_u64(v52, v342);
																																		v351 = lda_u32(add64(v349, splat64(64u64 as u64)), v342);
																																		v353 = ceq_r(v351, v57);
																																		v354 = and_r(v342, v353);
																																		v355 = bic_r(v342, v353);
																																		v356 = any(&v354);
																																		if v356 {
																																			v363 = lda_u64(add64(a0, splat64(72u64 as u64)), v354);
																																			v364 = lda_u64(v52, v354);
																																			v366 = lda_u32(add64(v364, splat64(68u64 as u64)), v354);
																																			v368 = sub64(v363, cat_w(v366, R([vdupq_n_u32(0); 1])));
																																			v371 = v368;
																																			break 'b75;
																																		} else {
																																			v371 = splat64(v29 as u64);
																																			break 'b75;
																																		}
																																	}
																																	'b80: {
																																		v372 = any(&v355);
																																		if v372 {
																																			'b83: {
																																				v374 = lda_u64(v52, v355);
																																				v376 = lda_u32(add64(v374, splat64(64u64 as u64)), v355);
																																				v378 = ceq_r(v376, splat(0u32 as u32));
																																				v379 = bic_r(v355, v378);
																																				v380 = any(&v379);
																																				if v380 {
																																					'b84: {
																																						v386 = lda_u64(v52, v379);
																																						v388 = lda_u32(add64(v386, splat64(72u64 as u64)), v379);
																																						v390 = ceq_r(v388, v57);
																																						v391 = and_r(v379, v390);
																																						v392 = bic_r(v379, v390);
																																						v393 = any(&v391);
																																						if v393 {
																																							v400 = lda_u64(add64(a0, splat64(80u64 as u64)), v391);
																																							v401 = lda_u64(v52, v391);
																																							v403 = lda_u32(add64(v401, splat64(76u64 as u64)), v391);
																																							v405 = sub64(v400, cat_w(v403, R([vdupq_n_u32(0); 1])));
																																							v408 = v405;
																																							break 'b84;
																																						} else {
																																							v408 = splat64(v29 as u64);
																																							break 'b84;
																																						}
																																					}
																																					'b89: {
																																						v409 = any(&v392);
																																						if v409 {
																																							'b92: {
																																								v411 = lda_u64(v52, v392);
																																								v413 = lda_u32(add64(v411, splat64(72u64 as u64)), v392);
																																								v415 = ceq_r(v413, splat(0u32 as u32));
																																								v416 = bic_r(v392, v415);
																																								v417 = any(&v416);
																																								if v417 {
																																									'b93: {
																																										v423 = lda_u64(v52, v416);
																																										v425 = lda_u32(add64(v423, splat64(80u64 as u64)), v416);
																																										v427 = ceq_r(v425, v57);
																																										v428 = and_r(v416, v427);
																																										v429 = bic_r(v416, v427);
																																										v430 = any(&v428);
																																										if v430 {
																																											v437 = lda_u64(add64(a0, splat64(88u64 as u64)), v428);
																																											v438 = lda_u64(v52, v428);
																																											v440 = lda_u32(add64(v438, splat64(84u64 as u64)), v428);
																																											v442 = sub64(v437, cat_w(v440, R([vdupq_n_u32(0); 1])));
																																											v445 = v442;
																																											break 'b93;
																																										} else {
																																											v445 = splat64(v29 as u64);
																																											break 'b93;
																																										}
																																									}
																																									'b98: {
																																										v446 = any(&v429);
																																										if v446 {
																																											'b101: {
																																												v448 = lda_u64(v52, v429);
																																												v450 = lda_u32(add64(v448, splat64(80u64 as u64)), v429);
																																												v452 = ceq_r(v450, splat(0u32 as u32));
																																												v453 = bic_r(v429, v452);
																																												v454 = any(&v453);
																																												if v454 {
																																													'b102: {
																																														v460 = lda_u64(v52, v453);
																																														v462 = lda_u32(add64(v460, splat64(88u64 as u64)), v453);
																																														v464 = ceq_r(v462, v57);
																																														v465 = and_r(v453, v464);
																																														v466 = bic_r(v453, v464);
																																														v467 = any(&v465);
																																														if v467 {
																																															v474 = lda_u64(add64(a0, splat64(96u64 as u64)), v465);
																																															v475 = lda_u64(v52, v465);
																																															v477 = lda_u32(add64(v475, splat64(92u64 as u64)), v465);
																																															v479 = sub64(v474, cat_w(v477, R([vdupq_n_u32(0); 1])));
																																															v482 = v479;
																																															break 'b102;
																																														} else {
																																															v482 = splat64(v29 as u64);
																																															break 'b102;
																																														}
																																													}
																																													'b107: {
																																														v483 = any(&v466);
																																														if v483 {
																																															'b110: {
																																																v485 = lda_u64(v52, v466);
																																																v487 = lda_u32(add64(v485, splat64(88u64 as u64)), v466);
																																																v489 = ceq_r(v487, splat(0u32 as u32));
																																																v490 = bic_r(v466, v489);
																																																v491 = any(&v490);
																																																if v491 {
																																																	'b111: {
																																																		v497 = lda_u64(v52, v490);
																																																		v499 = lda_u32(add64(v497, splat64(96u64 as u64)), v490);
																																																		v501 = ceq_r(v499, v57);
																																																		v502 = and_r(v490, v501);
																																																		v503 = bic_r(v490, v501);
																																																		v504 = any(&v502);
																																																		if v504 {
																																																			v511 = lda_u64(add64(a0, splat64(104u64 as u64)), v502);
																																																			v512 = lda_u64(v52, v502);
																																																			v514 = lda_u32(add64(v512, splat64(100u64 as u64)), v502);
																																																			v516 = sub64(v511, cat_w(v514, R([vdupq_n_u32(0); 1])));
																																																			v519 = v516;
																																																			break 'b111;
																																																		} else {
																																																			v519 = splat64(v29 as u64);
																																																			break 'b111;
																																																		}
																																																	}
																																																	'b116: {
																																																		v520 = any(&v503);
																																																		if v520 {
																																																			'b119: {
																																																				v522 = lda_u64(v52, v503);
																																																				v524 = lda_u32(add64(v522, splat64(96u64 as u64)), v503);
																																																				v526 = ceq_r(v524, splat(0u32 as u32));
																																																				v527 = bic_r(v503, v526);
																																																				v528 = any(&v527);
																																																				if v528 {
																																																					'b120: {
																																																						v534 = lda_u64(v52, v527);
																																																						v536 = lda_u32(add64(v534, splat64(104u64 as u64)), v527);
																																																						v538 = ceq_r(v536, v57);
																																																						v539 = and_r(v527, v538);
																																																						v540 = bic_r(v527, v538);
																																																						v541 = any(&v539);
																																																						if v541 {
																																																							v548 = lda_u64(add64(a0, splat64(112u64 as u64)), v539);
																																																							v549 = lda_u64(v52, v539);
																																																							v551 = lda_u32(add64(v549, splat64(108u64 as u64)), v539);
																																																							v553 = sub64(v548, cat_w(v551, R([vdupq_n_u32(0); 1])));
																																																							v556 = v553;
																																																							break 'b120;
																																																						} else {
																																																							v556 = splat64(v29 as u64);
																																																							break 'b120;
																																																						}
																																																					}
																																																					'b125: {
																																																						v557 = any(&v540);
																																																						if v557 {
																																																							'b128: {
																																																								v559 = lda_u64(v52, v540);
																																																								v561 = lda_u32(add64(v559, splat64(104u64 as u64)), v540);
																																																								v563 = ceq_r(v561, splat(0u32 as u32));
																																																								v564 = bic_r(v540, v563);
																																																								v565 = any(&v564);
																																																								if v565 {
																																																									'b129: {
																																																										v571 = lda_u64(v52, v564);
																																																										v573 = lda_u32(add64(v571, splat64(112u64 as u64)), v564);
																																																										v575 = ceq_r(v573, v57);
																																																										v576 = and_r(v564, v575);
																																																										v577 = bic_r(v564, v575);
																																																										v578 = any(&v576);
																																																										if v578 {
																																																											v585 = lda_u64(add64(a0, splat64(120u64 as u64)), v576);
																																																											v586 = lda_u64(v52, v576);
																																																											v588 = lda_u32(add64(v586, splat64(116u64 as u64)), v576);
																																																											v590 = sub64(v585, cat_w(v588, R([vdupq_n_u32(0); 1])));
																																																											v593 = v590;
																																																											break 'b129;
																																																										} else {
																																																											v593 = splat64(v29 as u64);
																																																											break 'b129;
																																																										}
																																																									}
																																																									'b134: {
																																																										v594 = any(&v577);
																																																										if v594 {
																																																											'b137: {
																																																												v596 = lda_u64(v52, v577);
																																																												v598 = lda_u32(add64(v596, splat64(112u64 as u64)), v577);
																																																												v600 = ceq_r(v598, splat(0u32 as u32));
																																																												v601 = bic_r(v577, v600);
																																																												v602 = any(&v601);
																																																												if v602 {
																																																													'b138: {
																																																														v608 = lda_u64(v52, v601);
																																																														v610 = lda_u32(add64(v608, splat64(120u64 as u64)), v601);
																																																														v612 = ceq_r(v610, v57);
																																																														v613 = and_r(v601, v612);
																																																														v614 = bic_r(v601, v612);
																																																														v615 = any(&v613);
																																																														if v615 {
																																																															v622 = lda_u64(add64(a0, splat64(128u64 as u64)), v613);
																																																															v623 = lda_u64(v52, v613);
																																																															v625 = lda_u32(add64(v623, splat64(124u64 as u64)), v613);
																																																															v627 = sub64(v622, cat_w(v625, R([vdupq_n_u32(0); 1])));
																																																															v630 = v627;
																																																															break 'b138;
																																																														} else {
																																																															v630 = splat64(v29 as u64);
																																																															break 'b138;
																																																														}
																																																													}
																																																													'b143: {
																																																														v631 = any(&v614);
																																																														if v631 {
																																																															'b146: {
																																																																v633 = lda_u64(v52, v614);
																																																																v635 = lda_u32(add64(v633, splat64(120u64 as u64)), v614);
																																																																v637 = ceq_r(v635, splat(0u32 as u32));
																																																																v638 = bic_r(v614, v637);
																																																																v639 = any(&v638);
																																																																if v639 {
																																																																	'b147: {
																																																																		v645 = lda_u64(v52, v638);
																																																																		v647 = lda_u32(add64(v645, splat64(128u64 as u64)), v638);
																																																																		v649 = ceq_r(v647, v57);
																																																																		v650 = and_r(v638, v649);
																																																																		v651 = bic_r(v638, v649);
																																																																		v652 = any(&v650);
																																																																		if v652 {
																																																																			v659 = lda_u64(add64(a0, splat64(136u64 as u64)), v650);
																																																																			v660 = lda_u64(v52, v650);
																																																																			v662 = lda_u32(add64(v660, splat64(132u64 as u64)), v650);
																																																																			v664 = sub64(v659, cat_w(v662, R([vdupq_n_u32(0); 1])));
																																																																			v667 = v664;
																																																																			break 'b147;
																																																																		} else {
																																																																			v667 = splat64(v29 as u64);
																																																																			break 'b147;
																																																																		}
																																																																	}
																																																																	'b152: {
																																																																		v668 = any(&v651);
																																																																		if v668 {
																																																																			'b155: {
																																																																				v670 = lda_u64(v52, v651);
																																																																				v672 = lda_u32(add64(v670, splat64(128u64 as u64)), v651);
																																																																				v674 = ceq_r(v672, splat(0u32 as u32));
																																																																				v675 = bic_r(v651, v674);
																																																																				v676 = any(&v675);
																																																																				if v676 {
																																																																					'b156: {
																																																																						v682 = lda_u64(v52, v675);
																																																																						v684 = lda_u32(add64(v682, splat64(136u64 as u64)), v675);
																																																																						v686 = ceq_r(v684, v57);
																																																																						v687 = and_r(v675, v686);
																																																																						v688 = bic_r(v675, v686);
																																																																						v689 = any(&v687);
																																																																						if v689 {
																																																																							v696 = lda_u64(add64(a0, splat64(144u64 as u64)), v687);
																																																																							v697 = lda_u64(v52, v687);
																																																																							v699 = lda_u32(add64(v697, splat64(140u64 as u64)), v687);
																																																																							v701 = sub64(v696, cat_w(v699, R([vdupq_n_u32(0); 1])));
																																																																							v704 = v701;
																																																																							break 'b156;
																																																																						} else {
																																																																							v704 = splat64(v29 as u64);
																																																																							break 'b156;
																																																																						}
																																																																					}
																																																																					'b161: {
																																																																						v705 = any(&v688);
																																																																						if v705 {
																																																																							'b164: {
																																																																								v707 = lda_u64(v52, v688);
																																																																								v709 = lda_u32(add64(v707, splat64(136u64 as u64)), v688);
																																																																								v711 = ceq_r(v709, splat(0u32 as u32));
																																																																								v712 = bic_r(v688, v711);
																																																																								v713 = any(&v712);
																																																																								if v713 {
																																																																									'b165: {
																																																																										v719 = lda_u64(v52, v712);
																																																																										v721 = lda_u32(add64(v719, splat64(144u64 as u64)), v712);
																																																																										v723 = ceq_r(v721, v57);
																																																																										v724 = and_r(v712, v723);
																																																																										v725 = bic_r(v712, v723);
																																																																										v726 = any(&v724);
																																																																										if v726 {
																																																																											v733 = lda_u64(add64(a0, splat64(152u64 as u64)), v724);
																																																																											v734 = lda_u64(v52, v724);
																																																																											v736 = lda_u32(add64(v734, splat64(148u64 as u64)), v724);
																																																																											v738 = sub64(v733, cat_w(v736, R([vdupq_n_u32(0); 1])));
																																																																											v741 = v738;
																																																																											break 'b165;
																																																																										} else {
																																																																											v741 = splat64(v29 as u64);
																																																																											break 'b165;
																																																																										}
																																																																									}
																																																																									'b170: {
																																																																										v742 = any(&v725);
																																																																										if v742 {
																																																																											'b173: {
																																																																												v744 = lda_u64(v52, v725);
																																																																												v746 = lda_u32(add64(v744, splat64(144u64 as u64)), v725);
																																																																												v748 = ceq_r(v746, splat(0u32 as u32));
																																																																												v749 = bic_r(v725, v748);
																																																																												v750 = any(&v749);
																																																																												if v750 {
																																																																													'b174: {
																																																																														v756 = lda_u64(v52, v749);
																																																																														v758 = lda_u32(add64(v756, splat64(152u64 as u64)), v749);
																																																																														v760 = ceq_r(v758, v57);
																																																																														v761 = and_r(v749, v760);
																																																																														v762 = bic_r(v749, v760);
																																																																														v763 = any(&v761);
																																																																														if v763 {
																																																																															v770 = lda_u64(add64(a0, splat64(160u64 as u64)), v761);
																																																																															v771 = lda_u64(v52, v761);
																																																																															v773 = lda_u32(add64(v771, splat64(156u64 as u64)), v761);
																																																																															v775 = sub64(v770, cat_w(v773, R([vdupq_n_u32(0); 1])));
																																																																															v778 = v775;
																																																																															break 'b174;
																																																																														} else {
																																																																															v778 = splat64(v29 as u64);
																																																																															break 'b174;
																																																																														}
																																																																													}
																																																																													'b177: {
																																																																														v779 = any(&v762);
																																																																														if v779 {
																																																																															v781 = bsl_w(v762, splat64(0u64 as u64), v778);
																																																																															v784 = v781;
																																																																															break 'b177;
																																																																														} else {
																																																																															v784 = v778;
																																																																															break 'b177;
																																																																														}
																																																																													}
																																																																													v785 = bsl_w(v749, v784, splat64(0u64 as u64));
																																																																													v766 = v785;
																																																																													break 'b173;
																																																																												} else {
																																																																													v766 = splat64(0u64 as u64);
																																																																													break 'b173;
																																																																												}
																																																																											}
																																																																											v767 = bsl_w(v725, v766, v741);
																																																																											v753 = v767;
																																																																											break 'b170;
																																																																										} else {
																																																																											v753 = v741;
																																																																											break 'b170;
																																																																										}
																																																																									}
																																																																									v754 = bsl_w(v712, v753, splat64(0u64 as u64));
																																																																									v729 = v754;
																																																																									break 'b164;
																																																																								} else {
																																																																									v729 = splat64(0u64 as u64);
																																																																									break 'b164;
																																																																								}
																																																																							}
																																																																							v730 = bsl_w(v688, v729, v704);
																																																																							v716 = v730;
																																																																							break 'b161;
																																																																						} else {
																																																																							v716 = v704;
																																																																							break 'b161;
																																																																						}
																																																																					}
																																																																					v717 = bsl_w(v675, v716, splat64(0u64 as u64));
																																																																					v692 = v717;
																																																																					break 'b155;
																																																																				} else {
																																																																					v692 = splat64(0u64 as u64);
																																																																					break 'b155;
																																																																				}
																																																																			}
																																																																			v693 = bsl_w(v651, v692, v667);
																																																																			v679 = v693;
																																																																			break 'b152;
																																																																		} else {
																																																																			v679 = v667;
																																																																			break 'b152;
																																																																		}
																																																																	}
																																																																	v680 = bsl_w(v638, v679, splat64(0u64 as u64));
																																																																	v655 = v680;
																																																																	break 'b146;
																																																																} else {
																																																																	v655 = splat64(0u64 as u64);
																																																																	break 'b146;
																																																																}
																																																															}
																																																															v656 = bsl_w(v614, v655, v630);
																																																															v642 = v656;
																																																															break 'b143;
																																																														} else {
																																																															v642 = v630;
																																																															break 'b143;
																																																														}
																																																													}
																																																													v643 = bsl_w(v601, v642, splat64(0u64 as u64));
																																																													v618 = v643;
																																																													break 'b137;
																																																												} else {
																																																													v618 = splat64(0u64 as u64);
																																																													break 'b137;
																																																												}
																																																											}
																																																											v619 = bsl_w(v577, v618, v593);
																																																											v605 = v619;
																																																											break 'b134;
																																																										} else {
																																																											v605 = v593;
																																																											break 'b134;
																																																										}
																																																									}
																																																									v606 = bsl_w(v564, v605, splat64(0u64 as u64));
																																																									v581 = v606;
																																																									break 'b128;
																																																								} else {
																																																									v581 = splat64(0u64 as u64);
																																																									break 'b128;
																																																								}
																																																							}
																																																							v582 = bsl_w(v540, v581, v556);
																																																							v568 = v582;
																																																							break 'b125;
																																																						} else {
																																																							v568 = v556;
																																																							break 'b125;
																																																						}
																																																					}
																																																					v569 = bsl_w(v527, v568, splat64(0u64 as u64));
																																																					v544 = v569;
																																																					break 'b119;
																																																				} else {
																																																					v544 = splat64(0u64 as u64);
																																																					break 'b119;
																																																				}
																																																			}
																																																			v545 = bsl_w(v503, v544, v519);
																																																			v531 = v545;
																																																			break 'b116;
																																																		} else {
																																																			v531 = v519;
																																																			break 'b116;
																																																		}
																																																	}
																																																	v532 = bsl_w(v490, v531, splat64(0u64 as u64));
																																																	v507 = v532;
																																																	break 'b110;
																																																} else {
																																																	v507 = splat64(0u64 as u64);
																																																	break 'b110;
																																																}
																																															}
																																															v508 = bsl_w(v466, v507, v482);
																																															v494 = v508;
																																															break 'b107;
																																														} else {
																																															v494 = v482;
																																															break 'b107;
																																														}
																																													}
																																													v495 = bsl_w(v453, v494, splat64(0u64 as u64));
																																													v470 = v495;
																																													break 'b101;
																																												} else {
																																													v470 = splat64(0u64 as u64);
																																													break 'b101;
																																												}
																																											}
																																											v471 = bsl_w(v429, v470, v445);
																																											v457 = v471;
																																											break 'b98;
																																										} else {
																																											v457 = v445;
																																											break 'b98;
																																										}
																																									}
																																									v458 = bsl_w(v416, v457, splat64(0u64 as u64));
																																									v433 = v458;
																																									break 'b92;
																																								} else {
																																									v433 = splat64(0u64 as u64);
																																									break 'b92;
																																								}
																																							}
																																							v434 = bsl_w(v392, v433, v408);
																																							v420 = v434;
																																							break 'b89;
																																						} else {
																																							v420 = v408;
																																							break 'b89;
																																						}
																																					}
																																					v421 = bsl_w(v379, v420, splat64(0u64 as u64));
																																					v396 = v421;
																																					break 'b83;
																																				} else {
																																					v396 = splat64(0u64 as u64);
																																					break 'b83;
																																				}
																																			}
																																			v397 = bsl_w(v355, v396, v371);
																																			v383 = v397;
																																			break 'b80;
																																		} else {
																																			v383 = v371;
																																			break 'b80;
																																		}
																																	}
																																	v384 = bsl_w(v342, v383, splat64(0u64 as u64));
																																	v359 = v384;
																																	break 'b74;
																																} else {
																																	v359 = splat64(0u64 as u64);
																																	break 'b74;
																																}
																															}
																															v360 = bsl_w(v318, v359, v334);
																															v346 = v360;
																															break 'b71;
																														} else {
																															v346 = v334;
																															break 'b71;
																														}
																													}
																													v347 = bsl_w(v305, v346, splat64(0u64 as u64));
																													v322 = v347;
																													break 'b65;
																												} else {
																													v322 = splat64(0u64 as u64);
																													break 'b65;
																												}
																											}
																											v323 = bsl_w(v281, v322, v297);
																											v309 = v323;
																											break 'b62;
																										} else {
																											v309 = v297;
																											break 'b62;
																										}
																									}
																									v310 = bsl_w(v268, v309, splat64(0u64 as u64));
																									v285 = v310;
																									break 'b56;
																								} else {
																									v285 = splat64(0u64 as u64);
																									break 'b56;
																								}
																							}
																							v286 = bsl_w(v244, v285, v260);
																							v272 = v286;
																							break 'b53;
																						} else {
																							v272 = v260;
																							break 'b53;
																						}
																					}
																					v273 = bsl_w(v231, v272, splat64(0u64 as u64));
																					v248 = v273;
																					break 'b47;
																				} else {
																					v248 = splat64(0u64 as u64);
																					break 'b47;
																				}
																			}
																			v249 = bsl_w(v207, v248, v223);
																			v235 = v249;
																			break 'b44;
																		} else {
																			v235 = v223;
																			break 'b44;
																		}
																	}
																	v236 = bsl_w(v194, v235, splat64(0u64 as u64));
																	v211 = v236;
																	break 'b38;
																} else {
																	v211 = splat64(0u64 as u64);
																	break 'b38;
																}
															}
															v212 = bsl_w(v170, v211, v186);
															v198 = v212;
															break 'b35;
														} else {
															v198 = v186;
															break 'b35;
														}
													}
													v199 = bsl_w(v157, v198, splat64(0u64 as u64));
													v174 = v199;
													break 'b29;
												} else {
													v174 = splat64(0u64 as u64);
													break 'b29;
												}
											}
											v175 = bsl_w(v133, v174, v149);
											v161 = v175;
											break 'b26;
										} else {
											v161 = v149;
											break 'b26;
										}
									}
									v162 = bsl_w(v120, v161, splat64(0u64 as u64));
									v137 = v162;
									break 'b20;
								} else {
									v137 = splat64(0u64 as u64);
									break 'b20;
								}
							}
							v138 = bsl_w(v96, v137, v112);
							v124 = v138;
							break 'b17;
						} else {
							v124 = v112;
							break 'b17;
						}
					}
					v125 = bsl_w(v81, v124, splat64(0u64 as u64));
					v100 = v125;
					break 'b11;
				} else {
					v100 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v101 = bsl_w(v61, v100, v73);
			v85 = v101;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	return add64(v85, cat_w((lo::<1, 2>(v51)), R([vdupq_n_u32(0); 1])));
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5aab574a8154650(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `kept_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5b4b70c3cc85ef5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v21: i64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v38: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v77: R<2>;
	let mut v63: bool;
	let mut v123: R<1>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v78: R<1>;
	let mut v80: u64;
	let mut v81: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v94: u32;
	let mut v114: R<1>;
	let mut v121: R<1>;
	v2 = k;
	v21 = 0i64;
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 352);
	v25 = fla((cx.fp as u64).wrapping_add(19456), 352);
	i84f43b044f1c257b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v23 as u32), a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(61440), 352);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(61440), &v2, 352);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19456), &v2, 352);
	v30 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v24);
	(v32, v33, v34, v35) = (v2, v30, splat(0u32 as u32), splat64(v21 as u64));
	'l1: loop {
		'b6: {
			v36 = any(&v32);
			if v36 {
				v41 = cne_r(v33, splat(4294967295u32 as u32));
				v42 = and_r(v32, v41);
				v43 = any(&v42);
				if v43 {
					'b11: {
						v46 = i0dc3945de16b939c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a0, a1, v33);
						v48 = ceq_r(v46, R([vdupq_n_u32(0); 1]));
						v49 = and_r(v42, v48);
						v50 = bic_r(v42, v49);
						v51 = any(&v50);
						if v51 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v51 {
											if ((0u32 < a3)) {
												(v65, v66) = (0u32, v35);
												'l22: loop {
													v67 = add_r(a7, v34);
													v68 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v23, v33);
													v69 = fla((cx.fp as u64).wrapping_add(38656), 80);
													id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v68);
													v71 = fla((cx.fp as u64).wrapping_add(50688), 80);
													cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v50, 80);
													v73 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, v69, v33, splat(v65 as u32));
													v74 = bsl_w(v50, v73, v66);
													ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a6, v67, v65, v74);
													if v51 {
														v94 = v65.wrapping_add(1u32);
														if v51 {
															if ((v94 < a3)) {
																(v65, v66) = (v94, v74);
																continue 'l22;
															} else {
																v77 = v74;
																break 'b19;
															}
														} else {
															v77 = v74;
															break 'b19;
														}
													} else {
														v77 = v74;
														break 'b19;
													}
												}
											} else {
												v77 = v35;
												break 'b19;
											}
										} else {
											v77 = v35;
											break 'b19;
										}
									}
									v78 = add_r(a7, v34);
									v80 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v81 = mul_r(splat(4u32 as u32), v78);
									{ let i = words1(v81); stj_u32(v50, a5, |j| ((0u64.wrapping_add((v80 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i7aa1bc3a83c77c07(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v50, a6, v78, a5);
									v62 = v77;
									break 'b14;
								} else {
									v62 = v35;
									break 'b14;
								}
							}
							'b23: {
								v63 = (a8 != 0u64);
								if v63 {
									v104 = bsl_r(v50, ceq_r(a5, splat(a10 as u32)), splat(if v63 { u32::MAX } else { 0 }));
									v107 = v104;
									break 'b23;
								} else {
									v107 = splat(if v63 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v108 = v107;
								v109 = and_r(v50, v108);
								v110 = any(&v109);
								if v110 {
									v114 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v34)));
									{ let i = words1(v114); stj_u64(v109, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v121 = bsl_r(v50, add_r(v34, splat(1u32 as u32)), v34);
							(v57, v58) = (v121, v62);
							break 'b11;
						} else {
							(v57, v58) = (v34, v35);
							break 'b11;
						}
					}
					if v43 {
						v123 = ib97ccaad22831570(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, v24);
						(v32, v33, v34, v35) = (v42, v123, v57, v58);
						continue 'l1;
					} else {
						v38 = v57;
						break 'b6;
					}
				} else {
					v38 = v34;
					break 'b6;
				}
			} else {
				v38 = v34;
				break 'b6;
			}
		}
		return v38;
	}
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6446cdefd6ab0cd(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if0263af6bd957e50(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_head_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic64fc1846c292035(cx: Cx) {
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
	ifba9e240b702d143(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic655bf1244e83bfc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v16 = 0u32;
		v18 = R([vdupq_n_u32(0); 1]);
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i2cb5febb498896ed(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v16 as u32), v18, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = i438364bb51787c24(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v18, splat(v16 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c815547a9f4234(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v16: R<1>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: R<1>;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: R<2>;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: R<2>;
	v16 = k;
	v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
	v38 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = ic80b774fabd37642(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = add_r(v77, splat(v86 as u32));
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v37 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v37 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v37 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v92 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, v77, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, v87, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v76 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v89 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v91 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v16, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v38 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v50 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v54 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v58 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v150 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v134 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v60 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v135 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v145 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v147 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v16, splat(v149 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v16, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v16, splat64(v38 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	}
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6d621e58bf38cf0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v24 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v24 as u32), a3), splat(0u32 as u32))));
		v31 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v31, a4);
		v34 = add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ceq_r(v35, splat(6u32 as u32));
		v40 = ceq_r(orr_r(v36, ceq_r(v35, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
		v41 = and_r(v2, v40);
		v42 = bic_r(v2, v41);
		v43 = any(&v42);
		if v43 {
			v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v32), 1);
			v47 = ceq_r(v45, splat(8u32 as u32));
			v48 = and_r(v42, v47);
			v49 = bsl_r(v48, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v50 = orr_r(v41, v48);
			v51 = bic_r(v42, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v51, a0, v31);
					v59 = ceq_r(v57, splat(0u32 as u32));
					v60 = and_r(v51, v59);
					v61 = bic_r(v51, v59);
					v62 = any(&v60);
					if v62 {
						v66 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v68 = add_r(splat(v66 as u32), mul_r(splat(4u32 as u32), v31));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v68), 1);
						v72 = add_r(v71, splat(44u32 as u32));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v72), 1);
						v78 = v75;
						break 'b8;
					} else {
						v78 = splat(v12 as u32);
						break 'b8;
					}
				}
				'b13: {
					v79 = any(&v61);
					if v79 {
						'b14: {
							v81 = add_r(v32, splat(4u32 as u32));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v81), 1);
							v85 = i8d21605318a47632(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, v84);
							v86 = bsl_r(v61, v85, splat(4294967295u32 as u32));
							v87 = ceq_r(v86, splat(4294967295u32 as u32));
							v88 = v87;
							v89 = bic_r(v61, v88);
							v90 = any(&v89);
							if v90 {
								v103 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
								v106 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v89, v103), 1);
								v108 = bsl_r(v89, ceq_r(v106, splat(4294967295u32 as u32)), v87);
								v111 = v108;
								break 'b14;
							} else {
								v111 = v87;
								break 'b14;
							}
						}
						v112 = v111;
						v113 = and_r(v61, v112);
						v114 = bsl_r(v113, splat(4294967293u32 as u32), v49);
						v115 = orr_r(v50, v113);
						v116 = bic_r(v61, v115);
						v117 = any(&v116);
						if v117 {
							v122 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
							v125 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v122), 1);
							v126 = bsl_r(v116, v125, v78);
							(v93, v94, v95, v96) = (v115, v126, v114, v86);
							break 'b13;
						} else {
							(v93, v94, v95, v96) = (v115, v78, v114, v86);
							break 'b13;
						}
					} else {
						(v93, v94, v95, v96) = (v50, v78, v49, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v97 = bic_r(v51, v93);
				v98 = any(&v97);
				if v98 {
					v129 = ceq_r(v94, splat(4294967295u32 as u32));
					v130 = v129;
					v131 = bic_r(v97, v130);
					v135 = orr_r(v129, cne_r(R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v136 = and_r(v97, v135);
					v137 = bsl_r(v136, splat(4294967295u32 as u32), v95);
					v138 = orr_r(v93, v136);
					v139 = bic_r(v97, v138);
					v140 = any(&v139);
					if v140 {
						'b23: {
							v143 = cne_r(v96, splat(4294967295u32 as u32));
							v144 = v143;
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								v149 = add_r(v32, splat(12u32 as u32));
								v152 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v145, v149), 1);
								v155 = bsl_r(v145, cne_r(and_r(v152, splat(16777216u32 as u32)), splat(0u32 as u32)), v143);
								v158 = v155;
								break 'b23;
							} else {
								v158 = v143;
								break 'b23;
							}
						}
						'b28: {
							v159 = v158;
							v160 = and_r(v139, v159);
							v161 = any(&v160);
							if v161 {
								'b29: {
									v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(7u32 as u32))));
									v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v160, v166), 1);
									v171 = ceq_r(v169, splat(4294967295u32 as u32));
									v172 = bic_r(v160, v171);
									v173 = any(&v172);
									if v173 {
										v184 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32))));
										v187 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v172, v184), 1);
										v188 = bsl_r(v172, v187, splat(4294967295u32 as u32));
										v191 = v188;
										break 'b29;
									} else {
										v191 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v192 = ceq_r(v191, splat(4294967295u32 as u32));
								v193 = v192;
								v194 = bic_r(v160, v193);
								v198 = orr_r(v192, cne_r(R(core::array::from_fn(|r| vshlq_u32(v191.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v199 = and_r(v160, v198);
								v200 = bsl_r(v199, splat(4294967292u32 as u32), v137);
								v201 = orr_r(v138, v199);
								(v176, v177) = (v201, v200);
								break 'b28;
							} else {
								(v176, v177) = (v138, v137);
								break 'b28;
							}
						}
						v178 = bic_r(v139, v176);
						v179 = any(&v178);
						if v179 {
							v204 = bsl_r(v178, and_r(v94, splat(7)), v177);
							v55 = v204;
							break 'b5;
						} else {
							v55 = v177;
							break 'b5;
						}
					} else {
						v55 = v137;
						break 'b5;
					}
				} else {
					v55 = v95;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

