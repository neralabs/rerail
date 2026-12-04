//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5128b45b88150ba7(cx: Cx) {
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
	i9447c239b69e5cbf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51355a7becee6073(cx: Cx, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: u32;
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 1]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 16]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51467cab82ad1503(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5171ea81ac65fa0b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v39: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v68: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			(v34, v35, v36, v37, v38) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), v5);
			'l3: loop {
				'b9: {
					v39 = any(&v34);
					if v39 {
						v47 = cle_r(v35, v28);
						v48 = and_r(v34, v47);
						v49 = any(&v48);
						if v49 {
							v52 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v48, a0, a1, v35);
							v56 = lda_u32(add64(a0, cat_w(add_r(v52, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v48);
							v57 = bsl_r(v48, v56, v36);
							v59 = ceq_r(v57, a2);
							v60 = and_r(v48, v59);
							v61 = bsl_r(v60, v52, v37);
							v62 = orr_r(v38, v60);
							v63 = bic_r(v48, v62);
							v64 = any(&v63);
							if v64 {
								v68 = bsl_r(v63, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36, v37, v38) = (v63, v68, v57, v61, v62);
								continue 'l3;
							} else {
								(v41, v42) = (v62, v61);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = bsl_r(v43, splat(4294967295u32 as u32), v42);
				v32 = v44;
				break 'b4;
			}
		} else {
			v30 = i38d5a6a6563e2010(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51882daf09f7f771(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v12 as u32));
	v14 = (((a2 as u64)) as *const u64).read_unaligned();
	v16 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, splat(((v14 as u32)) as u32));
	v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v19 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v18 as u32));
	v21 = lda_u64(add64(v16, splat64(328u64 as u64)), v4);
	v22 = lo::<1, 2>(v21);
	(v24, v25, v26) = (v4, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v37 = clt_r(v25, v22);
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v46 = lda_u32(add64(v13, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 1]))), v38);
					v48 = bsl_r(v38, add_r(v26, v46), v26);
					if v39 {
						v52 = bsl_r(v38, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v38, v52, v48);
						continue 'l1;
					} else {
						v29 = v48;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		sta_u32(add64(v13, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v22)), R([vdupq_n_u32(0); 1]))), v4, v29);
		return v22;
	}
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51bb240535e77173(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i91d9f29e655dc068(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51d8653eda2a1eff(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v26 = and_r(v23, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51e529b1a9ca5fdd(cx: Cx) {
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
	i0a420d89e505273e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51ecb18470cc1c82(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if1b18e1ffe2ccbaa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i521c56864b51c32c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v130 = lda_u32(add64(v84, splat64(20u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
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
		i62cdfca60a117281(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52353dca83fb9866(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v165: u64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v258: bool;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: bool;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v267: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v321: bool;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v281: R<1>;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u32;
	let mut v295: u32;
	let mut v296: bool;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v330: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v380: bool;
	let mut v306: R<1>;
	let mut v350: u64;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v354: bool;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v389: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v423: bool;
	let mut v315: R<1>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v445: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v375: R<1>;
	let mut v411: R<1>;
	let mut v458: u64;
	let mut v459: u32;
	let mut v460: u32;
	let mut v461: u32;
	let mut v462: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v484: bool;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v634: bool;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v607: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v658: R<1>;
	let mut v662: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v670: R<1>;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v673: R<2>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v701: u64;
	let mut v702: u32;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: bool;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v1108: u64;
	let mut v1110: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: bool;
	let mut v573: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v584: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v733: bool;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v1118: u64;
	let mut v590: u64;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: u32;
	let mut v594: u32;
	let mut v595: bool;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v603: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v1066: R<1>;
	let mut v600: R<1>;
	let mut v741: R<1>;
	let mut v746: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v781: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v793: R<2>;
	let mut v794: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v811: bool;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v813: R<1>;
	let mut v1062: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v855: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v824: R<1>;
	let mut v827: R<2>;
	let mut v828: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v866: R<1>;
	let mut v870: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v902: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v903: bool;
	let mut v982: bool;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: bool;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v922: R<1>;
	let mut v995: R<1>;
	let mut v999: R<1>;
	let mut v1003: R<1>;
	let mut v1007: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: bool;
	let mut v928: u64;
	let mut v929: u32;
	let mut v930: u32;
	let mut v931: u32;
	let mut v932: u32;
	let mut v933: bool;
	let mut v934: R<1>;
	let mut v937: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v1026: R<1>;
	let mut v1027: u64;
	let mut v1028: u32;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1031: u32;
	let mut v1032: bool;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1055: R<2>;
	let mut v1056: R<1>;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v949: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1040: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: bool;
	let mut v950: bool;
	let mut v1050: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: bool;
	let mut v958: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v970: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(16u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			'b13: {
				v152 = fla(cx.fp as u64 + 19968, 208);
				v153 = fla(cx.fp as u64 + 26624, 208);
				v155 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
				v156 = bic_r(v140, v155);
				v157 = any(&v156);
				if v157 {
					ibe391e235b19dddc(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
					v161 = fla(cx.fp as u64 + 59904, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v140, 208);
					break 'b13;
				} else {
					ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, v110);
					v165 = (cx.fp as u64 + 59904);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v165 as u64); 16], &v140, 208);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v140, 208);
			v170 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, v93, splat(v170 as u32));
			v172 = idc6922bba461c0e0(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v140, splat64(v93 as u64), splat64(v110 as u64));
			v174 = lda_u32(add64(v171, splat64(484u64 as u64)), v140);
			v176 = lda_u32(add64(v171, splat64(480u64 as u64)), v140);
			v178 = lda_u32(add64(v171, splat64(488u64 as u64)), v140);
			v179 = add64(v171, splat64(504u64 as u64));
			v180 = lda_u32(v179, v140);
			(v182, v183, v184) = (v140, splat(0u32 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v185 = any(&v182);
					if v185 {
						v188 = clt_r(v183, v172);
						v189 = and_r(v182, v188);
						v190 = any(&v189);
						if v190 {
							'b26: {
								v194 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v183));
								v197 = lda_u32(add64(v171, cat_w(v194, R([vdupq_n_u32(0); 1]))), v189);
								v201 = lda_u32(add64(v171, cat_w(add_r(v194, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v189);
								v205 = lda_u32(add64(v171, cat_w(add_r(v194, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v189);
								v206 = ceq_r(v205, splat(0u32 as u32));
								v209 = and_r(v206, cgt_r(v201, splat(0u32 as u32)));
								v210 = and_r(v189, v209);
								v211 = any(&v210);
								if v211 {
									'b30: {
										v218 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v197)), R([vdupq_n_u32(0); 1]))), v210);
										v222 = lda_u32(add64(v171, cat_w(add_r(v218, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v210);
										v223 = cne_r(v222, splat(0u32 as u32));
										v224 = v223;
										v225 = and_r(v210, v224);
										v226 = any(&v225);
										if v226 {
											v242 = (l64(v171)[first(&v225)] as u64);
											v243 = (words1(v218)[first(&v225)] as u32);
											v244 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v225, v242, v243);
											v245 = bsl_r(v225, splat(if v244 { u32::MAX } else { 0 }), v223);
											v248 = v245;
											break 'b30;
										} else {
											v248 = v223;
											break 'b30;
										}
									}
									v249 = bsl_r(v210, v248, splat(if false { u32::MAX } else { 0 }));
									v229 = v249;
									break 'b26;
								} else {
									v229 = splat(if false { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							v232 = add64(v171, cat_w(add_r(v194, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v233 = v229;
							v234 = and_r(v189, v233);
							v235 = bic_r(v189, v233);
							v237 = bsl_r(v235, splat(0u32 as u32), bsl_r(v234, splat(1u32 as u32), v184));
							sta_u32(v232, v189, v237);
							v239 = bic_r(v189, v139);
							v240 = any(&v239);
							if v240 {
								v252 = bsl_r(v239, add_r(v183, splat(1u32 as u32)), v183);
								(v182, v183, v184) = (v239, v252, v237);
								continue 'l14;
							} else {
								(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
								break 'b19;
							}
						} else {
							(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
							break 'b19;
						}
					} else {
						(v255, v256, v257) = (v140, splat(0u32 as u32), splat(v58 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b29: {
						v258 = any(&v255);
						if v258 {
							v261 = clt_r(v256, v172);
							v262 = and_r(v255, v261);
							v263 = any(&v262);
							if v263 {
								'b37: {
									v267 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v256));
									v270 = add64(v171, cat_w(add_r(v267, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
									v271 = lda_u32(v270, v262);
									v273 = cne_r(and_r(v271, splat(1u32 as u32)), splat(0u32 as u32));
									v274 = v273;
									v275 = and_r(v262, v274);
									v276 = any(&v275);
									if v276 {
										v281 = lda_u32(add64(v171, cat_w(v267, R([vdupq_n_u32(0); 1]))), v275);
										v286 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v281)), R([vdupq_n_u32(0); 1]))), v275);
										v290 = lda_u32(add64(v171, cat_w(add_r(v286, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v275);
										v291 = bsl_r(v275, v290, v257);
										v292 = (l64(v171)[first(&v275)] as u64);
										v293 = (words1(v172)[first(&v275)] as u32);
										v294 = (words1(v178)[first(&v275)] as u32);
										v295 = (words1(v291)[first(&v275)] as u32);
										v296 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v275, v292, v293, v294, v295, v295);
										v297 = bsl_r(v275, splat(if v296 { u32::MAX } else { 0 }), v273);
										(v300, v301) = (v297, v291);
										break 'b37;
									} else {
										(v300, v301) = (v273, v257);
										break 'b37;
									}
								}
								'b47: {
									v302 = v300;
									v303 = and_r(v262, v302);
									v304 = any(&v303);
									if v304 {
										v306 = lda_u32(v270, v303);
										sta_u32(v270, v303, orr_r(v306, splat(2u32 as u32)));
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v311 = bic_r(v262, v139);
								v312 = any(&v311);
								if v312 {
									v315 = bsl_r(v311, add_r(v256, splat(1u32 as u32)), v256);
									(v255, v256, v257) = (v311, v315, v301);
									continue 'l19;
								} else {
									(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b29;
								}
							} else {
								(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b29;
							}
						} else {
							(v318, v319, v320) = (v140, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b29;
						}
					}
					'l29: loop {
						'b40: {
							v321 = any(&v318);
							if v321 {
								v324 = clt_r(v319, v172);
								v325 = and_r(v318, v324);
								v326 = any(&v325);
								if v326 {
									'b48: {
										v330 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v319));
										v334 = lda_u32(add64(v171, cat_w(add_r(v330, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v325);
										v335 = ceq_r(v334, splat(0u32 as u32));
										v336 = v335;
										v337 = and_r(v325, v336);
										v341 = lda_u32(add64(v171, cat_w(add_r(v330, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v337);
										v344 = bsl_r(v325, and_r(v335, cgt_r(v341, splat(0u32 as u32))), v320);
										v345 = v344;
										v346 = and_r(v325, v345);
										v347 = any(&v346);
										if v347 {
											v350 = (l64(v171)[first(&v346)] as u64);
											v351 = (words1(v172)[first(&v346)] as u32);
											v352 = (words1(v178)[first(&v346)] as u32);
											v353 = (words1(v319)[first(&v346)] as u32);
											v354 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v346, v350, v351, v352, v353);
											v355 = bsl_r(v346, splat(if v354 { u32::MAX } else { 0 }), v344);
											v358 = v355;
											break 'b48;
										} else {
											v358 = v344;
											break 'b48;
										}
									}
									'b60: {
										v359 = v358;
										v360 = and_r(v325, v359);
										v361 = any(&v360);
										if v361 {
											v365 = add64(v171, cat_w(add_r(v330, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
											v366 = lda_u32(v365, v360);
											sta_u32(v365, v360, orr_r(v366, splat(8u32 as u32)));
											break 'b60;
										} else {
											break 'b60;
										}
									}
									v371 = bic_r(v325, v139);
									v372 = any(&v371);
									if v372 {
										v375 = bsl_r(v371, add_r(v319, splat(1u32 as u32)), v319);
										(v318, v319, v320) = (v371, v375, v344);
										continue 'l29;
									} else {
										(v378, v379) = (v140, splat(0u32 as u32));
										break 'b40;
									}
								} else {
									(v378, v379) = (v140, splat(0u32 as u32));
									break 'b40;
								}
							} else {
								(v378, v379) = (v140, splat(0u32 as u32));
								break 'b40;
							}
						}
						'l40: loop {
							'b51: {
								v380 = any(&v378);
								if v380 {
									v383 = clt_r(v379, v172);
									v384 = and_r(v378, v383);
									v385 = any(&v384);
									if v385 {
										'b61: {
											v389 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v379));
											v393 = lda_u32(add64(v171, cat_w(add_r(v389, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v384);
											v396 = cne_r(and_r(v393, splat(8u32 as u32)), splat(0u32 as u32));
											v397 = and_r(v384, v396);
											v398 = any(&v397);
											if v398 {
												sta_u32(add64(v171, cat_w(add_r(v389, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v397, splat(9u32 as u32));
												break 'b61;
											} else {
												break 'b61;
											}
										}
										v407 = bic_r(v384, v139);
										v408 = any(&v407);
										if v408 {
											v411 = bsl_r(v407, add_r(v379, splat(1u32 as u32)), v379);
											(v378, v379) = (v407, v411);
											continue 'l40;
										} else {
											(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b51;
										}
									} else {
										(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b51;
									}
								} else {
									(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v140, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									break 'b51;
								}
							}
							'l51: loop {
								'b64: {
									v423 = any(&v414);
									if v423 {
										v432 = clt_r(v415, v172);
										v433 = and_r(v414, v432);
										v434 = any(&v433);
										if v434 {
											'b74: {
												v438 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v415));
												v441 = lda_u32(add64(v171, cat_w(v438, R([vdupq_n_u32(0); 1]))), v433);
												v445 = lda_u32(add64(v171, cat_w(add_r(v438, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v433);
												v449 = lda_u32(add64(v171, cat_w(add_r(v438, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v433);
												v451 = cne_r(v449, splat(0u32 as u32));
												v452 = and_r(v433, v451);
												v453 = bic_r(v433, v452);
												v454 = bic_r(v453, v139);
												v455 = any(&v454);
												if v455 {
													v458 = (l64(v171)[first(&v454)] as u64);
													v459 = (words1(v172)[first(&v454)] as u32);
													v460 = (words1(v178)[first(&v454)] as u32);
													v461 = (words1(v415)[first(&v454)] as u32);
													v462 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v454, v458, v459, v460, v461);
													(v475, v476, v477, v478, v479, v480, v481, v482, v483) = (v454, splat(0u32 as u32), v416, v417, v418, v419, v420, v421, v422);
													'l73: loop {
														v484 = any(&v475);
														if v484 {
															v487 = clt_r(v476, v445);
															v488 = and_r(v475, v487);
															v489 = any(&v488);
															if v489 {
																'b93: {
																	v497 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), add_r(v441, v476))), R([vdupq_n_u32(0); 1]))), v488);
																	v501 = lda_u32(add64(v171, cat_w(add_r(v497, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v488);
																	v503 = ceq_r(v501, splat(0u32 as u32));
																	v504 = and_r(v488, v503);
																	v505 = bsl_r(v504, splat(0u32 as u32), v477);
																	v506 = bic_r(v488, v504);
																	v508 = ceq_r(v501, splat(2u32 as u32));
																	v509 = and_r(v506, v508);
																	v510 = bsl_r(v509, splat(3u32 as u32), v505);
																	v511 = orr_r(v504, v509);
																	v512 = bic_r(v506, v511);
																	v516 = lda_u32(add64(v171, cat_w(add_r(v497, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v512);
																	v518 = ceq_r(v516, splat(4294967295u32 as u32));
																	v519 = and_r(v512, v518);
																	v520 = bic_r(v512, v518);
																	v522 = bsl_r(v520, splat(2u32 as u32), bsl_r(v519, splat(1u32 as u32), v478));
																	v523 = bsl_r(v512, v522, v510);
																	if v462 {
																		v527 = bsl_r(v488, ceq_r(v523, splat(3u32 as u32)), splat(if v462 { u32::MAX } else { 0 }));
																		v530 = v527;
																		break 'b93;
																	} else {
																		v530 = splat(if v462 { u32::MAX } else { 0 });
																		break 'b93;
																	}
																}
																'b104: {
																	v531 = v530;
																	v532 = and_r(v488, v531);
																	v533 = bic_r(v488, v532);
																	v534 = bic_r(v533, v139);
																	v535 = any(&v534);
																	if v535 {
																		'b111: {
																			v538 = ceq_r(v523, splat(0u32 as u32));
																			v539 = and_r(v534, v538);
																			v540 = bic_r(v534, v538);
																			v542 = bsl_r(v539, add_r(v479, splat(1u32 as u32)), v479);
																			v544 = ceq_r(v523, splat(1u32 as u32));
																			v545 = and_r(v540, v544);
																			v546 = bic_r(v540, v544);
																			v548 = bsl_r(v545, add_r(v480, splat(1u32 as u32)), v480);
																			v549 = ceq_r(v523, splat(2u32 as u32));
																			v550 = v549;
																			v551 = and_r(v546, v550);
																			v552 = bic_r(v546, v550);
																			v554 = bsl_r(v551, add_r(v481, splat(1u32 as u32)), v481);
																			v556 = bsl_r(v552, add_r(v482, splat(1u32 as u32)), v482);
																			v557 = and_r(v534, v550);
																			v558 = any(&v557);
																			if v558 {
																				'b118: {
																					v573 = lda_u32(add64(v171, cat_w(add_r(add_r(v497, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v557);
																					v577 = lda_u32(add64(v171, cat_w(add_r(v497, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v557);
																					v578 = ceq_r(v573, v577);
																					v579 = v578;
																					v580 = bic_r(v557, v579);
																					v581 = any(&v580);
																					if v581 {
																						v590 = (l64(v171)[first(&v580)] as u64);
																						v591 = (words1(v172)[first(&v580)] as u32);
																						v592 = (words1(v178)[first(&v580)] as u32);
																						v593 = (words1(v573)[first(&v580)] as u32);
																						v594 = (words1(v577)[first(&v580)] as u32);
																						v595 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v580, v590, v591, v592, v593, v594);
																						v596 = bsl_r(v580, splat(if v595 { u32::MAX } else { 0 }), v578);
																						v599 = v596;
																						break 'b118;
																					} else {
																						v599 = v578;
																						break 'b118;
																					}
																				}
																				v600 = bsl_r(v557, v599, v549);
																				v584 = v600;
																				break 'b111;
																			} else {
																				v584 = v549;
																				break 'b111;
																			}
																		}
																		v585 = v584;
																		v586 = and_r(v534, v585);
																		v588 = bsl_r(v586, add_r(v483, splat(1u32 as u32)), v483);
																		(v561, v562, v563, v564, v565) = (v542, v548, v554, v556, v588);
																		break 'b104;
																	} else {
																		(v561, v562, v563, v564, v565) = (v479, v480, v481, v482, v483);
																		break 'b104;
																	}
																}
																v566 = bic_r(v488, v139);
																v567 = any(&v566);
																if v567 {
																	v603 = bsl_r(v566, add_r(v476, splat(1u32 as u32)), v476);
																	(v475, v476, v477, v478, v479, v480, v481, v482, v483) = (v566, v603, v523, v522, v561, v562, v563, v564, v565);
																	continue 'l73;
																} else {
																	(v465, v466, v467, v468, v469, v470, v471) = (v523, v522, v561, v562, v563, v564, v565);
																	break 'b74;
																}
															} else {
																(v465, v466, v467, v468, v469, v470, v471) = (v477, v478, v479, v480, v481, v482, v483);
																break 'b74;
															}
														} else {
															(v465, v466, v467, v468, v469, v470, v471) = (v477, v478, v479, v480, v481, v482, v483);
															break 'b74;
														}
													}
												} else {
													(v465, v466, v467, v468, v469, v470, v471) = (v416, v417, v418, v419, v420, v421, v422);
													break 'b74;
												}
											}
											v472 = bic_r(v433, v139);
											v473 = any(&v472);
											if v473 {
												v607 = bsl_r(v472, add_r(v415, splat(1u32 as u32)), v415);
												(v414, v415, v416, v417, v418, v419, v420, v421, v422) = (v472, v607, v465, v466, v467, v468, v469, v470, v471);
												continue 'l51;
											} else {
												(v425, v426, v427, v428, v429) = (v467, v468, v469, v471, v470);
												break 'b64;
											}
										} else {
											(v425, v426, v427, v428, v429) = (v418, v419, v420, v422, v421);
											break 'b64;
										}
									} else {
										(v425, v426, v427, v428, v429) = (v418, v419, v420, v422, v421);
										break 'b64;
									}
								}
								if v141 {
									v611 = add_r(v180, mul_r(splat(4u32 as u32), v425));
									v613 = add_r(v611, mul_r(splat(4u32 as u32), v426));
									v615 = add_r(v613, mul_r(splat(4u32 as u32), v427));
									(v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v140, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v428, splat(0u32 as u32), splat(0u32 as u32));
									'l75: loop {
										'b86: {
											v634 = any(&v618);
											if v634 {
												v645 = clt_r(v619, v172);
												v646 = and_r(v618, v645);
												v647 = any(&v646);
												if v647 {
													'b94: {
														v651 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v619));
														v654 = lda_u32(add64(v171, cat_w(v651, R([vdupq_n_u32(0); 1]))), v646);
														v658 = lda_u32(add64(v171, cat_w(add_r(v651, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v646);
														v662 = lda_u32(add64(v171, cat_w(add_r(v651, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v646);
														v664 = cne_r(v662, splat(0u32 as u32));
														v665 = and_r(v646, v664);
														v666 = any(&v665);
														if v666 {
															v670 = bsl_r(v665, add_r(v620, splat(1u32 as u32)), v620);
															v671 = fla(cx.fp as u64 + 20144, 208);
															v672 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v673 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v665, v93, v672, v619, splat(0u32 as u32));
															v674 = lo::<1, 2>(v673);
															v675 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
															v676 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v665, v93, v675, v619, splat(1u32 as u32));
															v677 = lo::<1, 2>(v676);
															v678 = ceq_r(v621, splat(0u32 as u32));
															v680 = orr_r(v678, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v674.0[r]), vreinterpretq_s32_u32(v622.0[r])))));
															v681 = ceq_r(v674, v622);
															v685 = orr_r(v680, and_r(v681, clt_r(v677, v623)));
															v686 = and_r(v665, v685);
															v687 = bsl_r(v686, v674, v622);
															v688 = bsl_r(v686, v677, v623);
															v689 = bsl_r(v686, v662, v621);
															(v692, v693, v694, v695, v696) = (v665, v670, v689, v687, v688);
															break 'b94;
														} else {
															(v692, v693, v694, v695, v696) = (v60, v620, v621, v622, v623);
															break 'b94;
														}
													}
													'b106: {
														v697 = bic_r(v646, v692);
														v698 = bic_r(v697, v139);
														v699 = any(&v698);
														if v699 {
															v701 = (l64(v171)[first(&v698)] as u64);
															v702 = (words1(v172)[first(&v698)] as u32);
															v703 = (words1(v178)[first(&v698)] as u32);
															v704 = (words1(v619)[first(&v698)] as u32);
															v705 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v698, v701, v702, v703, v704);
															(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v698, splat(0u32 as u32), v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
															'l105: loop {
																v733 = any(&v721);
																if v733 {
																	v736 = clt_r(v722, v658);
																	v737 = and_r(v721, v736);
																	v738 = any(&v737);
																	if v738 {
																		'b123: {
																			v741 = add_r(v654, v722);
																			v746 = lda_u32(add64(v171, cat_w(add_r(v178, mul_r(splat(4u32 as u32), v741)), R([vdupq_n_u32(0); 1]))), v737);
																			v750 = lda_u32(add64(v171, cat_w(add_r(v746, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v737);
																			v751 = add_r(v746, splat(48u32 as u32));
																			v755 = lda_u32(add64(v171, cat_w(add_r(v746, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v737);
																			v757 = ceq_r(v755, splat(0u32 as u32));
																			v758 = and_r(v737, v757);
																			v759 = bsl_r(v758, splat(0u32 as u32), v723);
																			v760 = bic_r(v737, v758);
																			v762 = ceq_r(v755, splat(2u32 as u32));
																			v763 = and_r(v760, v762);
																			v764 = bsl_r(v763, splat(3u32 as u32), v759);
																			v765 = orr_r(v758, v763);
																			v766 = bic_r(v760, v765);
																			v770 = lda_u32(add64(v171, cat_w(add_r(v746, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v766);
																			v772 = ceq_r(v770, splat(4294967295u32 as u32));
																			v773 = and_r(v766, v772);
																			v774 = bic_r(v766, v772);
																			v776 = bsl_r(v774, splat(2u32 as u32), bsl_r(v773, splat(1u32 as u32), v724));
																			v777 = bsl_r(v766, v776, v764);
																			if v705 {
																				v781 = bsl_r(v737, ceq_r(v777, splat(3u32 as u32)), splat(if v705 { u32::MAX } else { 0 }));
																				v784 = v781;
																				break 'b123;
																			} else {
																				v784 = splat(if v705 { u32::MAX } else { 0 });
																				break 'b123;
																			}
																		}
																		'b127: {
																			v785 = v784;
																			v786 = and_r(v737, v785);
																			v787 = bic_r(v737, v786);
																			v788 = bic_r(v787, v139);
																			v789 = any(&v788);
																			if v789 {
																				v793 = add64(v171, cat_w(add_r(v746, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																				v794 = lda_u32(v793, v788);
																				(v808, v809, v810) = (v788, splat(0u32 as u32), splat(4294967295u32 as u32));
																				'l126: loop {
																					'b134: {
																						v811 = any(&v808);
																						if v811 {
																							v839 = clt_r(v809, splat(8u32 as u32));
																							v842 = and_r(v839, ceq_r(v810, splat(4294967295u32 as u32)));
																							v843 = and_r(v808, v842);
																							v844 = any(&v843);
																							if v844 {
																								v847 = cne_r(v794, splat(0u32 as u32));
																								v848 = v847;
																								v849 = and_r(v843, v848);
																								v855 = lda_u32(add64(v171, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v809))), R([vdupq_n_u32(0); 1]))), v849);
																								v858 = and_r(v847, ceq_r(v855, v794));
																								v859 = and_r(v843, v858);
																								v860 = bsl_r(v859, v809, v810);
																								v861 = bic_r(v843, v139);
																								v862 = any(&v861);
																								if v862 {
																									v866 = bsl_r(v861, add_r(v809, splat(1u32 as u32)), v809);
																									(v808, v809, v810) = (v861, v866, v860);
																									continue 'l126;
																								} else {
																									v813 = v860;
																									break 'b134;
																								}
																							} else {
																								v813 = v810;
																								break 'b134;
																							}
																						} else {
																							v813 = v810;
																							break 'b134;
																						}
																					}
																					'b139: {
																						sta_u32(add64(v171, cat_w(add_r(v746, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v788, v813);
																						v818 = ceq_r(v813, splat(4294967295u32 as u32));
																						v819 = ceq_r(v777, splat(0u32 as u32));
																						v821 = and_r(v818, v819);
																						v822 = and_r(v788, v821);
																						v824 = bsl_r(v822, add_r(v725, splat(1u32 as u32)), v725);
																						v827 = add64(v171, cat_w(add_r(v746, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
																						v828 = lda_u32(v827, v788);
																						v830 = cgt_r(v828, v726);
																						v831 = and_r(v788, v830);
																						v832 = lda_u32(v827, v831);
																						v833 = bsl_r(v831, v832, v726);
																						v834 = v819;
																						v835 = and_r(v788, v834);
																						v836 = bic_r(v788, v834);
																						v837 = any(&v835);
																						if v837 {
																							v870 = bsl_r(v835, add_r(v727, splat(1u32 as u32)), v727);
																							sta_u32(add64(v171, cat_w(add_r(v180, mul_r(splat(4u32 as u32), v727)), R([vdupq_n_u32(0); 1]))), v835, v741);
																							v878 = v870;
																							break 'b139;
																						} else {
																							v878 = v727;
																							break 'b139;
																						}
																					}
																					'b144: {
																						v879 = any(&v836);
																						if v879 {
																							'b145: {
																								v882 = ceq_r(v777, splat(1u32 as u32));
																								v883 = and_r(v836, v882);
																								v884 = bic_r(v836, v882);
																								v885 = any(&v883);
																								if v885 {
																									v894 = bsl_r(v883, add_r(v728, splat(1u32 as u32)), v728);
																									sta_u32(add64(v171, cat_w(add_r(v611, mul_r(splat(4u32 as u32), v728)), R([vdupq_n_u32(0); 1]))), v883, v741);
																									v902 = v894;
																									break 'b145;
																								} else {
																									v902 = v728;
																									break 'b145;
																								}
																							}
																							v903 = any(&v884);
																							if v903 {
																								'b158: {
																									v905 = ceq_r(v777, splat(2u32 as u32));
																									v906 = v905;
																									v907 = and_r(v884, v906);
																									v908 = any(&v907);
																									if v908 {
																										'b163: {
																											v914 = lda_u32(add64(v171, cat_w(add_r(v751, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v907);
																											v915 = lda_u32(v793, v907);
																											v916 = ceq_r(v914, v915);
																											v917 = v916;
																											v918 = bic_r(v907, v917);
																											v919 = any(&v918);
																											if v919 {
																												v928 = (l64(v171)[first(&v918)] as u64);
																												v929 = (words1(v172)[first(&v918)] as u32);
																												v930 = (words1(v178)[first(&v918)] as u32);
																												v931 = (words1(v914)[first(&v918)] as u32);
																												v932 = (words1(v915)[first(&v918)] as u32);
																												v933 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v918, v928, v929, v930, v931, v932);
																												v934 = bsl_r(v918, splat(if v933 { u32::MAX } else { 0 }), v916);
																												v937 = v934;
																												break 'b163;
																											} else {
																												v937 = v916;
																												break 'b163;
																											}
																										}
																										v938 = bsl_r(v907, v937, v905);
																										v922 = v938;
																										break 'b158;
																									} else {
																										v922 = v905;
																										break 'b158;
																									}
																								}
																								'b167: {
																									v923 = v922;
																									v924 = and_r(v884, v923);
																									v925 = bic_r(v884, v923);
																									v926 = any(&v924);
																									if v926 {
																										v941 = bsl_r(v924, add_r(v729, splat(1u32 as u32)), v729);
																										sta_u32(add64(v171, cat_w(add_r(v613, mul_r(splat(4u32 as u32), v729)), R([vdupq_n_u32(0); 1]))), v924, v741);
																										v949 = v941;
																										break 'b167;
																									} else {
																										v949 = v729;
																										break 'b167;
																									}
																								}
																								v950 = any(&v925);
																								if v950 {
																									'b174: {
																										v952 = and_r(v925, v906);
																										v953 = bic_r(v925, v906);
																										v954 = any(&v952);
																										if v954 {
																											v958 = bsl_r(v952, add_r(v730, splat(1u32 as u32)), v730);
																											sta_u32(add64(v171, cat_w(add_r(v613, mul_r(splat(4u32 as u32), v730)), R([vdupq_n_u32(0); 1]))), v952, v741);
																											v966 = v958;
																											break 'b174;
																										} else {
																											v966 = v730;
																											break 'b174;
																										}
																									}
																									v967 = any(&v953);
																									if v967 {
																										v970 = bsl_r(v953, add_r(v731, splat(1u32 as u32)), v731);
																										sta_u32(add64(v171, cat_w(add_r(v615, mul_r(splat(4u32 as u32), v731)), R([vdupq_n_u32(0); 1]))), v953, v741);
																										(v888, v889, v890, v891) = (v902, v949, v966, v970);
																										break 'b144;
																									} else {
																										(v888, v889, v890, v891) = (v902, v949, v966, v731);
																										break 'b144;
																									}
																								} else {
																									(v888, v889, v890, v891) = (v902, v949, v730, v731);
																									break 'b144;
																								}
																							} else {
																								(v888, v889, v890, v891) = (v902, v729, v730, v731);
																								break 'b144;
																							}
																						} else {
																							(v888, v889, v890, v891) = (v728, v729, v730, v731);
																							break 'b144;
																						}
																					}
																					(v978, v979, v980, v981) = (v788, splat(0u32 as u32), v751, v732);
																					'l146: loop {
																						'b155: {
																							v982 = any(&v978);
																							if v982 {
																								v988 = clt_r(v979, v750);
																								v989 = and_r(v978, v988);
																								v990 = any(&v989);
																								if v990 {
																									'b166: {
																										v995 = lda_u32(add64(v171, cat_w(v980, R([vdupq_n_u32(0); 1]))), v989);
																										v999 = lda_u32(add64(v171, cat_w(add_r(v980, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v989);
																										v1003 = lda_u32(add64(v171, cat_w(add_r(v980, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v989);
																										v1007 = lda_u32(add64(v171, cat_w(add_r(v980, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v989);
																										v1011 = lda_u32(add64(v171, cat_w(add_r(v980, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v989);
																										v1012 = cne_r(v995, splat(5u32 as u32));
																										v1014 = and_r(v1012, cne_r(v995, splat(7u32 as u32)));
																										v1017 = and_r(v1014, ceq_r(and_r(v1007, splat(255u32 as u32)), splat(255u32 as u32)));
																										v1019 = and_r(v1017, cne_r(v1011, splat(0u32 as u32)));
																										v1020 = v1019;
																										v1021 = and_r(v989, v1020);
																										v1022 = any(&v1021);
																										if v1022 {
																											v1026 = orr_r(v1003, R(core::array::from_fn(|r| vshlq_u32(v1011.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																											v1027 = (l64(v171)[first(&v1021)] as u64);
																											v1028 = (words1(v174)[first(&v1021)] as u32);
																											v1029 = (words1(v176)[first(&v1021)] as u32);
																											v1030 = (words1(v999)[first(&v1021)] as u32);
																											v1031 = (words1(v1026)[first(&v1021)] as u32);
																											v1032 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1021, v1027, v1028, v1029, v1030, v1031);
																											v1033 = bsl_r(v1021, splat(if v1032 { u32::MAX } else { 0 }), v1019);
																											v1036 = v1033;
																											break 'b166;
																										} else {
																											v1036 = v1019;
																											break 'b166;
																										}
																									}
																									v1037 = v1036;
																									v1038 = and_r(v989, v1037);
																									v1040 = bsl_r(v1038, add_r(v981, splat(1u32 as u32)), v981);
																									v1045 = bsl_r(v989, add_r(v980, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1003)))), v980);
																									v1046 = bic_r(v989, v139);
																									v1047 = any(&v1046);
																									if v1047 {
																										v1050 = bsl_r(v1046, add_r(v979, splat(1u32 as u32)), v979);
																										(v978, v979, v980, v981) = (v1046, v1050, v1045, v1040);
																										continue 'l146;
																									} else {
																										(v984, v985) = (v1045, v1040);
																										break 'b155;
																									}
																								} else {
																									(v984, v985) = (v980, v981);
																									break 'b155;
																								}
																							} else {
																								(v984, v985) = (v980, v981);
																								break 'b155;
																							}
																						}
																						if v705 {
																							v1055 = add64(v171, cat_w(add_r(v984, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
																							v1056 = lda_u32(v1055, v788);
																							sta_u32(v1055, v788, orr_r(v1056, splat(16777216u32 as u32)));
																							(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v985);
																							break 'b127;
																						} else {
																							(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v985);
																							break 'b127;
																						}
																					}
																				}
																			} else {
																				(v797, v798, v799, v800, v801, v802, v803, v804) = (v725, v726, v727, v728, v729, v730, v731, v732);
																				break 'b127;
																			}
																		}
																		v805 = bic_r(v737, v139);
																		v806 = any(&v805);
																		if v806 {
																			v1062 = bsl_r(v805, add_r(v722, splat(1u32 as u32)), v722);
																			(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v805, v1062, v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																			continue 'l105;
																		} else {
																			(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																			break 'b106;
																		}
																	} else {
																		(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																		break 'b106;
																	}
																} else {
																	(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																	break 'b106;
																}
															}
														} else {
															(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
															break 'b106;
														}
													}
													v718 = bic_r(v646, v139);
													v719 = any(&v718);
													if v719 {
														v1066 = bsl_r(v718, add_r(v619, splat(1u32 as u32)), v619);
														(v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v718, v1066, v693, v694, v695, v696, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717);
														continue 'l75;
													} else {
														(v636, v637, v638, v639, v640, v641, v642) = (v717, v693, v711, v710, v694, v695, v696);
														break 'b86;
													}
												} else {
													(v636, v637, v638, v639, v640, v641, v642) = (v633, v620, v627, v626, v621, v622, v623);
													break 'b86;
												}
											} else {
												(v636, v637, v638, v639, v640, v641, v642) = (v633, v620, v627, v626, v621, v622, v623);
												break 'b86;
											}
										}
										if v141 {
											'b101: {
												sta_u32(add64(v171, splat64(476u64 as u64)), v140, v636);
												sta_u32(add64(v171, splat64(460u64 as u64)), v140, v637);
												sta_u32(add64(v171, splat64(496u64 as u64)), v140, v638);
												sta_u32(add64(v171, splat64(500u64 as u64)), v140, v425);
												sta_u32(v179, v140, v180);
												sta_u32(add64(v171, splat64(512u64 as u64)), v140, v426);
												sta_u32(add64(v171, splat64(516u64 as u64)), v140, v611);
												sta_u32(add64(v171, splat64(520u64 as u64)), v140, v427);
												sta_u32(add64(v171, splat64(524u64 as u64)), v140, v613);
												sta_u32(add64(v171, splat64(528u64 as u64)), v140, v429);
												sta_u32(add64(v171, splat64(532u64 as u64)), v140, v615);
												sta_u32(add64(v171, splat64(508u64 as u64)), v140, v639);
												sta_u32(add64(v171, splat64(536u64 as u64)), v140, v428);
												v1095 = cne_r(v640, splat(0u32 as u32));
												v1096 = and_r(v140, v1095);
												v1097 = any(&v1096);
												if v1097 {
													sta_u32(add64(v171, splat64(464u64 as u64)), v1096, v640);
													sta_u32(add64(v171, splat64(468u64 as u64)), v1096, v641);
													sta_u32(add64(v171, splat64(472u64 as u64)), v1096, v642);
													break 'b101;
												} else {
													break 'b101;
												}
											}
											v1108 = v118.wrapping_add(408u64);
											v1110 = lda_u32(add64(v171, splat64(492u64 as u64)), v140);
											(((v1108 as u64)) as *mut u32).write_unaligned((words1(sub_r(v1110, splat(320u32 as u32)))[last(&v140)] as u32));
											v1114 = cne_r(v637, splat(0u32 as u32));
											v1115 = and_r(v140, v1114);
											v1116 = any(&v1115);
											if v1116 {
												v1118 = v118.wrapping_add(360u64);
												(((v1118 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v640))[last(&v1115)] as u32));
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
						}
					}
				}
			}
		} else {
			return ;
		}
	}
}

/// `own_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524659bae22e4d4d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v34: R<1>;
	let mut v31: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v39: i64;
	let mut v41: i32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v58: bool;
	let mut v85: u16;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v94: bool;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v167: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v156: u64;
	let mut v160: u16;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v81: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v118: bool;
	let mut v173: u32;
	let mut v185: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v214: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	'b3: {
		v8 = k;
		v15 = 0u32;
		v16 = R([vdupq_n_u32(0); 1]);
		v23 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v23 == v25)) {
			v34 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = (((v26.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			if ((v31 == 0u32)) {
				(v54, v55, v56, v57) = (v8, splat(v25 as u32), splat(v15 as u32), v16);
				'l6: loop {
					'b16: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, splat(v23 as u32));
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								v71 = ib973a5eb24531344(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a1, v55, a2);
								v72 = v71;
								v73 = and_r(v67, v72);
								v74 = bsl_r(v73, v55, v56);
								v75 = orr_r(v57, v73);
								v76 = bic_r(v67, v75);
								v77 = any(&v76);
								if v77 {
									v81 = bsl_r(v76, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v76, v81, v74, v75);
									continue 'l6;
								} else {
									(v60, v61) = (v75, v74);
									break 'b16;
								}
							} else {
								(v60, v61) = (v57, v56);
								break 'b16;
							}
						} else {
							(v60, v61) = (v57, v56);
							break 'b16;
						}
					}
					v62 = bic_r(v8, v60);
					v63 = bsl_r(v62, splat(4294967295u32 as u32), v61);
					v34 = v63;
					break 'b3;
				}
			} else {
				v39 = (((112u32 & ((!7u32)))) as i64);
				v41 = (((v26.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
				v47 = v26.wrapping_add(((((v39.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v51 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v51 != 0u32)) {
					v85 = (((v47.wrapping_add(8u64) as u64)) as *const u16).read_unaligned();
					v86 = (v85 as u32);
					v87 = i3110f1f163130741(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, a0, a2, splat(v86 as u32));
					(v91, v92, v93) = (v8, splat(v25 as u32), splat(v23 as u32));
					'l11: loop {
						'b25: {
							v94 = any(&v91);
							if v94 {
								v97 = clt_r(v92, v93);
								v98 = and_r(v91, v97);
								v99 = any(&v98);
								if v99 {
									v103 = R(core::array::from_fn(|r| vshlq_u32(add_r(v92, v93).0[r], vdupq_n_s32(-1))));
									v104 = i831b7536c4a11f72(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v98, a1, v103, splat(v86 as u32));
									v106 = lt64s(v104, v87);
									v107 = and_r(v98, v106);
									v108 = bic_r(v98, v106);
									v110 = bsl_r(v107, add_r(v103, splat(1u32 as u32)), v92);
									v111 = bsl_r(v108, v103, v93);
									(v91, v92, v93) = (v98, v110, v111);
									continue 'l11;
								} else {
									(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
									break 'b25;
								}
							} else {
								(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
								break 'b25;
							}
						}
						'l25: loop {
							'b37: {
								v118 = any(&v114);
								if v118 {
									'b43: {
										v125 = clt_r(v115, splat(v23 as u32));
										v126 = v125;
										v127 = and_r(v114, v126);
										v128 = any(&v127);
										if v128 {
											v131 = i831b7536c4a11f72(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, a1, v115, splat(v86 as u32));
											v133 = bsl_r(v127, eq64(v131, v87), v125);
											v136 = v133;
											break 'b43;
										} else {
											v136 = v125;
											break 'b43;
										}
									}
									v137 = v136;
									v138 = and_r(v114, v137);
									v139 = any(&v138);
									if v139 {
										v141 = ib973a5eb24531344(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v138, a0, a1, v115, a2);
										v142 = v141;
										v143 = and_r(v138, v142);
										v144 = bsl_r(v143, v115, v116);
										v145 = orr_r(v117, v143);
										v146 = bic_r(v138, v145);
										v147 = any(&v146);
										if v147 {
											v151 = bsl_r(v146, add_r(v115, splat(1u32 as u32)), v115);
											(v114, v115, v116, v117) = (v146, v151, v144, v145);
											continue 'l25;
										} else {
											(v120, v121) = (v145, v144);
											break 'b37;
										}
									} else {
										(v120, v121) = (v117, v116);
										break 'b37;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b37;
								}
							}
							v122 = bic_r(v8, v120);
							v123 = bsl_r(v122, splat(4294967295u32 as u32), v121);
							v34 = v123;
							break 'b3;
						}
					}
				} else {
					'b20: {
						if ((0u32 < v49)) {
							(v154, v155) = (splat64(2611923443488327891u64 as u64), 0u32);
							'l19: loop {
								v156 = v47.wrapping_add(8u64);
								v160 = (((v156.wrapping_add(((2u32.wrapping_mul(v155) as u64))) as u64)) as *const u16).read_unaligned();
								v162 = i3110f1f163130741(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, a0, a2, splat(((v160 as u32)) as u32));
								v164 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, v26, 0u32, v154, v162);
								v165 = any(&v8);
								if v165 {
									v173 = v155.wrapping_add(1u32);
									if v165 {
										if ((v173 < v49)) {
											(v154, v155) = (v164, v173);
											continue 'l19;
										} else {
											v167 = v164;
											break 'b20;
										}
									} else {
										v167 = v164;
										break 'b20;
									}
								} else {
									v167 = v164;
									break 'b20;
								}
							}
						} else {
							v167 = splat64(2611923443488327891u64 as u64);
							break 'b20;
						}
					}
					v168 = i2d129028b4e3d9df(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, v26, 0u32, 0u32, v167);
					v169 = v168;
					(v181, v182, v183, v184) = (v8, splat(0u32 as u32), splat(v15 as u32), v16);
					'l28: loop {
						'b42: {
							v185 = any(&v181);
							if v185 {
								v192 = v169;
								v195 = clt_r(v182, (lo::<1, 2>(v192)));
								v196 = and_r(v181, v195);
								v197 = any(&v196);
								if v197 {
									v203 = i1cb9e34412f77df3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v196, v26, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v192, (32u64 as u32) % 64))), v182));
									v204 = ib973a5eb24531344(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v196, a0, a1, v203, a2);
									v205 = v204;
									v206 = and_r(v196, v205);
									v207 = bsl_r(v206, v203, v183);
									v208 = orr_r(v184, v206);
									v209 = bic_r(v196, v208);
									v210 = any(&v209);
									if v210 {
										v214 = bsl_r(v209, add_r(v182, splat(1u32 as u32)), v182);
										(v181, v182, v183, v184) = (v209, v214, v207, v208);
										continue 'l28;
									} else {
										(v187, v188) = (v208, v207);
										break 'b42;
									}
								} else {
									(v187, v188) = (v184, v183);
									break 'b42;
								}
							} else {
								(v187, v188) = (v184, v183);
								break 'b42;
							}
						}
						v189 = bic_r(v8, v187);
						v190 = bsl_r(v189, splat(4294967295u32 as u32), v188);
						v34 = v190;
						break 'b3;
					}
				}
			}
		}
	}
	return v34;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5249984c5d43230b(cx: Cx) {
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
	i88dcb91e41e02314(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530e555ce17a75ab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

