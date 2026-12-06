//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `fx_checked_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7b351f63bba049f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ldg_u32_o(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id80729e5601fc43f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v37: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = (((v11.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((v11.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = ief60b962c7ceb243(cx, fp.wrapping_add(9216), v1, a0, a1, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((v11.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((v11.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = splat64(v35 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id80e4a74d20abd5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v66: R<1>;
	let mut v34: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29.wrapping_shr(28u32 as u32) != 6u32)) {
			v66 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v34 = i0b98bd34ad63d466(cx, fp.wrapping_add(10752), v1, a1, a4, a6, a8, a9);
			if ((v34 == 4294967295u32)) {
				v66 = splat(4294967295u32 as u32);
				break 'b3;
			} else {
				v38 = (((v21 as u64)) as *const u32).read_unaligned();
				v45 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = i7896aaca1c2df671(cx, fp.wrapping_add(10752), v1, a1, v45, a9);
				v47 = i69768390328ee372(cx, fp.wrapping_add(10752), v1, a1, a4, a6, a8, a9, a10);
				v48 = i4d224ff4cf197ee6(cx, fp.wrapping_add(10752), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v46, v47, a9, a10);
				v49 = cne_r(v48, splat(4294967295u32 as u32));
				v50 = v49;
				v51 = and_r(v1, v50);
				v55 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v48), splat(0u32 as u32))));
				v58 = ldg_u32_o(base_on(&v51, 0u64.wrapping_add((a7 as u64))), ix_on(v51, v55), 1);
				v62 = and_r(v49, ceq_r(v58, splat(a8.wrapping_add(1u32) as u32)));
				v63 = bic_r(v1, v62);
				v64 = bsl_r(v63, splat(4294967295u32 as u32), v48);
				v66 = v64;
				break 'b3;
			}
		}
	}
	return v66;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id854f76fb35a83f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<1>;
	let mut v10: u32;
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
			v10 = i9571face6fa5f726(cx, fp.wrapping_add(7680), v0, a0, v6);
			v11 = cge_r(a1, splat(v10 as u32));
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i7a7c396c9432ba2d(cx, fp.wrapping_add(7680), v15, a0, v6, a1);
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

