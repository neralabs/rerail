//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3870de94e2ba62(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v114: R<1>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(36u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 36);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v56 = fla((cx.fp as u64).wrapping_add(3360), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3360)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v59 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 36);
				v60 = add64(a0, splat64(72u64 as u64));
				v62 = add64(v60, splat64(v29.wrapping_mul(8u64) as u64));
				v63 = lda_u64(v62, v36);
				v64 = lda_u32(v31, v36);
				id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v63, v64, splat(0u32 as u32), a2);
				v66 = lda_u64(v62, v36);
				v67 = lda_u32(v31, v36);
				id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v66, v67, splat(1u32 as u32), a3);
				v70 = cgt_r(v59, splat(2u32 as u32));
				v71 = and_r(v36, v70);
				v72 = any(&v71);
				if v72 {
					v80 = lda_u64(v62, v71);
					v81 = lda_u32(v31, v71);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, v80, v81, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v86 = cgt_r(v59, splat(3u32 as u32));
				v87 = and_r(v36, v86);
				v88 = any(&v87);
				if v88 {
					v90 = lda_u64(v62, v87);
					v91 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v90, v91, splat(3u32 as u32), a5);
					v93 = lda_u64(v62, v87);
					v94 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v93, v94, splat(4u32 as u32), a6);
					v96 = lda_u64(v62, v87);
					v97 = lda_u32(v31, v87);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v96, v97, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v101 = lda_u64(v62, v36);
			v102 = lda_u32(v31, v36);
			v104 = lda_u32(add64(a0, splat64(148u64 as u64)), v36);
			v106 = lda_u64(add64(v101, splat64(600u64 as u64)), v36);
			sta_u32(add64(v101, add64(v106, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 1])))), v36, v104);
			i71cade3e6c1af1eb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v101, v102, v104);
			v114 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v114, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v75 = add64(a0, splat64(v30 as u64));
	v76 = lda_u32(v75, v1);
	sta_u32(v75, v1, add_r(v76, splat(1u32 as u32)));
	return ;
}

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb6da809758cb343(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v22: R<2>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	'b3: {
		v2 = k;
		v8 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v9 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, a1, a2, false);
		v11 = fla((cx.fp as u64).wrapping_add(55296), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(55296), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v14 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v16);
		v18 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v19 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v20 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v17, v19);
		v22 = fla((cx.fp as u64).wrapping_add(38400), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(38400), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v25);
		v27 = fla((cx.fp as u64).wrapping_add(35328), 64);
		cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v29 = ld_u64(((cx.fp as u64).wrapping_add(35328)) as *const u8, iota(0), 64);
		v31 = lda_u32(add64(v29, splat64(8u64 as u64)), v2);
		v33 = cne_r(v31, splat(0u32 as u32));
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = fla((cx.fp as u64).wrapping_add(25600), 288);
			if653a2841c2ba22f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v34, v8, splat64(v26 as u64));
			v39 = fla((cx.fp as u64).wrapping_add(60416), 288);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(60416), &v34, 288);
			v41 = fla((cx.fp as u64).wrapping_add(35328), 288);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(25600), &v34, 288);
			v43 = fla((cx.fp as u64).wrapping_add(35340), 288);
			v44 = ld_u32(((cx.fp as u64).wrapping_add(35340)) as *const u8, iota(0), 288);
			v45 = fla((cx.fp as u64).wrapping_add(35352), 288);
			v46 = ld_u32(((cx.fp as u64).wrapping_add(35352)) as *const u8, iota(0), 288);
			v47 = mul_r(v44, v46);
			v48 = fla((cx.fp as u64).wrapping_add(35344), 288);
			v49 = ld_u32(((cx.fp as u64).wrapping_add(35344)) as *const u8, iota(0), 288);
			v50 = fla((cx.fp as u64).wrapping_add(35356), 288);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(35356)) as *const u8, iota(0), 288);
			v53 = add_r(v47, mul_r(v49, v51));
			v54 = fla((cx.fp as u64).wrapping_add(35348), 288);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(35348)) as *const u8, iota(0), 288);
			v56 = fla((cx.fp as u64).wrapping_add(35360), 288);
			v57 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 288);
			v60 = bsl_r(v34, add_r(v53, mul_r(v55, v57)), splat(0u32 as u32));
			v63 = v60;
			break 'b3;
		} else {
			v63 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v63;
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbb67df56b728ade(cx: Cx) {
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
	i15acdf54aed57db6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbeca374160d6f5f(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v37: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v38: u32;
	let mut v56: R<1>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					{ let i = words1(v10); stj_u32(v19, splat(v16 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v43, v33), 4);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v56 = bsl_r(v43, add_r(v33, splat(8u32 as u32)), v33);
								(v32, v33, v34) = (v43, v56, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words1(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc0e9b29c0c2895e(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64).wrapping_add(3328);
		if v15 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v8;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64).wrapping_add(3336);
		if v15 {
			v29 = v7;
			break 'b11;
		} else {
			v29 = v5;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(4096);
	core::ptr::copy((v16 as u64) as *const u8, (v31 as u64) as *mut u8, 16);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v31 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc27dfdd3150c58b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: u32;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v120: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v148: R<1>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v149: R<1>;
	let mut v201: bool;
	let mut v166: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v203: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v251: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v43 = ceq_r(v42, splat(6u32 as u32));
		v46 = orr_r(v43, ceq_r(v42, splat(8u32 as u32)));
		v47 = and_r(v6, v46);
		v48 = any(&v47);
		if v48 {
			if ((a11 != 0u64)) {
				i24940d2abdce6969(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v47, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v53, v54) = (v47, 1u32);
				break 'b5;
			} else {
				(v53, v54) = (v47, 1u32);
				break 'b5;
			}
		} else {
			(v53, v54) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v55 = bic_r(v6, v53);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v61 = a7.wrapping_add(324u64);
				v62 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v62 as u32), a8), splat(0u32 as u32))));
				v69 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v55, v66), 1);
				v71 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v73 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), v69));
				v76 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v73), 1);
				v77 = add_r(v76, splat(20u32 as u32));
				v80 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v77), 1);
				v82 = cne_r(v80, splat(0u32 as u32));
				v83 = and_r(v55, v82);
				v84 = any(&v83);
				if v84 {
					v89 = fla((cx.fp as u64).wrapping_add(10240), 288);
					if1e58b12a78778f8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v83, a0, a1, a4, a7, a8, a6);
					v91 = fla((cx.fp as u64).wrapping_add(51200), 288);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v83, 288);
					v93 = if4f03e3ad64f94dc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v83, v89, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v94 = bsl_r(v83, v93, splat(v54 as u32));
					v95 = orr_r(v53, v83);
					(v98, v99) = (v95, v94);
					break 'b11;
				} else {
					(v98, v99) = (v53, splat(v54 as u32));
					break 'b11;
				}
			}
			v100 = bic_r(v55, v98);
			v101 = any(&v100);
			if v101 {
				'b16: {
					v103 = (((v61 as u64)) as *const u32).read_unaligned();
					v107 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v103 as u32), a8), splat(1u32 as u32))));
					v110 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v100, v107), 1);
					v111 = fla((cx.fp as u64).wrapping_add(19712), 176);
					v112 = fla((cx.fp as u64).wrapping_add(25344), 176);
					ie8de01535276ab84(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, a0, a2, v110, a3, v39);
					v114 = fla((cx.fp as u64).wrapping_add(51200), 176);
					cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v100, 176);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(25344), &v100, 176);
					v120 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v110), splat(0u32 as u32))));
					v123 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v100, v120), 1);
					v124 = v123;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v101 {
								'b30: {
									if ((a10 == 3u32)) {
										v184 = ie7dc15fdce08e6f1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9);
										v185 = lo::<1, 2>(v184);
										v187 = lo::<1, 2>(shr64(v184, (32u64 as u32) % 64));
										v188 = i571d31942ba43ea3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, v111, v187, v185);
										(v197, v198, v199, v200) = (v100, v188, splat(if false { u32::MAX } else { 0 }), v20);
										'l29: loop {
											'b42: {
												v201 = any(&v197);
												if v201 {
													v206 = cne_r(v198, splat(4294967295u32 as u32));
													v207 = and_r(v197, v206);
													v208 = any(&v207);
													if v208 {
														v211 = i8df1595bc1448484(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v207, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9, v198);
														v212 = v211;
														v213 = and_r(v207, v212);
														v214 = bsl_r(v213, splat(if true { u32::MAX } else { 0 }), v199);
														v215 = orr_r(v200, v213);
														v216 = bic_r(v207, v215);
														v217 = bic_r(v216, v98);
														v218 = any(&v217);
														if v218 {
															v221 = i07d210eb5db49e3c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v217, v111, v187, v185, v198);
															v222 = bsl_r(v217, v221, v198);
															(v197, v198, v199, v200) = (v217, v222, v214, v215);
															continue 'l29;
														} else {
															v203 = v214;
															break 'b42;
														}
													} else {
														v203 = v199;
														break 'b42;
													}
												} else {
													v203 = v199;
													break 'b42;
												}
											}
											if v101 {
												v225 = and_r(v203, splat(1));
												v226 = add_r(a9, splat(12u32 as u32));
												v229 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v100, v226), 1);
												v235 = cne_r(v225, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v236 = bic_r(v100, v235);
												v237 = bsl_r(v236, splat(0u32 as u32), splat(1u32 as u32));
												v195 = v237;
												break 'b30;
											} else {
												v195 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v190 = i399c2a7bdae12a43(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9);
										v191 = v190;
										v192 = bic_r(v100, v191);
										v193 = bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32));
										v195 = v193;
										break 'b30;
									}
								}
								if v101 {
									'b52: {
										v240 = ceq_r(v195, splat(1u32 as u32));
										v243 = and_r(v240, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v244 = and_r(v100, v243);
										v245 = any(&v244);
										if v245 {
											i24940d2abdce6969(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v244, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v251 = bsl_r(v100, v195, v99);
									v87 = v251;
									break 'b10;
								} else {
									v87 = v99;
									break 'b10;
								}
							} else {
								v87 = v99;
								break 'b10;
							}
						}
					}
				}
				v128 = add_r(a9, splat(24u32 as u32));
				v131 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v100, v128), 1);
				v132 = ie7dc15fdce08e6f1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9);
				v133 = lo::<1, 2>(v132);
				v135 = lo::<1, 2>(shr64(v132, (32u64 as u32) % 64));
				v136 = i571d31942ba43ea3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, v111, v135, v133);
				(v143, v144, v145) = (v100, v136, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v146 = any(&v143);
						if v146 {
							v152 = cne_r(v144, splat(4294967295u32 as u32));
							v153 = and_r(v143, v152);
							v154 = any(&v153);
							if v154 {
								'b39: {
									v157 = i8df1595bc1448484(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v153, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9, v144);
									v158 = v157;
									v159 = and_r(v153, v158);
									v160 = any(&v159);
									if v160 {
										'b45: {
											if ((a11 != 0u64)) {
												i351e7bca22f26148(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v159, a7, a8, a11, add_r(a12, v145), (1i64 as i32), v131, v144);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v175 = bsl_r(v159, add_r(v145, splat(1u32 as u32)), v145);
										v166 = v175;
										break 'b39;
									} else {
										v166 = v145;
										break 'b39;
									}
								}
								v167 = bic_r(v153, v98);
								v168 = any(&v167);
								if v168 {
									v177 = i07d210eb5db49e3c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v111, v135, v133, v144);
									v178 = bsl_r(v167, v177, v144);
									(v143, v144, v145) = (v167, v178, v166);
									continue 'l19;
								} else {
									v148 = v166;
									break 'b28;
								}
							} else {
								v148 = v145;
								break 'b28;
							}
						} else {
							v148 = v145;
							break 'b28;
						}
					}
					v149 = bsl_r(v100, v148, v99);
					v87 = v149;
					break 'b10;
				}
			} else {
				v87 = v99;
				break 'b10;
			}
		} else {
			v87 = splat(v54 as u32);
			break 'b10;
		}
	}
	return v87;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc4e81df59fc8df8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = i9604a50aa2747c1b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i624e293a2f5d9c28(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc5f519fc5b35faa(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v13: R<1>;
	let mut v33: u64;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v282: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v284: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v335: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v387: R<1>;
	let mut v560: bool;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v394: bool;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v542: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v402: u32;
	let mut v403: R<2>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v435: R<1>;
	let mut v452: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<2>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v479: R<1>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v538: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v500: R<2>;
	let mut v523: R<2>;
	let mut v524: u32;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v501: R<2>;
	let mut v502: u32;
	let mut v503: R<2>;
	let mut v510: R<1>;
	let mut v514: R<1>;
	let mut v534: R<1>;
	v13 = k;
	v33 = 0u64;
	v44 = (l64(a0)[first(&v13) & 7] as u64);
	v46 = eq64(a0, splat64(v44 as u64));
	v47 = bic_r(v13, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla((cx.fp as u64).wrapping_add(512), 80);
			v51 = fla((cx.fp as u64).wrapping_add(3072), 80);
			if v48 {
				if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v56 = fla((cx.fp as u64).wrapping_add(17408), 80);
				cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
				break 'b5;
			} else {
				ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v44, a1);
				v60 = fla((cx.fp as u64).wrapping_add(17408), 80);
				cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
				break 'b5;
			}
		}
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v13, 80);
		sta_u32(add64(a0, splat64(312u64 as u64)), v13, a1);
		v68 = add64(a0, splat64(316u64 as u64));
		v69 = fla((cx.fp as u64).wrapping_add(564), 80);
		v70 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
		sta_u32(v68, v13, v70);
		v72 = add64(a0, splat64(328u64 as u64));
		v73 = fla((cx.fp as u64).wrapping_add(556), 80);
		v74 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		sta_u32(v72, v13, v74);
		v76 = add64(a0, splat64(332u64 as u64));
		v77 = fla((cx.fp as u64).wrapping_add(560), 80);
		v78 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		sta_u32(v76, v13, v78);
		v80 = add64(a0, splat64(320u64 as u64));
		sta_u32(v80, v13, splat(2u32 as u32));
		v82 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		v83 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		v84 = ceq_r(v82, v83);
		v85 = v84;
		v86 = bic_r(v13, v85);
		v87 = add64(a0, splat64(304u64 as u64));
		v88 = lda_u32(v87, v86);
		v89 = ceq_r(v88, splat(0u32 as u32));
		v90 = v89;
		v91 = and_r(v86, v90);
		v93 = lda_u32(add64(a0, splat64(352u64 as u64)), v91);
		v97 = orr_r(v84, and_r(v89, ceq_r(v93, splat(4294967295u32 as u32))));
		v98 = and_r(v13, v97);
		v99 = bic_r(v13, v98);
		v100 = any(&v99);
		if v100 {
			'b12: {
				v102 = fla((cx.fp as u64).wrapping_add(576), 80);
				v103 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v104 = v103;
				v105 = and_r(v99, v104);
				v106 = any(&v105);
				if v106 {
					v109 = lda_u32(v87, v105);
					v111 = ceq_r(v109, splat(0u32 as u32));
					v112 = and_r(v105, v111);
					v113 = orr_r(v98, v112);
					v114 = bic_r(v105, v113);
					v115 = any(&v114);
					if v115 {
						'b17: {
							v122 = add64(a0, splat64(280u64 as u64));
							v123 = lda_u64(v122, v114);
							v128 = clt_r(and_r((lo::<1, 2>(shr64(v123, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
							v129 = and_r(v114, v128);
							v130 = bic_r(v114, v128);
							v131 = any(&v129);
							if v131 {
								v134 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
								v135 = lda_u64(v122, v129);
								v143 = lda_u64(add64(v134, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v135, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v129);
								v146 = v143;
								break 'b17;
							} else {
								v146 = splat64(v33 as u64);
								break 'b17;
							}
						}
						v147 = bsl_w(v130, splat64(0u64 as u64), v146);
						v149 = eq64(v147, splat64(0u64 as u64));
						v150 = and_r(v114, v149);
						v151 = orr_r(v113, v150);
						v152 = bic_r(v114, v151);
						v153 = any(&v152);
						if v153 {
							v155 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v157 = lda_u32(add64(v155, splat64(632u64 as u64)), v152);
							sta_u32(v80, v152, splat(3u32 as u32));
							v159 = add64(a0, splat64(344u64 as u64));
							v161 = v147;
							sta_u64(v159, v152, mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v157, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
							v170 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v171 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v152, a0, 0u32);
							v184 = lda_u32(add64(v170, add64(v147, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v171, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v157)), R([vdupq_n_u32(0); 1])))), v152);
							sta_u32(v72, v152, v184);
							sta_u32(v76, v152, splat(0u32 as u32));
							v187 = orr_r(v151, v152);
							v118 = v187;
							break 'b12;
						} else {
							v118 = v151;
							break 'b12;
						}
					} else {
						v118 = v113;
						break 'b12;
					}
				} else {
					v118 = v98;
					break 'b12;
				}
			}
			v119 = bic_r(v99, v118);
			v120 = any(&v119);
			if v120 {
				'b22: {
					v190 = lda_u32(v87, v119);
					v191 = cne_r(v190, splat(0u32 as u32));
					v192 = v191;
					v193 = and_r(v119, v192);
					v194 = any(&v193);
					if v194 {
						v197 = i822007044823e84f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v193, a0, a1);
						v199 = bsl_r(v193, ceq_r(v197, R([vdupq_n_u32(0); 1])), v191);
						v202 = v199;
						break 'b22;
					} else {
						v202 = v191;
						break 'b22;
					}
				}
				'b25: {
					v203 = v202;
					v204 = and_r(v119, v203);
					v205 = any(&v204);
					if v205 {
						v207 = lda_u32(v72, v204);
						sta_u32(v76, v204, v207);
						v209 = orr_r(v118, v204);
						v212 = v209;
						break 'b25;
					} else {
						v212 = v118;
						break 'b25;
					}
				}
				v213 = bic_r(v119, v212);
				v214 = any(&v213);
				if v214 {
					v216 = ibb0f333e1aa561c9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v213, a0, v50);
					v217 = v216;
					v218 = and_r(v213, v217);
					v219 = orr_r(v212, v218);
					v220 = bic_r(v213, v219);
					v221 = any(&v220);
					if v221 {
						v224 = lda_u32(v87, v220);
						v226 = ceq_r(v224, splat(0u32 as u32));
						v227 = and_r(v220, v226);
						v228 = orr_r(v219, v227);
						v229 = bic_r(v220, v228);
						v230 = any(&v229);
						if v230 {
							(v235, v236) = (v229, splat(0u32 as u32));
							'l32: loop {
								'b37: {
									v237 = any(&v235);
									if v237 {
										'b38: {
											v239 = lda_u32(v87, v235);
											v240 = clt_r(v236, v239);
											v241 = v240;
											v242 = and_r(v235, v241);
											v243 = fla((cx.fp as u64).wrapping_add(568), 80);
											v244 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
											v246 = and_r(v240, clt_r(v236, v244));
											v247 = v246;
											v248 = and_r(v235, v247);
											v249 = any(&v248);
											if v249 {
												v252 = fla((cx.fp as u64).wrapping_add(536), 80);
												v253 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
												v256 = lda_u8(add64(v253, cat_w(v236, R([vdupq_n_u32(0); 1]))), v248);
												v257 = v256;
												v259 = lda_u64(add64(a0, splat64(280u64 as u64)), v248);
												v266 = bsl_r(v248, ceq_r(v257, and_r((lo::<1, 2>(shrv64(v259, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v236), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v246);
												v269 = v266;
												break 'b38;
											} else {
												v269 = v246;
												break 'b38;
											}
										}
										v270 = v269;
										v271 = and_r(v235, v270);
										v272 = any(&v271);
										if v272 {
											v275 = bsl_r(v271, add_r(v236, splat(1u32 as u32)), v236);
											v276 = bic_r(v271, v228);
											(v235, v236) = (v276, v275);
											continue 'l32;
										} else {
											(v279, v280, v281) = (v229, splat(0u32 as u32), v228);
											break 'b37;
										}
									} else {
										(v279, v280, v281) = (v229, splat(0u32 as u32), v228);
										break 'b37;
									}
								}
								'l37: loop {
									'b45: {
										v282 = any(&v279);
										if v282 {
											v288 = clt_r(v280, splat(2u32 as u32));
											v289 = v288;
											v290 = and_r(v279, v289);
											v291 = lda_u32(v87, v290);
											v294 = and_r(v288, clt_r(v236, v291));
											v295 = and_r(v279, v294);
											v296 = any(&v295);
											if v296 {
												'b52: {
													v299 = ceq_r(v280, splat(1u32 as u32));
													v300 = v299;
													v301 = and_r(v295, v300);
													v302 = lda_u32(v87, v301);
													v304 = and_r(v299, ceq_r(v302, splat(1u32 as u32)));
													v305 = v304;
													v306 = and_r(v295, v305);
													v307 = fla((cx.fp as u64).wrapping_add(544), 80);
													v308 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
													v310 = and_r(v304, ne64(v308, splat64(0u64 as u64)));
													v311 = v310;
													v312 = and_r(v295, v311);
													v313 = fla((cx.fp as u64).wrapping_add(552), 80);
													v314 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
													v317 = and_r(v310, cne_r(v314, splat(2u32 as u32)));
													v318 = and_r(v295, v317);
													v319 = any(&v318);
													if v319 {
														v322 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
														v324 = lda_u64(add64(a0, splat64(280u64 as u64)), v318);
														v328 = i5296aa4eb0c132ee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v318, v322, and_r((lo::<1, 2>(shr64(v324, (0u64 as u32) % 64))), splat(15u32 as u32)));
														v330 = ne64(v328, splat64(0u64 as u64));
														v331 = and_r(v318, v330);
														v332 = any(&v331);
														if v332 {
															'b60: {
																v339 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v340 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, a0, 0u32);
																v341 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v342 = (l64(v328)[first(&v331) & 7] as u64);
																v344 = eq64(v328, splat64(v342 as u64));
																v345 = bic_r(v331, v344);
																v346 = any(&v345);
																if v346 {
																	i24b9d1c835c8b5d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, v328, v340);
																	v350 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v331, 8);
																	break 'b60;
																} else {
																	i376bdd880cde7963(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, v342, v340);
																	v354 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v331, 8);
																	break 'b60;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v331, 8);
															sta_u32(v80, v331, splat(5u32 as u32));
															v359 = add64(a0, splat64(340u64 as u64));
															v361 = add64(v328, splat64(136u64 as u64));
															v362 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
															v364 = sub64(v361, v362);
															sta_u32(v359, v331, (lo::<1, 2>(({ let w0 = l64(v364); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
															v368 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															sta_u32(v72, v331, v368);
															v370 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v371 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															sta_u32(v76, v331, v371);
															v373 = orr_r(v281, v331);
															v335 = v373;
															break 'b52;
														} else {
															v335 = v281;
															break 'b52;
														}
													} else {
														v335 = v281;
														break 'b52;
													}
												}
												'b62: {
													v336 = bic_r(v295, v335);
													v337 = any(&v336);
													if v337 {
														v375 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v336, 80);
														v377 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v378 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v379 = v378;
														v380 = bic_r(v336, v379);
														v381 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v383 = lda_u32(add64(v381, splat64(36u64 as u64)), v380);
														v384 = bsl_r(v380, v383, splat(0u32 as u32));
														(v391, v392, v393) = (v336, splat(0u32 as u32), v335);
														'l61: loop {
															v394 = any(&v391);
															if v394 {
																v397 = clt_r(v392, v384);
																v398 = and_r(v391, v397);
																v399 = any(&v398);
																if v399 {
																	v402 = (words1(v392)[first(&v398) & 7] as u32);
																	v403 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v398, v50, v402);
																	v405 = lda_u32(add64(v403, splat64(0u64 as u64)), v398);
																	v407 = lda_u32(add64(v403, splat64(4u64 as u64)), v398);
																	v409 = ceq_r(v280, splat(0u32 as u32));
																	v410 = and_r(v398, v409);
																	v411 = bic_r(v398, v409);
																	v412 = ceq_r(v407, splat(2u32 as u32));
																	v413 = v412;
																	v414 = and_r(v410, v413);
																	v415 = lda_u32(v87, v414);
																	v418 = and_r(and_r(v412, cge_r(v405, v415)), splat(1));
																	v419 = ceq_r(v407, splat(0u32 as u32));
																	v420 = v419;
																	v421 = and_r(v411, v420);
																	v422 = lda_u32(v87, v421);
																	v427 = cne_r(bsl_r(v411, and_r(and_r(v419, ceq_r(v405, v422)), splat(1)), v418), R([vdupq_n_u32(0); 1]));
																	(v430, v431, v432) = (v398, splat(0u32 as u32), v427);
																	'l74: loop {
																		'b79: {
																			v433 = any(&v430);
																			if v433 {
																				v444 = lda_u32(v87, v430);
																				v447 = and_r(clt_r(v431, v444), v432);
																				v448 = and_r(v430, v447);
																				v449 = any(&v448);
																				if v449 {
																					v452 = add64(v403, splat64(8u64 as u64));
																					v456 = lda_u16(add64(v452, cat_w(mul_r(splat(2u32 as u32), v431), R([vdupq_n_u32(0); 1]))), v448);
																					v457 = v456;
																					v459 = lda_u64(add64(a0, splat64(280u64 as u64)), v448);
																					v466 = bsl_r(v448, ceq_r(v457, and_r((lo::<1, 2>(shrv64(v459, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v431), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v432);
																					v467 = bic_r(v448, v393);
																					v468 = any(&v467);
																					if v468 {
																						v472 = bsl_r(v467, add_r(v431, splat(1u32 as u32)), v431);
																						(v430, v431, v432) = (v467, v472, v466);
																						continue 'l74;
																					} else {
																						v435 = v466;
																						break 'b79;
																					}
																				} else {
																					v435 = v432;
																					break 'b79;
																				}
																			} else {
																				v435 = v432;
																				break 'b79;
																			}
																		}
																		'b86: {
																			v436 = bic_r(v398, v393);
																			v438 = ceq_r(v435, R([vdupq_n_u32(0); 1]));
																			v439 = and_r(v436, v438);
																			v440 = bic_r(v436, v439);
																			v441 = bic_r(v440, v393);
																			v442 = any(&v441);
																			if v442 {
																				'b87: {
																					v475 = and_r(v441, v409);
																					v476 = any(&v475);
																					if v476 {
																						sta_u32(v80, v475, splat(4u32 as u32));
																						i2c7007aee2417bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v475, a0, v403);
																						v485 = orr_r(v393, v475);
																						v488 = v485;
																						break 'b87;
																					} else {
																						v488 = v393;
																						break 'b87;
																					}
																				}
																				v489 = bic_r(v441, v439);
																				v490 = bic_r(v489, v488);
																				v491 = any(&v490);
																				if v491 {
																					(v495, v496, v497) = (v490, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																					'l92: loop {
																						'b97: {
																							v498 = any(&v495);
																							if v498 {
																								v516 = lda_u32(v87, v495);
																								v518 = clt_r(v496, v516);
																								v519 = and_r(v495, v518);
																								v520 = any(&v519);
																								if v520 {
																									v523 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																									v524 = (words1(v496)[first(&v519) & 7] as u32);
																									v525 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v519, a0, v524);
																									v527 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v519, v523, 0u32, v497, v525);
																									v528 = bsl_w(v519, v527, v497);
																									v529 = bic_r(v519, v488);
																									v530 = any(&v529);
																									if v530 {
																										v534 = bsl_r(v529, add_r(v496, splat(1u32 as u32)), v496);
																										(v495, v496, v497) = (v529, v534, v528);
																										continue 'l92;
																									} else {
																										v500 = v528;
																										break 'b97;
																									}
																								} else {
																									v500 = v497;
																									break 'b97;
																								}
																							} else {
																								v500 = v497;
																								break 'b97;
																							}
																						}
																						v501 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																						v502 = (words1(v392)[first(&v490) & 7] as u32);
																						v503 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v490, v501, 0u32, v502, v500);
																						sta_u32(v80, v490, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v490, v392);
																						sta_u32(v72, v490, (lo::<1, 2>(shr64(v503, (32u64 as u32) % 64))));
																						v510 = lda_u32(v72, v490);
																						sta_u32(v76, v490, add_r(v510, (lo::<1, 2>(v503))));
																						v514 = orr_r(v488, v490);
																						v479 = v514;
																						break 'b86;
																					}
																				} else {
																					v479 = v488;
																					break 'b86;
																				}
																			} else {
																				v479 = v393;
																				break 'b86;
																			}
																		}
																		v480 = bic_r(v398, v479);
																		v481 = any(&v480);
																		if v481 {
																			v538 = bsl_r(v480, add_r(v392, splat(1u32 as u32)), v392);
																			(v391, v392, v393) = (v480, v538, v479);
																			continue 'l61;
																		} else {
																			v387 = v479;
																			break 'b62;
																		}
																	}
																} else {
																	v387 = v393;
																	break 'b62;
																}
															} else {
																v387 = v393;
																break 'b62;
															}
														}
													} else {
														v387 = v335;
														break 'b62;
													}
												}
												v388 = bic_r(v295, v387);
												v389 = any(&v388);
												if v389 {
													v542 = bsl_r(v388, add_r(v280, splat(1u32 as u32)), v280);
													(v279, v280, v281) = (v388, v542, v387);
													continue 'l37;
												} else {
													v284 = v387;
													break 'b45;
												}
											} else {
												v284 = v281;
												break 'b45;
											}
										} else {
											v284 = v281;
											break 'b45;
										}
									}
									v285 = bic_r(v229, v284);
									v286 = any(&v285);
									if v286 {
										v546 = ceq_r(v236, splat(0u32 as u32));
										v547 = and_r(v285, v546);
										v548 = orr_r(v284, v547);
										v549 = bic_r(v285, v548);
										v550 = any(&v549);
										if v550 {
											v553 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
											v554 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
											(v557, v558, v559) = (v549, v553, v554);
											'l59: loop {
												'b71: {
													v560 = any(&v557);
													if v560 {
														v568 = clt_r(v558, v559);
														v569 = and_r(v557, v568);
														v570 = any(&v569);
														if v570 {
															v574 = R(core::array::from_fn(|r| vshlq_u32(add_r(v558, v559).0[r], vdupq_n_s32(-1))));
															v575 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v569, a0, v50, v574, v236);
															v577 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v575.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v578 = and_r(v569, v577);
															v579 = bic_r(v569, v577);
															v581 = bsl_r(v578, add_r(v574, splat(1u32 as u32)), v558);
															v582 = bsl_r(v579, v574, v559);
															v583 = bic_r(v569, v548);
															(v557, v558, v559) = (v583, v581, v582);
															continue 'l59;
														} else {
															break 'b71;
														}
													} else {
														break 'b71;
													}
												}
												sta_u32(v80, v549, splat(0u32 as u32));
												sta_u32(add64(a0, splat64(336u64 as u64)), v549, v236);
												sta_u32(v72, v549, v558);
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
			return ;
		}
	} else {
		iad20b9095610d7df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, v44, a1);
		return ;
	}
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc6120179579f1c9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i079edefe1f543b01(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ix_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc86caf6d0145066(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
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
	let mut v44: u64;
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
		v8 = fla((cx.fp as u64).wrapping_add(7168), 480);
		v9 = fla((cx.fp as u64).wrapping_add(22528), 216);
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0);
			v17 = fla((cx.fp as u64).wrapping_add(68608), 216);
			cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		} else {
			i10488b961259541b(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v10);
			v21 = (cx.fp as u64).wrapping_add(68608);
			cpy(at((cx.fp as u64).wrapping_add(22528), iota(0), 216), [(v21 as u64); 8], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64).wrapping_add(7168), iota(0), 480), at((cx.fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v25 = fla((cx.fp as u64).wrapping_add(7384), 480);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words1(iota(0)); stj_u32(v1, (lo::<1, 2>(v27)), |j| (((cx.fp as u64).wrapping_add(7384)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla((cx.fp as u64).wrapping_add(29440), 248);
		v32 = (l64(a1)[first(&v1) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			i72fb49bcbbd1279e(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0, a1);
			v40 = fla((cx.fp as u64).wrapping_add(70144), 248);
			cpyb((cx.fp as u64).wrapping_add(29440), (cx.fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		} else {
			ib7a0613eb14068d4(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v10, v32);
			v44 = (cx.fp as u64).wrapping_add(70144);
			cpy(at((cx.fp as u64).wrapping_add(29440), iota(0), 248), [(v44 as u64); 8], &v1, 248);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((cx.fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v48 = fla((cx.fp as u64).wrapping_add(7388), 480);
	v49 = i4f569fe8415ca00c(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v30);
	{ let i = words1(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64).wrapping_add(7388)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(7392), 480);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(7384)) as *const u8, iota(0), 480);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(7392)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(7396), 480);
	{ let i = words1(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(7396)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64).wrapping_add(7396)) as *const u8, iota(0), 480);
				v68 = ld_u32(((cx.fp as u64).wrapping_add(7388)) as *const u8, iota(0), 480);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64).wrapping_add(7396)) as *const u8, iota(0), 480);
					{ let i = words1(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7396)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla((cx.fp as u64).wrapping_add(37376), 480);
		cpyb((cx.fp as u64).wrapping_add(37376), (cx.fp as u64).wrapping_add(7168), &v1, 480);
		return ;
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc950a134fe4c5f2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla((cx.fp as u64).wrapping_add(6912), 368);
	v10 = (cx.fp as u64).wrapping_add(18688);
	i3f3273e98468bac1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64).wrapping_add(60416);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 368);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 368), [(v10 as u64); 8], &v1, 368);
	v15 = fla((cx.fp as u64).wrapping_add(7216), 368);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7192), 368);
	v18 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7176), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(7184), 368);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(30720), 368);
	cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibca6ea9c43aae223(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcc3d580e5830164(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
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
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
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
			v44 = i51dc0310bcfc1abc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, add_r(splat(v22 as u32), a2), v24);
			v48 = v44;
			break 'b3;
		} else {
			if ((v20 == 1u32)) {
				v54 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), add_r(splat(v32.wrapping_add(v26).wrapping_mul(v34) as u32), a2)));
				v57 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v54), 1);
				v58 = bsl_r(v0, { let w0 = words1(v57); let w1 = words1(splat(v34 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
				v59 = ie551b4236eed92d2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v36, v26);
				v60 = i51dc0310bcfc1abc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v58, v59);
				v48 = v60;
				break 'b3;
			} else {
				if ((v20 == 2u32)) {
					v68 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), add_r(splat(v32.wrapping_add(v26).wrapping_mul(v34) as u32), a2)));
					v71 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v68), 1);
					v73 = cat_w(bsl_r(v0, { let w0 = words1(v71); let w1 = words1(splat(v34 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1]));
					v48 = v73;
					break 'b3;
				} else {
					if ((v20 == 3u32)) {
						v80 = add_r(splat(v38 as u32), mul_r(splat(8u32 as u32), add_r(splat(v26.wrapping_mul(v34) as u32), a2)));
						v83 = ld_u64((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v80), 1);
						v48 = v83;
						break 'b3;
					} else {
						v89 = add_r(splat(v40 as u32), mul_r(splat(4u32 as u32), add_r(splat(v26.wrapping_mul(v34.wrapping_add(1u32)) as u32), a2)));
						v92 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v89), 1);
						v93 = cat_w(v92, R([vdupq_n_u32(0); 1]));
						v48 = v93;
						break 'b3;
					}
				}
			}
		}
	}
	return v48;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcd5016a6f11d75e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v59: R<1>;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v14 = (l64(a0)[first(&v3) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(v26, a2);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							v46 = and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v26), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
							v47 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v38, a0, a3, v46);
							v48 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v38, a0, a4, v46);
							v50 = ne64(v47, v48);
							v51 = and_r(v38, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v27);
							v53 = orr_r(v28, v51);
							v54 = bic_r(v38, v53);
							v55 = any(&v54);
							if v55 {
								v59 = bsl_r(v54, add_r(v26, splat(1u32 as u32)), v26);
								(v25, v26, v27, v28) = (v54, v59, v52, v53);
								continue 'l3;
							} else {
								(v31, v32) = (v53, v52);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v3, v31);
				v34 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v21 = i927634c4d5e1c461(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3, a4);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibce7b39e54e198af(cx: Cx) {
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
	i2f4e4fac0c259e26(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_sketch_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcee827424888496(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v121 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v126 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v127 = v65.wrapping_add(4u64);
			v128 = (((v127 as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v128);
			v130 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v132 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v129, v131);
			v134 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v127 as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v137);
			v140 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v140);
			i499d6cb98aa423ef(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v120, v138, v141, v77, a30, a31, a27, a28, v76);
			return ;
		}
	}
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcf05bb87e44a26c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i11e64e14383559cc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ib5c69b6b3f6d8680(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = iee6163a1869e7e0c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd3d8d26d87ff904(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	'b5: {
		v6 = k;
		v15 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v16 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a1, a2, false);
		v18 = fla((cx.fp as u64).wrapping_add(60416), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(60416), &v6, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v6, 216);
		v21 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v23);
		v25 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v26 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v27 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v24, v26);
		v29 = fla((cx.fp as u64).wrapping_add(43520), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43520), &v6, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v6, 64);
		v32 = (((v22 as u64)) as *const u32).read_unaligned();
		v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v32);
		v34 = fla((cx.fp as u64).wrapping_add(40448), 64);
		cpyb((cx.fp as u64).wrapping_add(40448), (cx.fp as u64).wrapping_add(21248), &v6, 64);
		v36 = ld_u64(((cx.fp as u64).wrapping_add(40448)) as *const u8, iota(0), 64);
		v38 = lda_u32(add64(v36, splat64(8u64 as u64)), v6);
		v40 = cne_r(v38, splat(0u32 as u32));
		v41 = and_r(v6, v40);
		v42 = bic_r(v6, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64).wrapping_add(40448), (cx.fp as u64).wrapping_add(21248), &v42, 64);
				v47 = ld_u64(((cx.fp as u64).wrapping_add(40448)) as *const u8, iota(0), 64);
				v49 = lda_u32(add64(v47, splat64(0u64 as u64)), v42);
				v50 = add64(v45, splat64(24u64 as u64));
				v51 = lda_u32(v50, v42);
				v53 = cge_r(v51, v49);
				v54 = and_r(v42, v53);
				v55 = bic_r(v42, v54);
				v56 = any(&v55);
				if v56 {
					v61 = mul_r(splat(16u32 as u32), v51);
					sta_u32(v50, v55, v61);
					v63 = add64(v45, splat64(28u64 as u64));
					v64 = lda_u32(v63, v55);
					sta_u32(v63, v55, eor_r(v64, splat(1u32 as u32)));
					v68 = bsl_r(v55, clt_r(v61, v49), splat(if false { u32::MAX } else { 0 }));
					v71 = v68;
					break 'b6;
				} else {
					v71 = splat(if false { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v72 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
				v73 = fla((cx.fp as u64).wrapping_add(26112), 216);
				if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v42, v15);
				v75 = fla((cx.fp as u64).wrapping_add(56320), 216);
				cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(56320), &v42, 216);
				v77 = ld_u32(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 216);
				v78 = fla((cx.fp as u64).wrapping_add(33024), 216);
				if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v42, v15);
				cpyb((cx.fp as u64).wrapping_add(33024), (cx.fp as u64).wrapping_add(56320), &v42, 216);
				v82 = ld_u32(((cx.fp as u64).wrapping_add(33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v83 = add_r(v77, v82);
				cpyb((cx.fp as u64).wrapping_add(40448), (cx.fp as u64).wrapping_add(21248), &v42, 64);
				v85 = ld_u64(((cx.fp as u64).wrapping_add(40448)) as *const u8, iota(0), 64);
				v87 = lda_u32(add64(v85, splat64(4u64 as u64)), v42);
				v88 = mul_r(v83, v87);
				v89 = add64(v72, splat64(32u64 as u64));
				v90 = lda_u32(v89, v42);
				v92 = cge_r(v90, v88);
				v93 = and_r(v42, v92);
				v94 = bic_r(v42, v93);
				v95 = any(&v94);
				if v95 {
					v97 = mul_r(splat(16u32 as u32), v90);
					sta_u32(v89, v94, v97);
					v99 = add64(v72, splat64(36u64 as u64));
					v100 = lda_u32(v99, v94);
					sta_u32(v99, v94, eor_r(v100, splat(1u32 as u32)));
					v104 = bsl_r(v94, clt_r(v97, v88), splat(if false { u32::MAX } else { 0 }));
					v107 = v104;
					break 'b9;
				} else {
					v107 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			v109 = bsl_r(v42, orr_r(v71, v107), splat(if false { u32::MAX } else { 0 }));
			v59 = v109;
			break 'b5;
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v59;
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd4a9e03143677a7(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i0cabc016beafb3c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ch_sk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd57bf154af6778e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v6, a1);
	v8 = fla((cx.fp as u64).wrapping_add(14080), 80);
	ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v7);
	v10 = fla((cx.fp as u64).wrapping_add(26112), 80);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
	v12 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v8, a1, splat(2u32 as u32));
	return v12;
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdee9a24f20e7951(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v159: u32;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v197: u32;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v208: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v193: R<1>;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v214: u32;
	let mut v219: u64;
	let mut v220: bool;
	let mut v229: u64;
	let mut v230: bool;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v265: u64;
	let mut v266: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v295: u32;
	let mut v299: R<1>;
	let mut v301: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v310: bool;
	let mut v327: R<1>;
	let mut v312: u32;
	let mut v316: R<1>;
	let mut v318: R<2>;
	let mut v323: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146) = (v125, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v147 = any(&v143);
						if v147 {
							v153 = clt_r(v144, splat(v136 as u32));
							v154 = and_r(v143, v153);
							v155 = any(&v154);
							if v155 {
								'b23: {
									v159 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v144), splat(3u32 as u32))));
									v166 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v154, v163), 1);
									v169 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
									v170 = and_r(v154, v169);
									v171 = bic_r(v154, v170);
									v172 = bic_r(v171, v124);
									v173 = any(&v172);
									if v173 {
										v176 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, v131, v134, v144, v140);
										v177 = v176;
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v177);
										v180 = and_r(v166, splat(268435455u32 as u32));
										v182 = bsl_r(v178, add_r(v145, v180), v145);
										v184 = bsl_r(v179, add_r(v146, v180), v146);
										(v187, v188) = (v182, v184);
										break 'b23;
									} else {
										(v187, v188) = (v145, v146);
										break 'b23;
									}
								}
								v189 = bic_r(v154, v124);
								v190 = any(&v189);
								if v190 {
									v193 = bsl_r(v189, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146) = (v189, v193, v187, v188);
									continue 'l13;
								} else {
									(v149, v150) = (v188, v187);
									break 'b18;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b18;
							}
						} else {
							(v149, v150) = (v146, v145);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v197 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v197 != 0u32)) {
								v208 = 0u32;
								break 'b28;
							} else {
								v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v203);
								v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v208 = v206;
								break 'b28;
							}
						}
						v209 = v76.wrapping_add(28u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v210);
						v213 = (((v211.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v214 = 4u32.wrapping_mul(v139);
						v219 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v214 as u32), add_r(splat(v208 as u32), v149))), R([vdupq_n_u32(0); 1])))[first(&v125) & 7] as u64);
						v220 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v219);
						if ((!v220)) {
							return ;
						} else {
							if v126 {
								v229 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v214 as u32), add_r(splat(v213 as u32), v150))), R([vdupq_n_u32(0); 1])))[first(&v125) & 7] as u64);
								v230 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v229);
								if ((!v230)) {
									return ;
								} else {
									if v126 {
										v237 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v238 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v237);
										i8022ca29781da97b(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v238, v136, v140, 5u32);
										v241 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										v243 = (((v209 as u64)) as *const u32).read_unaligned();
										v244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v243);
										v246 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										(v250, v251, v252, v253) = (v125, splat(0u32 as u32), splat(v213 as u32), splat(v208 as u32));
										'l37: loop {
											'b42: {
												v254 = any(&v250);
												if v254 {
													v260 = clt_r(v251, splat(v136 as u32));
													v261 = and_r(v250, v260);
													v262 = any(&v261);
													if v262 {
														'b49: {
															v265 = v134.wrapping_add(324u64);
															v266 = (((v265 as u64)) as *const u32).read_unaligned();
															v270 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v266 as u32), v251), splat(3u32 as u32))));
															v273 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v261, v270), 1);
															v276 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v273.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
															v277 = and_r(v261, v276);
															v278 = bic_r(v261, v277);
															v279 = bic_r(v278, v124);
															v280 = any(&v279);
															if v280 {
																'b50: {
																	v283 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v279, v131, v134, v251, v140);
																	v284 = v283;
																	v285 = and_r(v279, v284);
																	v286 = bic_r(v279, v284);
																	v287 = any(&v285);
																	if v287 {
																		v295 = (((v265 as u64)) as *const u32).read_unaligned();
																		v299 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v295 as u32), v251), splat(3u32 as u32))));
																		v301 = add64(splat64(v134 as u64), cat_w(v299, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v299); stj_u32(v285, orr_r(splat(1342177280u32 as u32), v252), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v306 = bsl_r(v285, add_r(v252, and_r(v273, splat(268435455u32 as u32))), v252);
																		v309 = v306;
																		break 'b50;
																	} else {
																		v309 = v252;
																		break 'b50;
																	}
																}
																v310 = any(&v286);
																if v310 {
																	v312 = (((v265 as u64)) as *const u32).read_unaligned();
																	v316 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v312 as u32), v251), splat(3u32 as u32))));
																	v318 = add64(splat64(v134 as u64), cat_w(v316, R([vdupq_n_u32(0); 1])));
																	{ let i = words1(v316); stj_u32(v286, orr_r(splat(1342177280u32 as u32), v253), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v323 = bsl_r(v286, add_r(v253, and_r(v273, splat(268435455u32 as u32))), v253);
																	(v290, v291) = (v309, v323);
																	break 'b49;
																} else {
																	(v290, v291) = (v309, v253);
																	break 'b49;
																}
															} else {
																(v290, v291) = (v252, v253);
																break 'b49;
															}
														}
														v292 = bic_r(v261, v124);
														v293 = any(&v292);
														if v293 {
															v327 = bsl_r(v292, add_r(v251, splat(1u32 as u32)), v251);
															(v250, v251, v252, v253) = (v292, v327, v290, v291);
															continue 'l37;
														} else {
															(v256, v257) = (v291, v290);
															break 'b42;
														}
													} else {
														(v256, v257) = (v253, v252);
														break 'b42;
													}
												} else {
													(v256, v257) = (v253, v252);
													break 'b42;
												}
											}
											if v126 {
												(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v125)] as u32));
												(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v257)[last(&v125)] as u32));
												(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												return ;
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
	}
}