/// `cand_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8653256097b0921(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v35 = fla((fp as u64).wrapping_add(0), 4);
		v36 = (fp as u64).wrapping_add(0);
		v38 = add64(v35, splat64(a5.wrapping_sub(v36) as u64));
		v8 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = clt_r(a4, splat(v12 as u32));
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = i956ff3860e28273c(cx, fp.wrapping_add(8192), v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ie6b5ed1f54fc8b1d(cx, fp.wrapping_add(8192), v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8c4aa42ae40dffd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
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
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i7ac01739066d12aa(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i690f5e3bb68405e0(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = iff8aaf5e1644254b(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i063b7e9e0eb1346a(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = if624d5b91ff58132(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id970492e66713b74(cx: Cx) {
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
	ida59a5dbe0fe7a81(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9aa986187679b5b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v10: R<1>;
	let mut v42: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<1>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: bool;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v236: R<1>;
	let mut v240: R<1>;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v250: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: u32;
	v10 = k;
	v42 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(35328), v10);
	v61 = (fp as u64).wrapping_add(52224);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = if762121b01fc084b(cx, fp.wrapping_add(35328), v10, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = id2ad57e00e046617(cx, fp.wrapping_add(35328), v10, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words1(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 15] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = ifb8ac3a607b61b54(cx, fp.wrapping_add(35328), v10, v58, v128);
				v130 = (fp as u64).wrapping_add(35328);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = ifb8ac3a607b61b54(cx, fp.wrapping_add(41984), v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v137 = ifb8ac3a607b61b54(cx, fp.wrapping_add(35328), v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 400u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = i26bf367cc1e72c2e(cx, fp.wrapping_add(35328), v10, v83, 2u32, ((v148.wrapping_add(40u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v10);
							if v171 {
								v185 = v163.wrapping_add(1u32);
								if v171 {
									if ((v185 < v84)) {
										(v163, v164) = (v185, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((fp as u64).wrapping_add(22528), 168);
				v175 = fla((fp as u64).wrapping_add(27904), 168);
				ibe6da8895153af58(cx, fp.wrapping_add(35328), v10, v58, v134, v137, v84);
				v177 = fla((fp as u64).wrapping_add(47104), 168);
				cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(47104), &v10, 168);
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(27904), &v10, 168);
				v180 = idd21e929a1985e34(cx, fp.wrapping_add(35328), v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194, v195, v196, v197, v198, v199) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v173 as u32), splat(v42 as u32), splat(v42 as u32));
					'l29: loop {
						'b34: {
							v200 = add_r(splat(v193 as u32), a30);
							v201 = clt_r(v200, splat(v180 as u32));
							v202 = v201;
							v203 = and_r(v10, v202);
							v204 = any(&v203);
							if v204 {
								v208 = i30fad87b2acca8af(cx, fp.wrapping_add(35328), v203, v174, v200);
								v209 = bsl_r(v203, v208, v201);
								v212 = v209;
								break 'b34;
							} else {
								v212 = v201;
								break 'b34;
							}
						}
						'b37: {
							v213 = fla((fp as u64).wrapping_add(34304), 8);
							v214 = v212;
							v215 = and_r(v10, v214);
							v216 = bic_r(v10, v214);
							v218 = bsl_r(v216, splat(0u32 as u32), bsl_r(v215, splat(1u32 as u32), v194));
							v219 = fla((fp as u64).wrapping_add(34560), 8);
							ib5fd447b4e1423c6(cx, fp.wrapping_add(35328), v10, v218, a30, a31, a27);
							v221 = fla((fp as u64).wrapping_add(38400), 8);
							cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(38400), &v10, 8);
							cpyb((fp as u64).wrapping_add(34304), (fp as u64).wrapping_add(34560), &v10, 8);
							v224 = any(&v215);
							if v224 {
								v226 = bsl_r(v215, splat(v148 as u32), v195);
								v227 = (((v144 as u64)) as *const u32).read_unaligned();
								v228 = bsl_r(v215, splat(v227 as u32), v196);
								v230 = add_r(v226, mul_r(splat(32u32 as u32), v228));
								v231 = ld_u32(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
								v236 = add_r(v230, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v197, v231)), splat(0u32 as u32))));
								{ let i = words1(v236); stj_u32(v215, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v240 = bsl_r(v215, splat(v148 as u32), v198);
								v241 = (((v144 as u64)) as *const u32).read_unaligned();
								v242 = bsl_r(v215, splat(v241 as u32), v199);
								v244 = add_r(v240, mul_r(splat(32u32 as u32), v242));
								v245 = ld_u32(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
								v250 = add_r(v244, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v197, v245)), splat(1u32 as u32))));
								{ let i = words1(v250); stj_u32(v215, v200, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v256, v257, v258, v259) = (v226, v228, v240, v242);
								break 'b37;
							} else {
								(v256, v257, v258, v259) = (v195, v196, v198, v199);
								break 'b37;
							}
						}
						v260 = fla((fp as u64).wrapping_add(34308), 8);
						v261 = ld_u32(((fp as u64).wrapping_add(34308)) as *const u8, iota(0), 8);
						v262 = add_r(v197, v261);
						v263 = any(&v10);
						if v263 {
							v265 = v193.wrapping_add(a31);
							if v263 {
								if ((v265 < v180)) {
									(v193, v194, v195, v196, v197, v198, v199) = (v265, v218, v256, v257, v262, v258, v259);
									continue 'l29;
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
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9f15bb3b122886e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v27: R<1>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v16, v7);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v27, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v27, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v27, v26);
						break 'b4;
					}
				} else {
					(v45, v46) = (v27, v26);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v46, v45);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida59a5dbe0fe7a81(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v41: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	let mut v196: u32;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v174: bool;
	let mut v207: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v176: bool;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u32;
	let mut v218: u64;
	let mut v219: bool;
	let mut v187: u32;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v228: u64;
	let mut v229: bool;
	let mut v236: u32;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v262: u32;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v267: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: bool;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v293: bool;
	let mut v330: u32;
	let mut v296: u32;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v306: u64;
	let mut v311: R<1>;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v323: u64;
	let mut v328: R<1>;
	v11 = k;
	v41 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(25088), v11);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = if762121b01fc084b(cx, fp.wrapping_add(25088), v11, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = id2ad57e00e046617(cx, fp.wrapping_add(25088), v11, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v11, v109);
			v111 = bic_r(v11, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					'b16: {
						v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v124 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v118, v62, v123);
						v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v127 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v118, v62, v126);
						v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
						v132 = 4u32.wrapping_add(v131);
						v133 = (((v79 as u64)) as *const u32).read_unaligned();
						if v119 {
							if ((0u32 < v129)) {
								(v136, v137, v138, v139, v140, v141) = (v118, 0u32, splat(v41 as u32), splat(v41 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l17: loop {
									'b24: {
										v143 = (((base_on(&v136, (v127.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v144 = bsl_r(v136, splat(v143 as u32), v138);
										v145 = v143;
										v149 = 384u32.wrapping_add(4u32.wrapping_mul(v145.wrapping_mul(v137).wrapping_add(3u32)));
										v150 = bsl_r(v136, splat(v149 as u32), v139);
										v151 = v149;
										v154 = (((base_on(&v136, (v127.wrapping_add(((v151 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v154.wrapping_shr(28u32 as u32) != 5u32)) {
											(v168, v169) = (v140, v141);
											break 'b24;
										} else {
											v174 = any(&v136);
											if v174 {
												v176 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v136, v124, v127, v137, v133);
												if v176 {
													v181 = bsl_r(v136, add_r(v140, splat(((v154 & 268435455u32)) as u32)), v140);
													(v168, v169) = (v181, v141);
													break 'b24;
												} else {
													v185 = bsl_r(v136, add_r(v141, splat(((v154 & 268435455u32)) as u32)), v141);
													(v168, v169) = (v140, v185);
													break 'b24;
												}
											} else {
												(v168, v169) = (v140, v141);
												break 'b24;
											}
										}
									}
									v170 = bic_r(v136, v117);
									v171 = any(&v170);
									if v171 {
										v187 = v137.wrapping_add(1u32);
										if v171 {
											if ((v187 < v129)) {
												(v136, v137, v138, v139, v140, v141) = (v170, v187, v144, v150, v168, v169);
												continue 'l17;
											} else {
												(v158, v159) = (v169, v168);
												break 'b16;
											}
										} else {
											(v158, v159) = (v169, v168);
											break 'b16;
										}
									} else {
										(v158, v159) = (v169, v168);
										break 'b16;
									}
								}
							} else {
								(v158, v159) = (splat(0u32 as u32), splat(0u32 as u32));
								break 'b16;
							}
						} else {
							(v158, v159) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b16;
						}
					}
					v160 = bic_r(v118, v117);
					v161 = any(&v160);
					if v161 {
						'b27: {
							v196 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v196 != 0u32)) {
								v207 = 0u32;
								break 'b27;
							} else {
								v202 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v203 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v202);
								v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v207 = v205;
								break 'b27;
							}
						}
						v208 = v76.wrapping_add(28u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v209);
						v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v213 = 4u32.wrapping_mul(v132);
						v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v158))), R([vdupq_n_u32(0); 1])))[first(&v160) & 15] as u64);
						v219 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v160, v87, 4u32, v218);
						if ((!v219)) {
							return ;
						} else {
							if v161 {
								v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v159))), R([vdupq_n_u32(0); 1])))[first(&v160) & 15] as u64);
								v229 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v160, v87, 7u32, v228);
								if ((!v229)) {
									return ;
								} else {
									if v161 {
										'b48: {
											v236 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v237 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v236);
											v238 = (((v208 as u64)) as *const u32).read_unaligned();
											v239 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v238);
											v241 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v242 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v160, v62, v241);
											if v161 {
												if ((0u32 < v129)) {
													(v245, v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v160, 0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v212 as u32), splat(v41 as u32), splat(v41 as u32), splat(v207 as u32));
													'l49: loop {
														'b54: {
															v255 = v127.wrapping_add(324u64);
															v256 = (((base_on(&v245, (v255 as u64)) as u64)) as *const u32).read_unaligned();
															v257 = bsl_r(v245, splat(v256 as u32), v247);
															v258 = v256;
															v262 = 384u32.wrapping_add(4u32.wrapping_mul(v258.wrapping_mul(v246).wrapping_add(3u32)));
															v263 = bsl_r(v245, splat(v262 as u32), v248);
															v264 = v262;
															v267 = (((base_on(&v245, (v127.wrapping_add(((v264 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v267.wrapping_shr(28u32 as u32) != 5u32)) {
																(v281, v282, v283, v284, v285, v286) = (v249, v250, v251, v252, v253, v254);
																break 'b54;
															} else {
																v291 = any(&v245);
																if v291 {
																	v293 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v245, v124, v127, v246, v133);
																	if v293 {
																		v296 = (((v255 as u64)) as *const u32).read_unaligned();
																		v297 = bsl_r(v245, splat(v296 as u32), v249);
																		v298 = v296;
																		v302 = 384u32.wrapping_add(4u32.wrapping_mul(v298.wrapping_mul(v246).wrapping_add(3u32)));
																		v303 = bsl_r(v245, splat(v302 as u32), v250);
																		v304 = v302;
																		v306 = v127.wrapping_add(((v304 as u64)));
																		(((v306 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v251))[last(&v245)] as u32));
																		v311 = bsl_r(v245, add_r(v251, splat(((v267 & 268435455u32)) as u32)), v251);
																		(v281, v282, v283, v284, v285, v286) = (v297, v303, v311, v252, v253, v254);
																		break 'b54;
																	} else {
																		v313 = (((v255 as u64)) as *const u32).read_unaligned();
																		v314 = bsl_r(v245, splat(v313 as u32), v252);
																		v315 = v313;
																		v319 = 384u32.wrapping_add(4u32.wrapping_mul(v315.wrapping_mul(v246).wrapping_add(3u32)));
																		v320 = bsl_r(v245, splat(v319 as u32), v253);
																		v321 = v319;
																		v323 = v127.wrapping_add(((v321 as u64)));
																		(((v323 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v254))[last(&v245)] as u32));
																		v328 = bsl_r(v245, add_r(v254, splat(((v267 & 268435455u32)) as u32)), v254);
																		(v281, v282, v283, v284, v285, v286) = (v249, v250, v251, v314, v320, v328);
																		break 'b54;
																	}
																} else {
																	(v281, v282, v283, v284, v285, v286) = (v249, v250, v251, v252, v253, v254);
																	break 'b54;
																}
															}
														}
														v287 = bic_r(v245, v117);
														v288 = any(&v287);
														if v288 {
															v330 = v246.wrapping_add(1u32);
															if v288 {
																if ((v330 < v129)) {
																	(v245, v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v287, v330, v257, v263, v281, v282, v283, v284, v285, v286);
																	continue 'l49;
																} else {
																	(v271, v272) = (v286, v283);
																	break 'b48;
																}
															} else {
																(v271, v272) = (v286, v283);
																break 'b48;
															}
														} else {
															(v271, v272) = (v286, v283);
															break 'b48;
														}
													}
												} else {
													(v271, v272) = (splat(v207 as u32), splat(v212 as u32));
													break 'b48;
												}
											} else {
												(v271, v272) = (splat(v207 as u32), splat(v212 as u32));
												break 'b48;
											}
										}
										v273 = bic_r(v160, v117);
										v274 = any(&v273);
										if v274 {
											(((v237.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v271)[last(&v273)] as u32));
											(((v237.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
											(((v239.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v272)[last(&v273)] as u32));
											(((v239.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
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
}

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida5f8ad1033f0335(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, splat(a2 as u32));
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = ic359b08d9a346599(cx, fp.wrapping_add(13312), v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = i7845f0a1debe8e30(cx, fp.wrapping_add(13312), v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = i105db8d974a7730d(cx, fp.wrapping_add(13312), v42, v52, v53);
					v55 = ic359b08d9a346599(cx, fp.wrapping_add(13312), v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = i7845f0a1debe8e30(cx, fp.wrapping_add(13312), v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 1])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64_o(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32_o(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 1])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida84b64c106a0cfd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v47: i64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v76: bool;
	let mut v78: u32;
	let mut v88: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v102: bool;
	let mut v120: u32;
	let mut v123: i64;
	let mut v126: i32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v136: i64;
	let mut v139: i32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v146: i64;
	let mut v149: i32;
	let mut v153: u32;
	let mut v104: u32;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v239: R<1>;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v268: R<1>;
	let mut v160: u32;
	let mut v163: i64;
	let mut v166: i32;
	let mut v170: u32;
	let mut v265: u32;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v112: u32;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v210: R<1>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: u32;
	let mut v329: u32;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v342: u32;
	let mut v343: R<1>;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: bool;
	let mut v348: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: bool;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v352: R<1>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v398: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u32;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: u64;
	let mut v418: u64;
	let mut v421: i64;
	let mut v423: i64;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v231: u32;
	let mut v431: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v829: R<1>;
	let mut v830: u32;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v356: R<1>;
	let mut v360: R<1>;
	let mut v358: R<1>;
	let mut v434: R<2>;
	let mut v438: bool;
	let mut v502: bool;
	let mut v819: u32;
	let mut v836: u32;
	let mut v837: u32;
	let mut v838: u64;
	let mut v840: u64;
	let mut v841: u32;
	let mut v842: u32;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v847: u32;
	let mut v848: u64;
	let mut v850: u64;
	let mut v852: u64;
	let mut v854: u64;
	let mut v856: u64;
	let mut v858: u64;
	let mut v860: u64;
	let mut v862: u64;
	let mut v864: bool;
	let mut v223: u32;
	let mut v361: u32;
	let mut v362: u32;
	let mut v363: bool;
	let mut v441: u64;
	let mut v444: u64;
	let mut v446: u64;
	let mut v448: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u32;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u64;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v871: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v873: bool;
	let mut v366: R<1>;
	let mut v504: R<2>;
	let mut v514: R<2>;
	let mut v506: u64;
	let mut v507: u64;
	let mut v508: u64;
	let mut v509: u64;
	let mut v512: R<2>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v881: u32;
	let mut v883: u32;
	let mut v886: u32;
	let mut v887: R<1>;
	let mut v888: u32;
	let mut v896: u64;
	let mut v898: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v937: u32;
	let mut v902: R<1>;
	let mut v519: bool;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v905: u32;
	let mut v907: u32;
	let mut v909: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v918: u32;
	let mut v919: R<1>;
	let mut v920: u32;
	let mut v928: u64;
	let mut v930: bool;
	let mut v934: R<1>;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v532: bool;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v676: u32;
	let mut v677: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v690: u64;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: u32;
	let mut v697: u32;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v713: u64;
	let mut v716: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v727: u32;
	let mut v728: u32;
	let mut v735: R<1>;
	let mut v736: u32;
	let mut v744: u64;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v753: bool;
	let mut v754: u64;
	let mut v755: u64;
	let mut v566: u64;
	let mut v568: u32;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v761: R<1>;
	let mut v762: u32;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: u32;
	let mut v779: R<1>;
	let mut v620: u64;
	let mut v621: u32;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v579: R<1>;
	let mut v580: u32;
	let mut v581: R<1>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v654: u32;
	let mut v586: u32;
	let mut v587: u32;
	let mut v593: u32;
	let mut v594: R<1>;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u64;
	let mut v602: u64;
	let mut v606: u32;
	let mut v627: R<2>;
	let mut v637: R<2>;
	let mut v629: u64;
	let mut v630: u64;
	let mut v631: u64;
	let mut v632: u64;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v645: u32;
	let mut v648: u32;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v47 = 0i64;
		v48 = 0u64;
		v52 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v53 = a0.wrapping_add(240u64);
		v54 = (((v53 as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v68 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v54.wrapping_add(((v56 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v54.wrapping_add(((v56.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v76 = (0u32 < v58);
		if v76 {
			v78 = 0u32;
			'l3: loop {
				v88 = 0u32;
				'l5: loop {
					'b16: {
						v89 = (fp as u64).wrapping_add(12544);
						i70e23cbadeeff418(cx, fp.wrapping_add(57344), v9, v53, v78, v88);
						v91 = (fp as u64).wrapping_add(62464);
						core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 32);
						v93 = (fp as u64).wrapping_add(57344);
						core::ptr::copy((v53 as u64) as *const u8, (v93 as u64) as *mut u8, 104);
						v95 = (fp as u64).wrapping_add(57392);
						v96 = (((v95 as u64)) as *const u32).read_unaligned();
						i13458e281dfd9f4d(cx, fp.wrapping_add(57344), v9, a0, v89, v96.wrapping_add(2u32.wrapping_mul(v78).wrapping_add(v88).wrapping_mul(128u32)));
						v102 = any(&v9);
						if v102 {
							v104 = v88.wrapping_add(1u32);
							if v102 {
								if ((v104 < 2u32)) {
									v88 = v104;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v102 {
						v112 = v78.wrapping_add(1u32);
						if v102 {
							if ((v112 < v58)) {
								v78 = v112;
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
			}
		} else {
			break 'b4;
		}
	}
	v81 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v82 = (v81 as u32);
	if ((v60 == 2u32)) {
		v120 = v82.wrapping_add(8u32);
		v123 = (((v120 & ((!3u32)))) as i64);
		v126 = (((a1.wrapping_add(((v120 as u64))) as u64)) as *const i32).read_unaligned();
		v130 = (v123.wrapping_add((((v126 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v62)) {
			(v156, v157) = (0u32, v20);
			'l17: loop {
				'b33: {
					v160 = v130.wrapping_add(v156.wrapping_mul(24u32)).wrapping_add(16u32);
					v163 = (((v160 & ((!7u32)))) as i64);
					v166 = (((a1.wrapping_add(((v160 as u64))) as u64)) as *const i32).read_unaligned();
					v170 = (v163.wrapping_add((((v166 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v64)) {
						(v175, v176) = (0u32, v157);
						'l32: loop {
							'b52: {
								v178 = v170.wrapping_add(v175.wrapping_mul(64u32));
								v179 = (fp as u64).wrapping_add(57344);
								core::ptr::copy((v53 as u64) as *const u8, (v179 as u64) as *mut u8, 104);
								v181 = (fp as u64).wrapping_add(57384);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v183 = (fp as u64).wrapping_add(57440);
								v184 = (((v183 as u64)) as *const u32).read_unaligned();
								v190 = v182.wrapping_add(v156.wrapping_mul(v184).wrapping_add(v175).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v191 = (fp as u64).wrapping_add(67840);
								i20af71c372384f24(cx, fp.wrapping_add(72704), v9, v54, v190);
								v193 = (fp as u64).wrapping_add(76288);
								core::ptr::copy((v193 as u64) as *const u8, (v191 as u64) as *mut u8, 88);
								v195 = (fp as u64).wrapping_add(59904);
								ie45d05a45f107587(cx, fp.wrapping_add(72704), v9, v191, 4294967295u32);
								v197 = (fp as u64).wrapping_add(88064);
								core::ptr::copy((v197 as u64) as *const u8, (v195 as u64) as *mut u8, 248);
								v199 = (fp as u64).wrapping_add(57856);
								ie8314cf9cb088f92(cx, fp.wrapping_add(72704), v9, v195);
								v201 = (fp as u64).wrapping_add(85504);
								core::ptr::copy((v201 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(70656);
								core::ptr::copy((v199 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (fp as u64).wrapping_add(13312);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = i2151b14bc41cdfb5(cx, fp.wrapping_add(57344), v9, a1, v53, v178, v205, 0u32, v156, 0u32, v175, a2);
								if ((!v207)) {
									v216 = orr_r(v176, v9);
									v219 = v216;
									break 'b52;
								} else {
									v219 = v176;
									break 'b52;
								}
							}
							v220 = bic_r(v9, v219);
							v221 = any(&v220);
							if v221 {
								v223 = v175.wrapping_add(1u32);
								if v221 {
									if ((v223 < v64)) {
										(v175, v176) = (v223, v219);
										continue 'l32;
									} else {
										v210 = v219;
										break 'b33;
									}
								} else {
									v210 = v219;
									break 'b33;
								}
							} else {
								v210 = v219;
								break 'b33;
							}
						}
					} else {
						v210 = v157;
						break 'b33;
					}
				}
				v211 = bic_r(v9, v210);
				v212 = any(&v211);
				if v212 {
					v231 = v156.wrapping_add(1u32);
					if v212 {
						if ((v231 < v62)) {
							(v156, v157) = (v231, v210);
							continue 'l17;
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
	} else {
		'b19: {
			v133 = v82.wrapping_add(32u32);
			v134 = (!7u32);
			v136 = (((v133 & v134)) as i64);
			v139 = (((a1.wrapping_add(((v133 as u64))) as u64)) as *const i32).read_unaligned();
			v143 = (v136.wrapping_add((((v139 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v144 = v82.wrapping_add(40u32);
			v146 = (((v144 & v134)) as i64);
			v149 = (((a1.wrapping_add(((v144 as u64))) as u64)) as *const i32).read_unaligned();
			v153 = (v146.wrapping_add((((v149 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v62)) {
				(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat64(v47 as u64), splat64(v47 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v265 = v143.wrapping_add(v240.wrapping_mul(136u32));
						if ((v60 == 3u32)) {
							'b46: {
								v300 = v58.wrapping_add(v240);
								v301 = (fp as u64).wrapping_add(13568);
								v302 = (fp as u64).wrapping_add(57344);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v304 = (fp as u64).wrapping_add(57384);
								v305 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v306 = (fp as u64).wrapping_add(57440);
								v307 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v313 = v305.wrapping_add(v240.wrapping_mul(v307).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v314 = bsl_r(v239, splat(v313 as u32), v241);
								v315 = v313;
								v316 = (fp as u64).wrapping_add(17664);
								i20af71c372384f24(cx, fp.wrapping_add(57344), v239, v54, v315);
								v318 = (fp as u64).wrapping_add(60928);
								if any(&v239) { core::ptr::copy((v318 as u64) as *const u8, (v316 as u64) as *mut u8, 88); }
								v320 = v62.wrapping_add(v300);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v322 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v329 = v322.wrapping_add(v320.wrapping_mul(v323).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v330 = bsl_r(v239, splat(v329 as u32), v242);
								v331 = v329;
								v335 = (((base_on(&v239, (v54.wrapping_add(((v331.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v336 = (fp as u64).wrapping_add(15616);
								if49b63f1eebfa3ef(cx, fp.wrapping_add(57344), v239, v316, v335);
								v338 = (fp as u64).wrapping_add(80896);
								if any(&v239) { core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 64); }
								if any(&v239) { core::ptr::copy((v336 as u64) as *const u8, (v301 as u64) as *mut u8, 64); }
								v342 = (((base_on(&v239, (v336.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v343 = bsl_r(v239, splat(v342 as u32), v243);
								v344 = v265.wrapping_add(8u32);
								v345 = v342;
								v346 = (v345 == 5u32);
								if v346 {
									v350 = bsl_r(v239, splat(2u32 as u32), v244);
									v354 = v350;
									break 'b46;
								} else {
									v352 = bsl_r(v239, splat(0u32 as u32), v244);
									v354 = v352;
									break 'b46;
								}
							}
							'b67: {
								if v346 {
									v356 = bsl_r(v239, splat(v300 as u32), v245);
									v360 = v356;
									break 'b67;
								} else {
									v358 = bsl_r(v239, splat(0u32 as u32), v245);
									v360 = v358;
									break 'b67;
								}
							}
							v361 = (words1(v354)[first(&v239) & 15] as u32);
							v362 = (words1(v360)[first(&v239) & 15] as u32);
							v363 = i2151b14bc41cdfb5(cx, fp.wrapping_add(57344), v239, a1, v53, v344, v301, v361, v240, v362, 0u32, a2);
							if ((!v363)) {
								v366 = orr_r(v246, v239);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v366, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						} else {
							v348 = any(&v239);
							if v348 {
								'b59: {
									v369 = (fp as u64).wrapping_add(13312);
									v370 = (fp as u64).wrapping_add(57344);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v372 = (fp as u64).wrapping_add(57384);
									v373 = (((v372 as u64)) as *const u32).read_unaligned();
									v374 = (fp as u64).wrapping_add(57440);
									v375 = (((v374 as u64)) as *const u32).read_unaligned();
									v381 = v373.wrapping_add(v240.wrapping_mul(v375).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v382 = bsl_r(v239, splat(v381 as u32), v247);
									v383 = v381;
									v384 = (fp as u64).wrapping_add(67840);
									i20af71c372384f24(cx, fp.wrapping_add(72704), v239, v54, v383);
									v386 = (fp as u64).wrapping_add(76288);
									core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
									v388 = (fp as u64).wrapping_add(59904);
									ie45d05a45f107587(cx, fp.wrapping_add(72704), v239, v384, 4294967295u32);
									v390 = (fp as u64).wrapping_add(88064);
									core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
									v392 = (fp as u64).wrapping_add(57856);
									ie8314cf9cb088f92(cx, fp.wrapping_add(72704), v239, v388);
									v394 = (fp as u64).wrapping_add(85504);
									core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									v396 = (fp as u64).wrapping_add(70656);
									core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
									v398 = (fp as u64).wrapping_add(15360);
									core::ptr::copy((v396 as u64) as *const u8, (v398 as u64) as *mut u8, 64);
									core::ptr::copy((v398 as u64) as *const u8, (v369 as u64) as *mut u8, 64);
									v401 = (fp as u64).wrapping_add(17408);
									core::ptr::copy((v369 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
									v403 = (fp as u64).wrapping_add(19456);
									core::ptr::copy((v369 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v406 = (((v372 as u64)) as *const u32).read_unaligned();
									v407 = (((v374 as u64)) as *const u32).read_unaligned();
									v413 = v406.wrapping_add(v240.wrapping_mul(v407).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v414 = bsl_r(v239, splat(v413 as u32), v248);
									v415 = v413;
									v416 = (fp as u64).wrapping_add(25344);
									i20af71c372384f24(cx, fp.wrapping_add(57344), v239, v54, v415);
									v418 = (fp as u64).wrapping_add(60928);
									core::ptr::copy((v418 as u64) as *const u8, (v416 as u64) as *mut u8, 88);
									v421 = (((v416.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v423 = (((v416.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v424 = bsl_w(v239, splat64(v421 as u64), v249);
									v425 = bsl_w(v239, splat64(v423 as u64), v250);
									v426 = i73fba38d70caf1b9(cx, fp.wrapping_add(57344), v239, v52, v62, v240);
									if ((v66 > 16u32)) {
										v431 = (words1(ge64s(v425, v424))[first(&v239) & 15] != 0);
										if v431 {
											v434 = v425;
											v438 = (words1(ge64(sub64(v434, v424), splat64(262144u64 as u64)))[first(&v239) & 15] != 0);
											if v438 {
												'b91: {
													v441 = (fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v441 as u64) as *mut u8, 0, 12);
													(((v441 as u64)) as *mut u32).write_unaligned(1u32);
													v444 = (fp as u64).wrapping_add(28932);
													(((v444 as u64)) as *mut u32).write_unaligned(3u32);
													v446 = (fp as u64).wrapping_add(28936);
													(((v446 as u64)) as *mut u32).write_unaligned(4u32);
													v448 = (fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v448 as u64) as *mut u8, 0, 12);
													(((v448 as u64)) as *mut u32).write_unaligned(3u32);
													v451 = (fp as u64).wrapping_add(29444);
													(((v451 as u64)) as *mut u32).write_unaligned(4u32);
													v453 = (fp as u64).wrapping_add(29448);
													(((v453 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v456 = (((v372 as u64)) as *const u32).read_unaligned();
													v457 = (((v374 as u64)) as *const u32).read_unaligned();
													v463 = v456.wrapping_add(v240.wrapping_mul(v457).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v464 = bsl_r(v239, splat(v463 as u32), v251);
													v465 = v463;
													v466 = (fp as u64).wrapping_add(40192);
													i5325204d4779bf3b(cx, fp.wrapping_add(57344), v239, a0, v240, 0u32, v66, v465);
													v468 = (fp as u64).wrapping_add(80384);
													core::ptr::copy((v468 as u64) as *const u8, (v466 as u64) as *mut u8, 88);
													v470 = (fp as u64).wrapping_add(32256);
													ie45d05a45f107587(cx, fp.wrapping_add(57344), v239, v466, 4294967295u32);
													v472 = (fp as u64).wrapping_add(72704);
													core::ptr::copy((v472 as u64) as *const u8, (v470 as u64) as *mut u8, 248);
													v474 = (fp as u64).wrapping_add(30208);
													ie8314cf9cb088f92(cx, fp.wrapping_add(57344), v239, v470);
													v476 = (fp as u64).wrapping_add(70144);
													core::ptr::copy((v476 as u64) as *const u8, (v474 as u64) as *mut u8, 64);
													v478 = (fp as u64).wrapping_add(57344);
													core::ptr::copy((v474 as u64) as *const u8, (v478 as u64) as *mut u8, 64);
													v480 = (((v478 as u64)) as *const u32).read_unaligned();
													if ((v480 == 0u32)) {
														v504 = bsl_w(v239, splat64(0u64 as u64), v252);
														v514 = v504;
														break 'b91;
													} else {
														v506 = (fp as u64).wrapping_add(57392);
														v507 = (((v506 as u64)) as *const u64).read_unaligned();
														v508 = (fp as u64).wrapping_add(57400);
														v509 = (((v508 as u64)) as *const u64).read_unaligned();
														v512 = bsl_w(v239, splat64(8u64.wrapping_mul(v507.wrapping_add(v509)) as u64), v252);
														v514 = v512;
														break 'b91;
													}
												}
												'b105: {
													v515 = bsl_w(v239, v514, v253);
													v516 = add64(v515, splat64(128u64 as u64));
													v517 = (v426 != 0u32);
													if v517 {
														v519 = i07dd786e5b13b676(cx, fp.wrapping_add(57344), v239, a0, v240, v66);
														v520 = bsl_r(v239, splat(if v519 { u32::MAX } else { 0 }), splat(if v517 { u32::MAX } else { 0 }));
														v523 = v520;
														break 'b105;
													} else {
														v523 = splat(if v517 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v348 {
														(v525, v526, v527, v528, v529, v530, v531) = (v239, 0u32, v254, v255, v256, v516, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v532 = (v526 > 0u32);
																if v532 {
																	v544 = bsl_r(v525, splat(if ((v426 == 0u32)) { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																	v547 = v544;
																	break 'b118;
																} else {
																	v547 = splat(if v532 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v548 = v547;
																v549 = bic_r(v525, v548);
																v550 = (v526 == 1u32);
																if v550 {
																	v553 = bsl_r(v549, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 }), splat(if v550 { u32::MAX } else { 0 }));
																	v556 = v553;
																	break 'b125;
																} else {
																	v556 = splat(if v550 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v559 = orr_r(v547, and_r(v556, v523));
																v560 = and_r(v525, v559);
																v561 = bic_r(v525, v560);
																v562 = bic_r(v561, v246);
																v563 = any(&v562);
																if v563 {
																	'b136: {
																		v566 = ((v526 as u64)).wrapping_mul(4u64);
																		v568 = (((v441.wrapping_add(v566) as u64)) as *const u32).read_unaligned();
																		if v563 {
																			v620 = v448.wrapping_add(v566);
																			v621 = (((v620 as u64)) as *const u32).read_unaligned();
																			if ((v568 < v621)) {
																				(v579, v580, v581, v582, v583, v584) = (v562, v568, v527, v528, v529, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v579) { core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104); }
																						v586 = (((base_on(&v579, (v372 as u64)) as u64)) as *const u32).read_unaligned();
																						v587 = (((base_on(&v579, (v374 as u64)) as u64)) as *const u32).read_unaligned();
																						v593 = v586.wrapping_add(v240.wrapping_mul(v587).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v580).wrapping_mul(128u32));
																						v594 = bsl_r(v579, splat(v593 as u32), v581);
																						v595 = v593;
																						v596 = (fp as u64).wrapping_add(54016);
																						i5325204d4779bf3b(cx, fp.wrapping_add(57344), v579, a0, v240, v580, v66, v595);
																						if any(&v579) { core::ptr::copy((v468 as u64) as *const u8, (v596 as u64) as *mut u8, 88); }
																						v599 = (fp as u64).wrapping_add(46080);
																						ie45d05a45f107587(cx, fp.wrapping_add(57344), v579, v596, 4294967295u32);
																						if any(&v579) { core::ptr::copy((v472 as u64) as *const u8, (v599 as u64) as *mut u8, 248); }
																						v602 = (fp as u64).wrapping_add(44032);
																						ie8314cf9cb088f92(cx, fp.wrapping_add(57344), v579, v599);
																						if any(&v579) { core::ptr::copy((v476 as u64) as *const u8, (v602 as u64) as *mut u8, 64); }
																						if any(&v579) { core::ptr::copy((v602 as u64) as *const u8, (v478 as u64) as *mut u8, 64); }
																						v606 = (((base_on(&v579, (v478 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v606 == 0u32)) {
																							v627 = bsl_w(v579, splat64(0u64 as u64), v582);
																							v637 = v627;
																							break 'b146;
																						} else {
																							v629 = (fp as u64).wrapping_add(57392);
																							v630 = (((base_on(&v579, (v629 as u64)) as u64)) as *const u64).read_unaligned();
																							v631 = (fp as u64).wrapping_add(57400);
																							v632 = (((base_on(&v579, (v631 as u64)) as u64)) as *const u64).read_unaligned();
																							v635 = bsl_w(v579, splat64(8u64.wrapping_mul(v630.wrapping_add(v632)) as u64), v582);
																							v637 = v635;
																							break 'b146;
																						}
																					}
																					v638 = bsl_w(v579, v637, v583);
																					v641 = bsl_w(v579, add64(v584, add64(v638, splat64(128u64 as u64))), v584);
																					v642 = bic_r(v579, v246);
																					v643 = any(&v642);
																					if v643 {
																						v645 = v580.wrapping_add(1u32);
																						if v643 {
																							v648 = (((v620 as u64)) as *const u32).read_unaligned();
																							if ((v645 < v648)) {
																								(v579, v580, v581, v582, v583, v584) = (v642, v645, v594, v637, v638, v641);
																								continue 'l139;
																							} else {
																								(v609, v610, v611, v612) = (v641, v594, v637, v638);
																								break 'b136;
																							}
																						} else {
																							(v609, v610, v611, v612) = (v641, v594, v637, v638);
																							break 'b136;
																						}
																					} else {
																						(v609, v610, v611, v612) = (v641, v594, v637, v638);
																						break 'b136;
																					}
																				}
																			} else {
																				(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																				break 'b136;
																			}
																		} else {
																			(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																			break 'b136;
																		}
																	}
																	v613 = bic_r(v562, v246);
																	v615 = lt64(v609, v530);
																	v616 = and_r(v613, v615);
																	v617 = bsl_w(v616, v609, v530);
																	v618 = bsl_r(v616, splat(v526 as u32), v531);
																	(v571, v572, v573, v574, v575) = (v610, v611, v612, v617, v618);
																	break 'b133;
																} else {
																	(v571, v572, v573, v574, v575) = (v527, v528, v529, v530, v531);
																	break 'b133;
																}
															}
															v576 = bic_r(v525, v246);
															v577 = any(&v576);
															if v577 {
																v654 = v526.wrapping_add(1u32);
																if v577 {
																	if ((v654 < 3u32)) {
																		(v525, v526, v527, v528, v529, v530, v531) = (v576, v654, v571, v572, v573, v574, v575);
																		continue 'l112;
																	} else {
																		(v534, v535, v536, v537) = (v575, v571, v572, v573);
																		break 'b113;
																	}
																} else {
																	(v534, v535, v536, v537) = (v575, v571, v572, v573);
																	break 'b113;
																}
															} else {
																(v534, v535, v536, v537) = (v575, v571, v572, v573);
																break 'b113;
															}
														}
													} else {
														(v534, v535, v536, v537) = (splat(3u32 as u32), v254, v255, v256);
														break 'b113;
													}
												}
												v538 = bic_r(v239, v246);
												v539 = any(&v538);
												if v539 {
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v663 = (((v372 as u64)) as *const u32).read_unaligned();
													v664 = (((v374 as u64)) as *const u32).read_unaligned();
													v670 = v663.wrapping_add(v240.wrapping_mul(v664).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v671 = bsl_r(v538, splat(v670 as u32), v257);
													v672 = v670;
													v676 = (((v54.wrapping_add(((v672.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v677 = (v676 != 0u32);
													v678 = clt_r(v534, splat(3u32 as u32));
													v679 = ceq_r(v534, splat(1u32 as u32));
													v685 = and_r(v678, ceq_r(and_r(and_r(v679, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 })), splat(if v677 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v686 = and_r(v538, v685);
													v687 = any(&v686);
													if v687 {
														'b126: {
															v690 = (fp as u64).wrapping_add(43520);
															v693 = add64(splat64(v441 as u64), mul64(cat_w(v534, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v694 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
															v696 = (((v372 as u64)) as *const u32).read_unaligned();
															v697 = (((v374 as u64)) as *const u32).read_unaligned();
															v704 = bsl_r(v686, add_r(splat(v696 as u32), mul_r(add_r(splat(v240.wrapping_mul(v697).wrapping_add(0u32).wrapping_mul(6u32) as u32), v694), splat(128u32 as u32))), v258);
															v705 = (words1(v704)[first(&v686) & 15] as u32);
															i20af71c372384f24(cx, fp.wrapping_add(72704), v686, v54, v705);
															core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
															ie45d05a45f107587(cx, fp.wrapping_add(72704), v686, v384, 4294967295u32);
															core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
															ie8314cf9cb088f92(cx, fp.wrapping_add(72704), v686, v388);
															core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
															core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
															v713 = (fp as u64).wrapping_add(45568);
															core::ptr::copy((v396 as u64) as *const u8, (v713 as u64) as *mut u8, 64);
															core::ptr::copy((v713 as u64) as *const u8, (v690 as u64) as *mut u8, 64);
															v716 = (fp as u64).wrapping_add(47616);
															v717 = v679;
															v718 = and_r(v686, v717);
															v719 = bic_r(v686, v717);
															v720 = bsl_w(v718, splat64(v690 as u64), v259);
															v721 = any(&v719);
															if v721 {
																v724 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v719, v534), 4);
																v725 = add_r(v724, splat(1u32 as u32));
																core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
																v727 = (((v372 as u64)) as *const u32).read_unaligned();
																v728 = (((v374 as u64)) as *const u32).read_unaligned();
																v735 = bsl_r(v719, add_r(splat(v727 as u32), mul_r(add_r(splat(v240.wrapping_mul(v728).wrapping_add(0u32).wrapping_mul(6u32) as u32), v725), splat(128u32 as u32))), v260);
																v736 = (words1(v735)[first(&v719) & 15] as u32);
																i20af71c372384f24(cx, fp.wrapping_add(72704), v719, v54, v736);
																core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
																ie45d05a45f107587(cx, fp.wrapping_add(72704), v719, v384, 4294967295u32);
																core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
																ie8314cf9cb088f92(cx, fp.wrapping_add(72704), v719, v388);
																core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
																core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
																v744 = (fp as u64).wrapping_add(49664);
																core::ptr::copy((v396 as u64) as *const u8, (v744 as u64) as *mut u8, 64);
																v746 = bsl_w(v719, splat64(v744 as u64), v720);
																(v749, v750) = (v746, v735);
																break 'b126;
															} else {
																(v749, v750) = (v720, v260);
																break 'b126;
															}
														}
														{ let f = l64(v749); core::ptr::copy(f[first(&v686) & 15] as *const u8, (v716 as u64) as *mut u8, 64); }
														v753 = (words1(cne_r(v534, splat(1u32 as u32)))[first(&v686) & 15] != 0);
														v754 = i17f1c98d11d75639(cx, fp.wrapping_add(57344), v686, v690, v716, v753);
														v755 = i17f1c98d11d75639(cx, fp.wrapping_add(57344), v686, v369, v369, false);
														if ((v754 < v755)) {
															core::ptr::copy((v690 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
															core::ptr::copy((v716 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
															v761 = bsl_r(v719, splat(18u32 as u32), bsl_r(v718, splat(0u32 as u32), v261));
															v762 = (words1(v761)[first(&v686) & 15] as u32);
															v763 = bsl_r(v686, splat(v762 as u32), splat(0u32 as u32));
															v765 = ceq_r(v534, splat(0u32 as u32));
															v766 = and_r(v686, v765);
															v767 = bic_r(v686, v765);
															v769 = bsl_r(v767, splat(1u32 as u32), bsl_r(v766, splat(0u32 as u32), v262));
															v770 = (words1(v769)[first(&v686) & 15] as u32);
															v771 = bsl_r(v686, splat(v770 as u32), splat(0u32 as u32));
															v772 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															v773 = bsl_r(v686, v772, splat(0u32 as u32));
															v774 = bsl_r(v718, splat(0u32 as u32), v263);
															v775 = ld_u32(base_on(&v719, 0u64.wrapping_add((v441 as u64))), ix_on(v719, v534), 4);
															v777 = bsl_r(v719, add_r(v775, splat(1u32 as u32)), v774);
															v778 = (words1(v777)[first(&v686) & 15] as u32);
															v779 = bsl_r(v686, splat(v778 as u32), splat(0u32 as u32));
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, v763, v771, v773, v779, v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v761, v769, v777);
															break 'b59;
														} else {
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v261, v262, v263);
															break 'b59;
														}
													} else {
														(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v258, v259, v260, v261, v262, v263);
														break 'b59;
													}
												} else {
													(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v257, v258, v259, v260, v261, v262, v263);
													break 'b59;
												}
											} else {
												(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
												break 'b59;
											}
										} else {
											(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
											break 'b59;
										}
									} else {
										(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
										break 'b59;
									}
								}
								v502 = any(&v484);
								if v502 {
									(((a1.wrapping_add(((v265.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v485)[last(&v484)] as u32));
									(((a1.wrapping_add(((v265.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v486)[last(&v484)] as u32));
									v790 = v265.wrapping_add(8u32);
									v791 = (words1(v487)[first(&v484) & 15] as u32);
									v792 = i1b7ead666a7d3954(cx, fp.wrapping_add(57344), v484, a1, v53, v790, v401, 0u32, v240, v791, 0u32, a2);
									v794 = ceq_r(v792, R([vdupq_n_u32(0); 1]));
									v795 = and_r(v484, v794);
									v796 = orr_r(v246, v795);
									v797 = bic_r(v484, v796);
									v798 = any(&v797);
									if v798 {
										'b100: {
											v801 = cne_r(v485, splat(0u32 as u32));
											v802 = v801;
											v803 = and_r(v797, v802);
											v804 = any(&v803);
											if v804 {
												v807 = v265.wrapping_add(72u32);
												v808 = (words1(v488)[first(&v803) & 15] as u32);
												v809 = i1b7ead666a7d3954(cx, fp.wrapping_add(57344), v803, a1, v53, v807, v403, 0u32, v240, v808, 0u32, a2);
												v811 = bsl_r(v803, ceq_r(v809, R([vdupq_n_u32(0); 1])), v801);
												v814 = v811;
												break 'b100;
											} else {
												v814 = v801;
												break 'b100;
											}
										}
										v815 = v814;
										v816 = and_r(v797, v815);
										v817 = orr_r(v796, v816);
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v817, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									} else {
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v796, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									}
								} else {
									(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
									break 'b49;
								}
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						}
					}
					v297 = bic_r(v239, v274);
					v298 = any(&v297);
					if v298 {
						v819 = v240.wrapping_add(1u32);
						if v298 {
							if ((v819 < v62)) {
								(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v297, v819, v275, v276, v277, v278, v279, v274, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296);
								continue 'l18;
							} else {
								v268 = v274;
								break 'b19;
							}
						} else {
							v268 = v274;
							break 'b19;
						}
					} else {
						v268 = v274;
						break 'b19;
					}
				}
			} else {
				v268 = v20;
				break 'b19;
			}
		}
		v269 = bic_r(v9, v268);
		v270 = any(&v269);
		if v270 {
			if v270 {
				if v76 {
					(v829, v830, v831, v832, v833, v834) = (v269, 0u32, splat(v19 as u32), v268, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v836 = v153.wrapping_add(v830.wrapping_mul(200u32));
							v837 = v836.wrapping_add(8u32);
							v838 = (fp as u64).wrapping_add(57344);
							if any(&v829) { core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104); }
							v840 = (fp as u64).wrapping_add(57392);
							v841 = (((base_on(&v829, (v840 as u64)) as u64)) as *const u32).read_unaligned();
							v842 = 2u32.wrapping_mul(v830);
							v845 = v841.wrapping_add(v842.wrapping_add(0u32).wrapping_mul(128u32));
							v846 = bsl_r(v829, splat(v845 as u32), v831);
							v847 = v845;
							v848 = (fp as u64).wrapping_add(67840);
							i20af71c372384f24(cx, fp.wrapping_add(72704), v829, v54, v847);
							v850 = (fp as u64).wrapping_add(76288);
							if any(&v829) { core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88); }
							v852 = (fp as u64).wrapping_add(59904);
							ie45d05a45f107587(cx, fp.wrapping_add(72704), v829, v848, 4294967295u32);
							v854 = (fp as u64).wrapping_add(88064);
							if any(&v829) { core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248); }
							v856 = (fp as u64).wrapping_add(57856);
							ie8314cf9cb088f92(cx, fp.wrapping_add(72704), v829, v852);
							v858 = (fp as u64).wrapping_add(85504);
							if any(&v829) { core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64); }
							v860 = (fp as u64).wrapping_add(70656);
							if any(&v829) { core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64); }
							v862 = (fp as u64).wrapping_add(13312);
							if any(&v829) { core::ptr::copy((v860 as u64) as *const u8, (v862 as u64) as *mut u8, 64); }
							v864 = i2151b14bc41cdfb5(cx, fp.wrapping_add(57344), v829, a1, v53, v837, v862, 1u32, v830, 0u32, 0u32, a2);
							if ((!v864)) {
								v871 = orr_r(v832, v829);
								(v875, v876, v877) = (v871, v833, v834);
								break 'b86;
							} else {
								v873 = any(&v829);
								if v873 {
									v881 = v836.wrapping_add(72u32);
									core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
									v883 = (((v840 as u64)) as *const u32).read_unaligned();
									v886 = v883.wrapping_add(v842.wrapping_add(1u32).wrapping_mul(128u32));
									v887 = bsl_r(v829, splat(v886 as u32), v833);
									v888 = v886;
									i20af71c372384f24(cx, fp.wrapping_add(72704), v829, v54, v888);
									core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
									ie45d05a45f107587(cx, fp.wrapping_add(72704), v829, v848, 4294967295u32);
									core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
									ie8314cf9cb088f92(cx, fp.wrapping_add(72704), v829, v852);
									core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
									core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
									v896 = (fp as u64).wrapping_add(15360);
									core::ptr::copy((v860 as u64) as *const u8, (v896 as u64) as *mut u8, 64);
									v898 = i2151b14bc41cdfb5(cx, fp.wrapping_add(57344), v829, a1, v53, v881, v896, 1u32, v830, 1u32, 0u32, a2);
									if ((!v898)) {
										v902 = orr_r(v832, v829);
										(v875, v876, v877) = (v902, v887, v834);
										break 'b86;
									} else {
										if v873 {
											v905 = v836.wrapping_add(136u32);
											v907 = v62.wrapping_add(v68).wrapping_add(v830);
											core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
											v909 = (fp as u64).wrapping_add(57384);
											v910 = (((v909 as u64)) as *const u32).read_unaligned();
											v911 = (fp as u64).wrapping_add(57440);
											v912 = (((v911 as u64)) as *const u32).read_unaligned();
											v918 = v910.wrapping_add(v907.wrapping_mul(v912).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v919 = bsl_r(v829, splat(v918 as u32), v834);
											v920 = v918;
											i20af71c372384f24(cx, fp.wrapping_add(72704), v829, v54, v920);
											core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
											ie45d05a45f107587(cx, fp.wrapping_add(72704), v829, v848, 4294967295u32);
											core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
											ie8314cf9cb088f92(cx, fp.wrapping_add(72704), v829, v852);
											core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
											core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
											v928 = (fp as u64).wrapping_add(17408);
											core::ptr::copy((v860 as u64) as *const u8, (v928 as u64) as *mut u8, 64);
											v930 = i2151b14bc41cdfb5(cx, fp.wrapping_add(57344), v829, a1, v53, v905, v928, 0u32, v907, 0u32, 0u32, a2);
											if ((!v930)) {
												v934 = orr_r(v832, v829);
												(v875, v876, v877) = (v934, v887, v919);
												break 'b86;
											} else {
												(v875, v876, v877) = (v832, v887, v919);
												break 'b86;
											}
										} else {
											(v875, v876, v877) = (v832, v887, v834);
											break 'b86;
										}
									}
								} else {
									(v875, v876, v877) = (v832, v833, v834);
									break 'b86;
								}
							}
						}
						v878 = bic_r(v829, v875);
						v879 = any(&v878);
						if v879 {
							v937 = v830.wrapping_add(1u32);
							if v879 {
								if ((v937 < v58)) {
									(v829, v830, v831, v832, v833, v834) = (v878, v937, v846, v875, v876, v877);
									continue 'l62;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb3e427db1a0ef7e(cx: Cx) {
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
	i47254926cdb5d819(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

