//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_join_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a7aedd80a8447d6(cx: Cx) {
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
	i5b658982340e503c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0aa87c33cb78083c(cx: Cx) {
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
	icc08358ff6576b76(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0abd3a3e9f6b4494(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u64, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 368);
	v8 = (cx.fp as u64 + 18688);
	i5f2da8883094a88b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64 + 60416);
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v8 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), [(v8 as u64); 8], &v0, 368);
	v13 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v0, 368);
	return ;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0acb5e998608b257(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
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

/// `phase_gone`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ad49539831491fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v15.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v19;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	v32 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), a3));
	v35 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v32), 1);
	v36 = fla(cx.fp as u64 + 9728, 24);
	v37 = mul_r(splat(4u32 as u32), v35);
	v38 = add_r(splat(v21 as u32), v37);
	v41 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v38), 1);
	v42 = fla(cx.fp as u64 + 10496, 24);
	ic98096a45308656e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, a1, v41);
	v44 = fla(cx.fp as u64 + 15360, 24);
	cpy(at((cx.fp as u64 + 10496), iota(0), 24), at((cx.fp as u64 + 15360), iota(0), 24), &v2, 24);
	cpy(at((cx.fp as u64 + 9728), iota(0), 24), at((cx.fp as u64 + 10496), iota(0), 24), &v2, 24);
	v47 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
	v48 = sub_r(a3, v47);
	v49 = fla(cx.fp as u64 + 9744, 24);
	v50 = ld_u32(((cx.fp as u64 + 9744)) as *const u8, iota(0), 24);
	v52 = cge_r(v48, v50);
	v53 = and_r(v2, v52);
	v54 = bic_r(v2, v53);
	v55 = any(&v54);
	if v55 {
		v57 = a2.wrapping_add(352u64);
		v58 = (((v57 as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v60 = fla(cx.fp as u64 + 9748, 24);
		v61 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
		v62 = add_r(v61, v48);
		v63 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
		v64 = ie3e943be904fbf9b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v54, a0, a1, v63);
		v65 = v59.wrapping_add(40u32);
		v67 = i87671ce4b70b7fd3(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v54, a2, v65, v62, 0u32, v64);
		v68 = (((v57 as u64)) as *const u64).read_unaligned();
		v69 = (v68 as u32);
		v70 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
		v71 = add_r(v70, v48);
		v72 = add_r(splat(v23 as u32), v37);
		v75 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v54, v72), 1);
		v76 = v69.wrapping_add(40u32);
		v78 = i87671ce4b70b7fd3(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v54, a2, v76, v71, 1u32, cat_w(v75, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `member_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b0b84a57b819e47(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b5: {
		v3 = k;
		v11 = (l64(a0)[first(&v3)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a2, splat(0u32 as u32));
			v19 = and_r(v3, v18);
			v20 = bic_r(v3, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v20), R([vdupq_n_u32(0); 1]));
					v29 = v28;
					v30 = and_r(v20, v29);
					v31 = bic_r(v20, v29);
					v32 = lda_u64(a0, v30);
					v39 = lda_u64(add64(v32, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v30);
					v41 = and_r(ne64(v39, splat64(0u64 as u64)), splat(1));
					v42 = any(&v31);
					if v42 {
						v45 = i4aab9a0ed5fc5b64(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2);
						v47 = bsl_r(v31, and_r(v45, splat(1)), v41);
						v50 = v47;
						break 'b8;
					} else {
						v50 = v41;
						break 'b8;
					}
				}
				v52 = bsl_r(v20, cne_r(v50, R([vdupq_n_u32(0); 1])), splat(if false { u32::MAX } else { 0 }));
				v25 = v52;
				break 'b5;
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = i881076ed263b1b47(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `runs_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b1f1729506d293d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = (l64(a0)[first(&v3)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
							v42 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, v25);
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v53 = bsl_r(v48, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v48, v53, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = id9d83c6b1b0813a5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b61c03d86004227(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b7519b43f4c934a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = idd840199037428e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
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

/// `po_kind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0baa9cefb09ac45c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<1>;
	let mut v15: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i7b516bbd2767eae3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 4u32);
	return v15;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bb4f3eb08d5aad2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v14: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, a1, splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					v23 = fla(cx.fp as u64 + 6400, 80);
					v24 = fla(cx.fp as u64 + 8960, 80);
					if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v19, a0, v9);
					v26 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v19, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v19, 80);
					v29 = fla(cx.fp as u64 + 6444, 80);
					v30 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v32 = cge_r(splat(a2 as u32), v30);
					v33 = and_r(v19, v32);
					v34 = fla(cx.fp as u64 + 6448, 80);
					v35 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v37 = clt_r(splat(a2 as u32), v35);
					v38 = bic_r(v33, v37);
					v40 = bsl_r(v33, bsl_r(v38, splat(4294967295u32 as u32), v9), v10);
					v41 = orr_r(v11, v33);
					v42 = bic_r(v19, v41);
					v43 = fla(cx.fp as u64 + 6452, 80);
					v44 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v45 = bsl_r(v42, v44, v9);
					(v8, v9, v10, v11) = (v42, v45, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0be460c9b48ffe29(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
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
					v41 = i847e40f1bae1ff25(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i30057a46af5dd3b3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i60ed08dacb1bee91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c464bd03c453020(cx: Cx) {
	let mut v18: R<1>;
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
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v61: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v80: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: u32;
	let mut v98: u32;
	let mut v103: u32;
	let mut v121: u32;
	let mut v125: u64;
	let mut v128: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v147: u32;
	let mut v148: bool;
	let mut v162: R<1>;
	let mut v159: u32;
	let mut v160: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: bool;
	let mut v163: bool;
	let mut v171: R<1>;
	let mut v167: u32;
	let mut v169: R<1>;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u64;
	let mut v179: u32;
	let mut v173: i32;
	let mut v175: R<1>;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v258: R<1>;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v202: u32;
	let mut v265: u32;
	let mut v207: i64;
	let mut v208: u32;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v237: R<1>;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: u32;
	let mut v248: u32;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v251: u64;
	let mut v287: R<2>;
	let mut v289: u64;
	let mut v291: R<2>;
	let mut v292: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v300: u32;
	let mut v311: u32;
	let mut v303: u32;
	let mut v304: u32;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v320: u64;
	let mut v324: R<1>;
	let mut v327: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v406: u32;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: u32;
	let mut v409: u32;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v344: u32;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v394: u32;
	let mut v419: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v423: u64;
	let mut v424: u32;
	let mut v364: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v433: u32;
	let mut v431: u32;
	let mut v369: bool;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v437: u32;
	let mut v440: u32;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v441: u64;
	let mut v442: u64;
	let mut v443: u64;
	let mut v445: u64;
	let mut v446: u32;
	let mut v450: bool;
	let mut v391: R<1>;
	let mut v454: u32;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: u32;
	let mut v458: bool;
	let mut v460: u32;
	let mut v463: u32;
	let mut v465: u32;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v519: u32;
	let mut v479: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v528: u64;
	let mut v530: u32;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v539: bool;
	let mut v533: u64;
	let mut v535: u32;
	let mut v512: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v549: u32;
	let mut v551: R<1>;
	let mut v653: u32;
	let mut v654: u32;
	let mut v655: u32;
	let mut v558: R<1>;
	let mut v562: u64;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v1242: u64;
	let mut v1243: u64;
	let mut v572: u32;
	let mut v668: u64;
	let mut v672: R<1>;
	let mut v675: R<2>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v573: u64;
	let mut v587: u32;
	let mut v693: R<1>;
	let mut v694: R<2>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v600: u32;
	let mut v699: R<2>;
	let mut v608: u32;
	let mut v703: R<1>;
	let mut v704: u32;
	let mut v717: R<1>;
	let mut v746: R<2>;
	let mut v612: u32;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v720: R<2>;
	let mut v723: R<2>;
	let mut v724: R<1>;
	let mut v725: u32;
	let mut v727: R<2>;
	let mut v749: R<1>;
	let mut v750: u32;
	let mut v763: R<1>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v744: R<2>;
	let mut v623: u32;
	let mut v732: u32;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v890: R<2>;
	let mut v772: u32;
	let mut v782: R<2>;
	let mut v783: R<1>;
	let mut v894: R<1>;
	let mut v895: u32;
	let mut v908: R<1>;
	let mut v935: R<2>;
	let mut v633: u32;
	let mut v637: u32;
	let mut v638: u32;
	let mut v640: u32;
	let mut v643: u32;
	let mut v645: u32;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v911: R<2>;
	let mut v914: R<2>;
	let mut v915: R<1>;
	let mut v916: u32;
	let mut v938: R<1>;
	let mut v939: u32;
	let mut v952: R<1>;
	let mut v930: R<2>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v922: u32;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v1078: u32;
	let mut v1079: R<2>;
	let mut v1080: R<1>;
	let mut v1081: u32;
	let mut v1085: u32;
	let mut v806: R<1>;
	let mut v807: u32;
	let mut v820: R<1>;
	let mut v961: u32;
	let mut v971: R<2>;
	let mut v972: R<1>;
	let mut v1088: R<1>;
	let mut v1089: u32;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v821: R<2>;
	let mut v822: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v829: R<2>;
	let mut v830: R<1>;
	let mut v871: u32;
	let mut v846: R<2>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v855: R<2>;
	let mut v859: u32;
	let mut v835: u32;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v862: u32;
	let mut v863: u32;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v866: u64;
	let mut v867: u32;
	let mut v869: u32;
	let mut v994: R<1>;
	let mut v995: u32;
	let mut v1008: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1144: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v882: u32;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1006: R<1>;
	let mut v1009: R<2>;
	let mut v1010: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1017: R<2>;
	let mut v1018: R<1>;
	let mut v1059: u32;
	let mut v1034: R<2>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1043: R<2>;
	let mut v1047: u32;
	let mut v1097: u64;
	let mut v1098: u64;
	let mut v1099: u32;
	let mut v1100: u32;
	let mut v1109: u32;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1158: R<2>;
	let mut v1159: R<1>;
	let mut v1160: u32;
	let mut v1161: u32;
	let mut v1162: R<2>;
	let mut v1163: R<1>;
	let mut v1164: u32;
	let mut v1165: u32;
	let mut v1023: u32;
	let mut v991: R<2>;
	let mut v1050: u32;
	let mut v1051: u32;
	let mut v1121: R<1>;
	let mut v1172: R<2>;
	let mut v1177: R<1>;
	let mut v1178: bool;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1185: R<1>;
	let mut v1189: bool;
	let mut v1234: u32;
	let mut v1054: u64;
	let mut v1055: u32;
	let mut v1057: u32;
	let mut v1124: u32;
	let mut v1194: R<1>;
	let mut v1203: u32;
	let mut v1070: u32;
	let mut v1197: u32;
	let mut v1204: R<1>;
	let mut v1205: u32;
	let mut v1206: R<1>;
	let mut v1208: R<2>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1218: R<1>;
	let mut v1219: bool;
	let mut v1223: u32;
	'b5: {
		v18 = R([vdupq_n_u32(u32::MAX); 1]);
		v19 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(3) as u64);
		v23 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v45 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v46 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v47 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v51 = R([vdupq_n_u32(0); 1]);
		v52 = (cx.tg as u64 + 0);
		v53 = (cx.tg as u64 + 528);
		v61 = 0u32;
		v74 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v76 = (((v22.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v77 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((v46 != 0)) {
			v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v84 = (((v46.wrapping_add((((v47 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v80 >= v84)) {
				return;
			} else {
				v89 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v94 = (((v46.wrapping_add((((v47.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v89 >= v94)) {
					return;
				} else {
					v98 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v103 = (((v46.wrapping_add((((v47.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v98 >= v103)) {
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
	v108 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v109 = iota(cx.lid0);
	v110 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v111 = (cx.fp as u64 + 16896);
	v112 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v19, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45);
	v114 = (cx.fp as u64 + 54784);
	{ let f = [(v114 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v112 as u64) as *mut u8, 176); }
	{ let f = [(v112 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v111 as u64) as *mut u8, 176); }
	v117 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v108);
	if ((v117 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v121 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v117);
			v125 = v20.wrapping_add((((v117.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v128 = v21.wrapping_add(((v117.wrapping_mul(v76) as u64)));
			v134 = ((v117.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v135 = v23.wrapping_add(v134);
			v136 = v24.wrapping_add(v134);
			v137 = v108.wrapping_sub(v121);
			v139 = ceq_r(v109, splat(0u32 as u32));
			v140 = any(&v139);
			if v140 {
				'b17: {
					v142 = v52.wrapping_add(0u64);
					v147 = (((v135.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v148 = (v137 >= v147);
					if v148 {
						v162 = splat(if v148 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v159 = (((v136.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v160 = (v159 != 0u32);
							if v160 {
								v171 = splat(if v160 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v167 = (((v136.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v169 = bsl_r(v139, splat(if ((v167 != 0u32)) { u32::MAX } else { 0 }), splat(if v160 { u32::MAX } else { 0 }));
								v171 = v169;
								break 'b24;
							}
						}
						v173 = (words1(and_r(v171, splat(1)))[first(&v139)] as i32);
						v175 = bsl_r(v139, splat(if ((v173 != 0)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
						v162 = v175;
						break 'b17;
					}
				}
				'b27: {
					v163 = (words1(v162)[first(&v139)] != 0);
					if v163 {
						v179 = 1u32;
						break 'b27;
					} else {
						v179 = 0u32;
						break 'b27;
					}
				}
				(((v142 as u64)) as *mut u32).write_unaligned(v179);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v152 = v52.wrapping_add(0u64);
		v153 = (((v152 as u64)) as *const u32).read_unaligned();
		v154 = (v153 != 0u32);
		if v154 {
			return;
		} else {
			v184 = (((v125.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, v184);
			v187 = (((v185.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v187 != 18446744073709551615u64)) {
				return;
			} else {
				'b32: {
					v192 = (((v125.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v193 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, v192);
					v195 = (((v125.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, v195);
					if v140 {
						if v140 {
							v225 = v196.wrapping_add(328u64);
							v226 = (((v225 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v226 as u32)))) {
								v202 = 0u32;
								'l36: loop {
									'b42: {
										v207 = (((v196.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v202)) as u64))) as u64)) as *const i64).read_unaligned();
										v208 = (v207 as u32);
										v209 = fla(cx.fp as u64 + 38400, 16);
										zro(at((cx.fp as u64 + 38400), iota(0), 16), &v139, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v212 = fla(cx.fp as u64 + 38404, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38404)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v214 = fla(cx.fp as u64 + 38408, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38408)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v216 = fla(cx.fp as u64 + 38412, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38412)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v218 = iaad136ea49dca15e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v139, v193, splat(v208 as u32), 0u32, v209);
										v220 = ceq_r(v218, splat(4294967295u32 as u32));
										v221 = and_r(v139, v220);
										v222 = bic_r(v139, v221);
										v223 = any(&v222);
										if v223 {
											{ let i = words1(v218); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v237 = add_r(v218, splat(8u32 as u32));
											v239 = add64(splat64(v193 as u64), cat_w(v237, R([vdupq_n_u32(0); 1])));
											v240 = v193.wrapping_add(376u64);
											v241 = (((v240 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v237); stj_u32(v222, splat(((v241 as u32)) as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v240 as u64)) as *mut u64).write_unaligned((l64(cat_w(v218, R([vdupq_n_u32(0); 1])))[last(&v222)] as u64));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									if v140 {
										v248 = v202.wrapping_add(1u32);
										if v140 {
											v251 = (((v225 as u64)) as *const u64).read_unaligned();
											if ((v248 < ((v251 as u32)))) {
												v202 = v248;
												continue 'l36;
											} else {
												break 'b32;
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
							} else {
								break 'b32;
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(v258, v259, v260) = (v18, 0u32, v51);
				'l35: loop {
					'b41: {
						v265 = (((base_on(&v258, (v185.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v259)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v265 == 4294967295u32)) {
							v271 = orr_r(v260, v258);
							v274 = v271;
							break 'b41;
						} else {
							v274 = v260;
							break 'b41;
						}
					}
					'b49: {
						v275 = bic_r(v258, v274);
						v276 = any(&v275);
						if v276 {
							v279 = if any(&v275) { v259.wrapping_add(1u32) } else { v259 };
							if v276 {
								if ((v279 < 9u32)) {
									(v258, v259, v260) = (v275, v279, v274);
									continue 'l35;
								} else {
									break 'b49;
								}
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					v268 = bic_r(v18, v274);
					v269 = any(&v268);
					if v269 {
						'b62: {
							v287 = fla(cx.fp as u64 + 37888, 176);
							cpy(at((cx.fp as u64 + 37888), iota(0), 176), [(v111 as u64); 8], &v268, 176);
							v289 = (((v128 as u64)) as *const u64).read_unaligned();
							v291 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v268, v287, splat(((v289 as u32)) as u32));
							v292 = (l64(v291)[first(&v268)] as u64);
							v294 = (((v292.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v295 = (v294 as u32);
							v300 = (((v185.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v295)) as u64))) as u64)) as *const u32).read_unaligned();
							if v269 {
								if ((0u32 < v295)) {
									(v303, v304) = (0u32, 0u32);
									'l63: loop {
										'b69: {
											v305 = add_r(splat(v303 as u32), v109);
											v306 = clt_r(v305, splat(v295 as u32));
											v307 = v306;
											v308 = and_r(v268, v307);
											v309 = any(&v308);
											if v309 {
												v320 = (l64(v291)[first(&v308)] as u64);
												v324 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v305), splat(0u32 as u32))));
												v327 = ld_u64((0u64.wrapping_add((v320 as u64))) as *const u8, ix_on(v308, v324), 1);
												v330 = i46f3fea47f88c173(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v308, v193, (lo::<1, 2>(v327)));
												v332 = bsl_r(v308, ceq_r(v330, splat(4294967295u32 as u32)), v306);
												v335 = v332;
												break 'b69;
											} else {
												v335 = v306;
												break 'b69;
											}
										}
										'b75: {
											v336 = v335;
											v337 = bic_r(v268, v336);
											v338 = bsl_r(v337, splat(0u32 as u32), splat(1u32 as u32));
											v339 = and_r(v109, splat(7));
											v340 = R(core::array::from_fn(|r| vshlq_u32(v109.0[r], vdupq_n_s32(-3))));
											v341 = v110.checked_div(8u32).unwrap_or(0);
											if ((v341 <= 1u32)) {
												v344 = { let v = words1(v338); let b = bits(&v268); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v347 = v344;
												break 'b75;
											} else {
												if v269 {
													'b87: {
														v350 = { let v = words1(v338); let b = bits(&v268); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v352 = ceq_r(v339, splat(0u32 as u32));
														v353 = and_r(v268, v352);
														v354 = any(&v353);
														if v354 {
															{ let i = words1(v340); stj_u32(v353, splat(v350 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v364 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v268, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v367, v368) = (v268, v339);
													'l92: loop {
														'b100: {
															v369 = any(&v367);
															if v369 {
																v376 = clt_r(v368, splat(v341 as u32));
																v377 = and_r(v367, v376);
																v378 = any(&v377);
																if v378 {
																	v384 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v377, v368), 4);
																	v385 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v377, add_r(v385, v384), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v378 {
																		v391 = bsl_r(v377, add_r(v368, splat(8u32 as u32)), v368);
																		(v367, v368) = (v377, v391);
																		continue 'l92;
																	} else {
																		break 'b100;
																	}
																} else {
																	break 'b100;
																}
															} else {
																break 'b100;
															}
														}
														v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v372 = { let v = words1(v371); let b = bits(&v268); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v347 = v372;
														break 'b75;
													}
												} else {
													v347 = v61;
													break 'b75;
												}
											}
										}
										v348 = v304.wrapping_add(v347);
										if v269 {
											v394 = v303.wrapping_add(v110);
											if v269 {
												if ((v394 < v295)) {
													(v303, v304) = (v394, v348);
													continue 'l63;
												} else {
													v311 = v348;
													break 'b62;
												}
											} else {
												v311 = v348;
												break 'b62;
											}
										} else {
											v311 = v348;
											break 'b62;
										}
									}
								} else {
									v311 = 0u32;
									break 'b62;
								}
							} else {
								v311 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v312 = and_r(v268, v139);
							v313 = any(&v312);
							if v313 {
								(((v152 as u64)) as *mut u32).write_unaligned(v311);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v406 = (((v152 as u64)) as *const u32).read_unaligned();
							if v313 {
								v409 = i8735009c19aee29e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v312, v193, v406);
								v410 = bsl_r(v312, splat(v409 as u32), splat(0u32 as u32));
								v413 = v410;
								break 'b74;
							} else {
								v413 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v313 {
								(((v152 as u64)) as *mut u32).write_unaligned((words1(v413)[last(&v312)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v419 = (((v152 as u64)) as *const u32).read_unaligned();
							v421 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v268, v193, v406);
							v422 = v193.wrapping_add(360u64);
							v423 = (((v422 as u64)) as *const u64).read_unaligned();
							v424 = (v423 as u32);
							if ((v424 == 0u32)) {
								v433 = 0u32;
								break 'b93;
							} else {
								v431 = (((v193.wrapping_add(((v424.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v433 = v431;
								break 'b93;
							}
						}
						'b101: {
							if ((v421 != v433)) {
								v437 = 32u32.wrapping_add(4u32.wrapping_mul(v421));
								v440 = v437;
								break 'b101;
							} else {
								v440 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v441 = v193.wrapping_add(352u64);
							v442 = (((v441 as u64)) as *const u64).read_unaligned();
							v443 = 384u64.wrapping_add(v442);
							v445 = v443.wrapping_add(((v440 as u64)));
							v446 = v406.wrapping_sub(v419);
							v450 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v268, v136, 13u32, v445.wrapping_add((((v446 as u64)).wrapping_mul(68u64))));
							if v450 {
								v454 = 1u32;
								break 'b106;
							} else {
								v454 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v455 = and_r(v109, splat(7));
							v456 = R(core::array::from_fn(|r| vshlq_u32(v109.0[r], vdupq_n_s32(-3))));
							v457 = v110.checked_div(8u32).unwrap_or(0);
							v458 = (v457 <= 1u32);
							if v458 {
								v460 = { let v = words1(splat(v454 as u32)); let b = bits(&v268); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v463 = v460;
								break 'b109;
							} else {
								if v269 {
									'b117: {
										v465 = { let v = words1(splat(v454 as u32)); let b = bits(&v268); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v467 = ceq_r(v455, splat(0u32 as u32));
										v468 = and_r(v268, v467);
										v469 = any(&v468);
										if v469 {
											{ let i = words1(v456); stj_u32(v468, splat(v465 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v479 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v268, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v482, v483) = (v268, v455);
									'l120: loop {
										'b129: {
											v484 = any(&v482);
											if v484 {
												v491 = clt_r(v483, splat(v457 as u32));
												v492 = and_r(v482, v491);
												v493 = any(&v492);
												if v493 {
													v498 = add64(splat64(v52 as u64), mul64(cat_w(v483, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v499 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v492, v483), 4);
													v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
													v502 = clt_r(v499, v500);
													v503 = and_r(v492, v502);
													v504 = bic_r(v492, v502);
													v505 = ld_u32(base_on(&v503, 0u64.wrapping_add((v52 as u64))), ix_on(v503, v483), 4);
													v506 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v492, bsl_r(v504, v506, v505), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v493 {
														v512 = bsl_r(v492, add_r(v483, splat(8u32 as u32)), v483);
														(v482, v483) = (v492, v512);
														continue 'l120;
													} else {
														break 'b129;
													}
												} else {
													break 'b129;
												}
											} else {
												break 'b129;
											}
										}
										v486 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
										v487 = { let v = words1(v486); let b = bits(&v268); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v463 = v487;
										break 'b109;
									}
								} else {
									v463 = v61;
									break 'b109;
								}
							}
						}
						'b116: {
							if v313 {
								(((v152 as u64)) as *mut u32).write_unaligned(v463);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v519 = (((v152 as u64)) as *const u32).read_unaligned();
						if ((v519 == 0u32)) {
							return;
						} else {
							if v269 {
								'b131: {
									if ((v440 != 0u32)) {
										v528 = (((v441 as u64)) as *const u64).read_unaligned();
										v530 = 384u32.wrapping_add(((v528 as u32)));
										(v537, v538) = (v268, v109);
										'l130: loop {
											'b140: {
												v539 = any(&v537);
												if v539 {
													v544 = clt_r(v538, splat(v421 as u32));
													v545 = and_r(v537, v544);
													v546 = any(&v545);
													if v546 {
														v549 = v530.wrapping_add(32u32);
														v551 = add_r(splat(v549 as u32), mul_r(splat(4u32 as u32), v538));
														{ let i = words1(v551); stj_u32(v545, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v546 {
															v558 = bsl_r(v545, add_r(v538, splat(v110 as u32)), v538);
															(v537, v538) = (v545, v558);
															continue 'l130;
														} else {
															break 'b140;
														}
													} else {
														break 'b140;
													}
												} else {
													break 'b140;
												}
											}
											'b153: {
												if v313 {
													'b159: {
														v562 = v193.wrapping_add(((v530 as u64)));
														(((v562 as u64)) as *mut u32).write_unaligned(0u32);
														(((v193.wrapping_add(((v530.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v313 {
															v572 = 0u32;
															'l158: loop {
																v573 = v562.wrapping_add(8u64);
																(((v573.wrapping_add(((2u32.wrapping_mul(v572) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v313 {
																	v600 = v572.wrapping_add(1u32);
																	if v313 {
																		if ((v600 < 4u32)) {
																			v572 = v600;
																			continue 'l158;
																		} else {
																			break 'b159;
																		}
																	} else {
																		break 'b159;
																	}
																} else {
																	break 'b159;
																}
															}
														} else {
															break 'b159;
														}
													}
													(((v193.wrapping_add(((v530.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v421);
													(((v193.wrapping_add(((v530.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v587 = v530.wrapping_add(32u32);
													(((v441 as u64)) as *mut u64).write_unaligned(((v587.wrapping_add(4u32.wrapping_mul(v421)).wrapping_sub(384u32) as u64)));
													(((v422 as u64)) as *mut u64).write_unaligned(((v530 as u64)));
													(((v193.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v313 {
														if ((384u32 < v530)) {
															v608 = 384u32;
															'l177: loop {
																'b193: {
																	v612 = (((v193.wrapping_add(((v608.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v612 <= 4u32)) {
																		v623 = (((v193.wrapping_add(((v608 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v623 != 4294967295u32)) {
																			if0e275549d887948(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v312, v193, v608);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v313 {
																	v633 = (((v193.wrapping_add(((v608.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v637 = (((v193.wrapping_add(((v608.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v638 = v608.wrapping_add(32u32);
																	v640 = 4u32.wrapping_mul(v633).wrapping_add(7u32);
																	v643 = v638.wrapping_add(((v640 & ((!7u32)))));
																	v645 = v643.wrapping_add(8u32.wrapping_mul(v637));
																	if v313 {
																		if ((v645 < v530)) {
																			v608 = v645;
																			continue 'l177;
																		} else {
																			break 'b153;
																		}
																	} else {
																		break 'b153;
																	}
																} else {
																	break 'b153;
																}
															}
														} else {
															break 'b153;
														}
													} else {
														break 'b153;
													}
												} else {
													break 'b153;
												}
											}
											break 'b131;
										}
									} else {
										break 'b131;
									}
								}
								'b143: {
									v533 = (((v441 as u64)) as *const u64).read_unaligned();
									v535 = 384u32.wrapping_add(((v533 as u32)));
									if v269 {
										if ((0u32 < v295)) {
											(v653, v654, v655) = (0u32, 0u32, 0u32);
											'l148: loop {
												'b160: {
													v656 = add_r(splat(v653 as u32), v109);
													v657 = clt_r(v656, splat(v295 as u32));
													v658 = v657;
													v659 = and_r(v268, v658);
													v660 = any(&v659);
													if v660 {
														v668 = (l64(v291)[first(&v659)] as u64);
														v672 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v656), splat(0u32 as u32))));
														v675 = ld_u64((0u64.wrapping_add((v668 as u64))) as *const u8, ix_on(v659, v672), 1);
														v678 = bsl_r(v659, (lo::<1, 2>(v675)), splat(0u32 as u32));
														v679 = i46f3fea47f88c173(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v659, v193, v678);
														v680 = bsl_r(v659, v679, splat(4294967295u32 as u32));
														v682 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v656));
														v685 = ld_u32((0u64.wrapping_add((v185 as u64))) as *const u8, ix_on(v659, v682), 1);
														v686 = bsl_r(v659, v685, splat(0u32 as u32));
														(v689, v690, v691) = (v680, v686, v678);
														break 'b160;
													} else {
														(v689, v690, v691) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b160;
													}
												}
												'b182: {
													v693 = and_r(v657, ceq_r(v689, splat(4294967295u32 as u32)));
													v694 = fla(cx.fp as u64 + 34816, 8);
													v695 = v693;
													v696 = bic_r(v268, v695);
													v697 = bsl_r(v696, splat(0u32 as u32), splat(1u32 as u32));
													if v458 {
														'b179: {
															v699 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v268, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v269 {
																(v703, v704) = (v697, 1u32);
																'l178: loop {
																	v705 = { let v = words1(v703); let l = words1(splat(v704 as u32)); let b = bits(&v268); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v706 = iota(cx.lid0 % 32);
																	v708 = cge_r(v706, splat(v704 as u32));
																	v709 = bic_r(v268, v708);
																	v710 = bsl_r(v709, v703, v705);
																	v712 = cge_r(v455, splat(v704 as u32));
																	v713 = and_r(v268, v712);
																	v715 = bsl_r(v713, add_r(v703, v710), v703);
																	if v269 {
																		v732 = v704.wrapping_shl(1u32 as u32);
																		if v269 {
																			if ((v732 < 8u32)) {
																				(v703, v704) = (v715, v732);
																				continue 'l178;
																			} else {
																				v717 = v715;
																				break 'b179;
																			}
																		} else {
																			v717 = v715;
																			break 'b179;
																		}
																	} else {
																		v717 = v715;
																		break 'b179;
																	}
																}
															} else {
																v717 = v697;
																break 'b179;
															}
														}
														v718 = { let v = words1(v717); let l = words1(splat(7u32 as u32)); let b = bits(&v268); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stj_u32(v268, v718, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v720 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v268, sub_r(v717, v697), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v723 = fla(cx.fp as u64 + 39684, 8);
														v724 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v725 = (((cx.fp as u64 + 39936).wrapping_add(first(&v268) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v268, splat(v725 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v727 = fla(cx.fp as u64 + 40960, 8);
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v268, 8);
														break 'b182;
													} else {
														if v269 {
															'b188: {
																v746 = fla(cx.fp as u64 + 39936, 4);
																if v269 {
																	(v749, v750) = (v697, 1u32);
																	'l187: loop {
																		v751 = { let v = words1(v749); let l = words1(splat(v750 as u32)); let b = bits(&v268); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v752 = iota(cx.lid0 % 32);
																		v754 = cge_r(v752, splat(v750 as u32));
																		v755 = bic_r(v268, v754);
																		v756 = bsl_r(v755, v749, v751);
																		v758 = cge_r(v455, splat(v750 as u32));
																		v759 = and_r(v268, v758);
																		v761 = bsl_r(v759, add_r(v749, v756), v749);
																		if v269 {
																			v772 = v750.wrapping_shl(1u32 as u32);
																			if v269 {
																				if ((v772 < 8u32)) {
																					(v749, v750) = (v761, v772);
																					continue 'l187;
																				} else {
																					v763 = v761;
																					break 'b188;
																				}
																			} else {
																				v763 = v761;
																				break 'b188;
																			}
																		} else {
																			v763 = v761;
																			break 'b188;
																		}
																	}
																} else {
																	v763 = v697;
																	break 'b188;
																}
															}
															'b210: {
																{ let i = words1(iota(0)); stj_u32(v268, v763, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v766 = ceq_r(v455, splat(7u32 as u32));
																v767 = and_r(v268, v766);
																v768 = any(&v767);
																if v768 {
																	v782 = add64(splat64(v52 as u64), mul64(cat_w(v456, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v783 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(v456); stj_u32(v767, v783, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b257: {
																if ((v457 <= 8u32)) {
																	'b244: {
																		v791 = clt_r(v455, splat(v457 as u32));
																		v792 = and_r(v268, v791);
																		v793 = bic_r(v268, v791);
																		v797 = ld_u32(base_on(&v792, 0u64.wrapping_add((v52 as u64))), ix_on(v792, v455), 4);
																		v798 = bsl_r(v793, splat(0u32 as u32), v797);
																		if v269 {
																			(v806, v807) = (v798, 1u32);
																			'l243: loop {
																				v808 = { let v = words1(v806); let l = words1(splat(v807 as u32)); let b = bits(&v268); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v809 = iota(cx.lid0 % 32);
																				v811 = cge_r(v809, splat(v807 as u32));
																				v812 = bic_r(v268, v811);
																				v813 = bsl_r(v812, v806, v808);
																				v815 = cge_r(v455, splat(v807 as u32));
																				v816 = and_r(v268, v815);
																				v818 = bsl_r(v816, add_r(v806, v813), v806);
																				if v269 {
																					v835 = v807.wrapping_shl(1u32 as u32);
																					if v269 {
																						if ((v835 < 8u32)) {
																							(v806, v807) = (v818, v835);
																							continue 'l243;
																						} else {
																							v820 = v818;
																							break 'b244;
																						}
																					} else {
																						v820 = v818;
																						break 'b244;
																					}
																				} else {
																					v820 = v818;
																					break 'b244;
																				}
																			}
																		} else {
																			v820 = v798;
																			break 'b244;
																		}
																	}
																	v821 = fla(cx.fp as u64 + 39680, 8);
																	v822 = sub_r(v820, v798);
																	v824 = { let v = words1(v822); let l = words1(and_r(v456, splat(7u32 as u32))); let b = bits(&v268); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v825 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v268, sub_r(add_r(v824, v825), v697), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v829 = fla(cx.fp as u64 + 39684, 8);
																	v830 = { let v = words1(v820); let l = words1(splat(7u32 as u32)); let b = bits(&v268); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stj_u32(v268, v830, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b257;
																} else {
																	'b247: {
																		if v313 {
																			'b260: {
																				if v313 {
																					if ((0u32 < v457)) {
																						(v862, v863) = (0u32, 0u32);
																						'l270: loop {
																							v866 = v52.wrapping_add((((v862 as u64)).wrapping_mul(4u64)));
																							v867 = (((v866 as u64)) as *const u32).read_unaligned();
																							(((v866 as u64)) as *mut u32).write_unaligned(v863);
																							v869 = v863.wrapping_add(v867);
																							if v313 {
																								v882 = v862.wrapping_add(1u32);
																								if v313 {
																									if ((v882 < v457)) {
																										(v862, v863) = (v882, v869);
																										continue 'l270;
																									} else {
																										v871 = v869;
																										break 'b260;
																									}
																								} else {
																									v871 = v869;
																									break 'b260;
																								}
																							} else {
																								v871 = v869;
																								break 'b260;
																							}
																						}
																					} else {
																						v871 = 0u32;
																						break 'b260;
																					}
																				} else {
																					v871 = 0u32;
																					break 'b260;
																				}
																			}
																			(((v52.wrapping_add((((v457 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v871);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v846 = fla(cx.fp as u64 + 39680, 8);
																	v850 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v268, v456), 4);
																	v851 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v268, sub_r(add_r(v850, v851), v697), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v855 = fla(cx.fp as u64 + 39684, 8);
																	v859 = (((v52.wrapping_add((((v457 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v268, splat(v859 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b257;
																}
															}
															v802 = fla(cx.fp as u64 + 39680, 8);
															v803 = fla(cx.fp as u64 + 40960, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v268, 8);
															break 'b182;
														} else {
															break 'b182;
														}
													}
												}
												'b215: {
													v740 = fla(cx.fp as u64 + 40960, 8);
													v741 = fla(cx.fp as u64 + 35072, 8);
													cpy(at((cx.fp as u64 + 35072), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v268, 8);
													cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 35072), iota(0), 8), &v268, 8);
													v744 = fla(cx.fp as u64 + 35328, 8);
													if v458 {
														'b212: {
															v890 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v268, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v269 {
																(v894, v895) = (v690, 1u32);
																'l211: loop {
																	v896 = { let v = words1(v894); let l = words1(splat(v895 as u32)); let b = bits(&v268); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v897 = iota(cx.lid0 % 32);
																	v899 = cge_r(v897, splat(v895 as u32));
																	v900 = bic_r(v268, v899);
																	v901 = bsl_r(v900, v894, v896);
																	v903 = cge_r(v455, splat(v895 as u32));
																	v904 = and_r(v268, v903);
																	v906 = bsl_r(v904, add_r(v894, v901), v894);
																	if v269 {
																		v922 = v895.wrapping_shl(1u32 as u32);
																		if v269 {
																			if ((v922 < 8u32)) {
																				(v894, v895) = (v906, v922);
																				continue 'l211;
																			} else {
																				v908 = v906;
																				break 'b212;
																			}
																		} else {
																			v908 = v906;
																			break 'b212;
																		}
																	} else {
																		v908 = v906;
																		break 'b212;
																	}
																}
															} else {
																v908 = v690;
																break 'b212;
															}
														}
														v909 = { let v = words1(v908); let l = words1(splat(7u32 as u32)); let b = bits(&v268); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stj_u32(v268, v909, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v911 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v268, sub_r(v908, v690), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v914 = fla(cx.fp as u64 + 39684, 8);
														v915 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v916 = (((cx.fp as u64 + 39936).wrapping_add(first(&v268) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v268, splat(v916 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v268, 8);
														break 'b215;
													} else {
														if v269 {
															'b225: {
																v935 = fla(cx.fp as u64 + 39936, 4);
																if v269 {
																	(v938, v939) = (v690, 1u32);
																	'l224: loop {
																		v940 = { let v = words1(v938); let l = words1(splat(v939 as u32)); let b = bits(&v268); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v941 = iota(cx.lid0 % 32);
																		v943 = cge_r(v941, splat(v939 as u32));
																		v944 = bic_r(v268, v943);
																		v945 = bsl_r(v944, v938, v940);
																		v947 = cge_r(v455, splat(v939 as u32));
																		v948 = and_r(v268, v947);
																		v950 = bsl_r(v948, add_r(v938, v945), v938);
																		if v269 {
																			v961 = v939.wrapping_shl(1u32 as u32);
																			if v269 {
																				if ((v961 < 8u32)) {
																					(v938, v939) = (v950, v961);
																					continue 'l224;
																				} else {
																					v952 = v950;
																					break 'b225;
																				}
																			} else {
																				v952 = v950;
																				break 'b225;
																			}
																		} else {
																			v952 = v950;
																			break 'b225;
																		}
																	}
																} else {
																	v952 = v690;
																	break 'b225;
																}
															}
															'b252: {
																{ let i = words1(iota(0)); stj_u32(v268, v952, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v955 = ceq_r(v455, splat(7u32 as u32));
																v956 = and_r(v268, v955);
																v957 = any(&v956);
																if v957 {
																	v971 = add64(splat64(v52 as u64), mul64(cat_w(v456, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v972 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(v456); stj_u32(v956, v972, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b296: {
																if ((v457 <= 8u32)) {
																	'b284: {
																		v980 = clt_r(v455, splat(v457 as u32));
																		v981 = and_r(v268, v980);
																		v982 = bic_r(v268, v980);
																		v986 = ld_u32(base_on(&v981, 0u64.wrapping_add((v52 as u64))), ix_on(v981, v455), 4);
																		v987 = bsl_r(v982, splat(0u32 as u32), v986);
																		if v269 {
																			(v994, v995) = (v987, 1u32);
																			'l283: loop {
																				v996 = { let v = words1(v994); let l = words1(splat(v995 as u32)); let b = bits(&v268); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v997 = iota(cx.lid0 % 32);
																				v999 = cge_r(v997, splat(v995 as u32));
																				v1000 = bic_r(v268, v999);
																				v1001 = bsl_r(v1000, v994, v996);
																				v1003 = cge_r(v455, splat(v995 as u32));
																				v1004 = and_r(v268, v1003);
																				v1006 = bsl_r(v1004, add_r(v994, v1001), v994);
																				if v269 {
																					v1023 = v995.wrapping_shl(1u32 as u32);
																					if v269 {
																						if ((v1023 < 8u32)) {
																							(v994, v995) = (v1006, v1023);
																							continue 'l283;
																						} else {
																							v1008 = v1006;
																							break 'b284;
																						}
																					} else {
																						v1008 = v1006;
																						break 'b284;
																					}
																				} else {
																					v1008 = v1006;
																					break 'b284;
																				}
																			}
																		} else {
																			v1008 = v987;
																			break 'b284;
																		}
																	}
																	v1009 = fla(cx.fp as u64 + 39680, 8);
																	v1010 = sub_r(v1008, v987);
																	v1012 = { let v = words1(v1010); let l = words1(and_r(v456, splat(7u32 as u32))); let b = bits(&v268); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1013 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v268, sub_r(add_r(v1012, v1013), v690), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1017 = fla(cx.fp as u64 + 39684, 8);
																	v1018 = { let v = words1(v1008); let l = words1(splat(7u32 as u32)); let b = bits(&v268); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stj_u32(v268, v1018, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b296;
																} else {
																	'b287: {
																		if v313 {
																			'b299: {
																				if v313 {
																					if ((0u32 < v457)) {
																						(v1050, v1051) = (0u32, 0u32);
																						'l310: loop {
																							v1054 = v52.wrapping_add((((v1050 as u64)).wrapping_mul(4u64)));
																							v1055 = (((v1054 as u64)) as *const u32).read_unaligned();
																							(((v1054 as u64)) as *mut u32).write_unaligned(v1051);
																							v1057 = v1051.wrapping_add(v1055);
																							if v313 {
																								v1070 = v1050.wrapping_add(1u32);
																								if v313 {
																									if ((v1070 < v457)) {
																										(v1050, v1051) = (v1070, v1057);
																										continue 'l310;
																									} else {
																										v1059 = v1057;
																										break 'b299;
																									}
																								} else {
																									v1059 = v1057;
																									break 'b299;
																								}
																							} else {
																								v1059 = v1057;
																								break 'b299;
																							}
																						}
																					} else {
																						v1059 = 0u32;
																						break 'b299;
																					}
																				} else {
																					v1059 = 0u32;
																					break 'b299;
																				}
																			}
																			(((v52.wrapping_add((((v457 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1059);
																			break 'b287;
																		} else {
																			break 'b287;
																		}
																	}
																	v1034 = fla(cx.fp as u64 + 39680, 8);
																	v1038 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v268, v456), 4);
																	v1039 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v268, sub_r(add_r(v1038, v1039), v690), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1043 = fla(cx.fp as u64 + 39684, 8);
																	v1047 = (((v52.wrapping_add((((v457 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v268, splat(v1047 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b296;
																}
															}
															v991 = fla(cx.fp as u64 + 39680, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v268, 8);
															break 'b215;
														} else {
															break 'b215;
														}
													}
												}
												'b242: {
													v930 = fla(cx.fp as u64 + 35584, 8);
													cpy(at((cx.fp as u64 + 35584), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v268, 8);
													cpy(at((cx.fp as u64 + 35328), iota(0), 8), at((cx.fp as u64 + 35584), iota(0), 8), &v268, 8);
													if ((v654 < v419)) {
														v1078 = v419.wrapping_sub(v654);
														v1079 = fla(cx.fp as u64 + 34820, 8);
														v1080 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
														v1081 = (((cx.fp as u64 + 34820).wrapping_add(first(&v268) as u64 * 8)) as *const u32).read_unaligned();
														if ((v1078 < v1081)) {
															v1085 = v1078;
															break 'b242;
														} else {
															v1088 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1089 = (((cx.fp as u64 + 34820).wrapping_add(first(&v268) as u64 * 8)) as *const u32).read_unaligned();
															v1085 = v1089;
															break 'b242;
														}
													} else {
														v1085 = 0u32;
														break 'b242;
													}
												}
												'b267: {
													if v313 {
														if v313 {
															if ((0u32 < v1085)) {
																(v1095, v1096) = (v312, splat(0u32 as u32));
																'l288: loop {
																	v1097 = v193.wrapping_add(376u64);
																	v1098 = (((base_on(&v1095, (v1097 as u64)) as u64)) as *const u64).read_unaligned();
																	v1099 = (v1098 as u32);
																	v1100 = (words1(v1096)[first(&v1095)] as u32);
																	if any(&v1095) { (((v53.wrapping_add((((1u32.wrapping_add(v1100) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1099); }
																	v1109 = (((base_on(&v1095, (v193.wrapping_add(((v1099.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1095) { (((v1097 as u64)) as *mut u64).write_unaligned(((v1109 as u64))); }
																	v1112 = bic_r(v1095, v274);
																	v1113 = any(&v1112);
																	if v1113 {
																		v1121 = bsl_r(v1112, add_r(v1096, splat(1u32 as u32)), v1096);
																		if v1113 {
																			v1124 = (words1(v1121)[first(&v1112)] as u32);
																			if ((v1124 < v1085)) {
																				(v1095, v1096) = (v1112, v1121);
																				continue 'l288;
																			} else {
																				break 'b267;
																			}
																		} else {
																			break 'b267;
																		}
																	} else {
																		break 'b267;
																	}
																}
															} else {
																break 'b267;
															}
														} else {
															break 'b267;
														}
													} else {
														break 'b267;
													}
												}
												'b291: {
													if v660 {
														'b303: {
															v1130 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1131 = add_r(splat(v654 as u32), v1130);
															v1133 = cne_r(v689, splat(4294967295u32 as u32));
															v1134 = bic_r(v659, v1133);
															v1136 = clt_r(v1131, splat(v419 as u32));
															v1137 = and_r(v1134, v1136);
															v1138 = bic_r(v1134, v1136);
															v1139 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1140 = add_r(splat(1u32 as u32), v1139);
															v1144 = ld_u32(base_on(&v1137, 0u64.wrapping_add((v53 as u64))), ix_on(v1137, v1140), 4);
															v1149 = bsl_r(v1134, bsl_r(v1138, add_r(splat(v535 as u32), mul_r(sub_r(v1131, splat(v419 as u32)), splat(68u32 as u32))), v1144), v689);
															v1150 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1151 = add_r(splat(v655 as u32), v1150);
															v1152 = add_r(v1149, splat(4u32 as u32));
															{ let i = words1(v1152); stj_u32(v659, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v660 {
																(v1168, v1169) = (v659, splat(0u32 as u32));
																'l302: loop {
																	v1172 = add64(add64(splat64(v193 as u64), cat_w(v1149, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1172, cat_w(mul_r(splat(2u32 as u32), v1169), R([vdupq_n_u32(0); 1]))), v1168, splat(0u16 as u32));
																	v1177 = bic_r(v1168, v274);
																	v1178 = any(&v1177);
																	if v1178 {
																		v1194 = bsl_r(v1177, add_r(v1169, splat(1u32 as u32)), v1169);
																		if v1178 {
																			v1197 = (words1(v1194)[first(&v1177)] as u32);
																			if ((v1197 < 4u32)) {
																				(v1168, v1169) = (v1177, v1194);
																				continue 'l302;
																			} else {
																				break 'b303;
																			}
																		} else {
																			break 'b303;
																		}
																	} else {
																		break 'b303;
																	}
																}
															} else {
																break 'b303;
															}
														}
														'b328: {
															v1180 = bic_r(v659, v274);
															v1181 = add_r(v1149, splat(24u32 as u32));
															{ let i = words1(v1181); stj_u32(v1180, splat(9u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1185 = add_r(v1149, splat(28u32 as u32));
															{ let i = words1(v1185); stj_u32(v1180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1189 = any(&v1180);
															if v1189 {
																v1203 = 0u32;
																'l327: loop {
																	v1204 = add_r(v1149, splat(32u32 as u32));
																	v1205 = 4u32.wrapping_mul(v1203);
																	v1206 = add_r(v1204, splat(v1205 as u32));
																	v1208 = add64(splat64(v193 as u64), cat_w(v1206, R([vdupq_n_u32(0); 1])));
																	v1210 = if57d614049402f57(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1180, v185, v295, v300, add_r(v1151, v690), v1203);
																	v1211 = if57d614049402f57(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1180, v185, v295, v300, v1151, v1203);
																	{ let i = words1(v1206); stj_u32(v1180, sub_r(v1210, v1211), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1189 {
																		v1223 = v1203.wrapping_add(1u32);
																		if v1189 {
																			if ((v1223 < 9u32)) {
																				v1203 = v1223;
																				continue 'l327;
																			} else {
																				break 'b328;
																			}
																		} else {
																			break 'b328;
																		}
																	} else {
																		break 'b328;
																	}
																}
															} else {
																break 'b328;
															}
														}
														{ let i = words1(v1149); stj_u32(v1180, v691, |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1218 = and_r(v1180, v695);
														v1219 = any(&v1218);
														if v1219 {
															iab6705f811ebf50d(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1218, v193, v1149);
															break 'b291;
														} else {
															break 'b291;
														}
													} else {
														break 'b291;
													}
												}
												v1158 = fla(cx.fp as u64 + 34820, 8);
												v1159 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1160 = (((cx.fp as u64 + 34820).wrapping_add(first(&v268) as u64 * 8)) as *const u32).read_unaligned();
												v1161 = v654.wrapping_add(v1160);
												v1162 = fla(cx.fp as u64 + 35332, 8);
												v1163 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1164 = (((cx.fp as u64 + 35332).wrapping_add(first(&v268) as u64 * 8)) as *const u32).read_unaligned();
												v1165 = v655.wrapping_add(v1164);
												if v269 {
													v1234 = v653.wrapping_add(v110);
													if v269 {
														if ((v1234 < v295)) {
															(v653, v654, v655) = (v1234, v1161, v1165);
															continue 'l148;
														} else {
															break 'b143;
														}
													} else {
														break 'b143;
													}
												} else {
													break 'b143;
												}
											}
										} else {
											break 'b143;
										}
									} else {
										break 'b143;
									}
								}
								if v313 {
									v1242 = v193.wrapping_add(368u64);
									v1243 = (((v1242 as u64)) as *const u64).read_unaligned();
									(((v1242 as u64)) as *mut u64).write_unaligned(v1243.wrapping_add(((v406 as u64))));
									if ((v406 > v419)) {
										(((v441 as u64)) as *mut u64).write_unaligned(((v535.wrapping_add(v446.wrapping_mul(68u32)).wrapping_sub(384u32) as u64)));
										return;
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c88d1fdb40c2891(cx: Cx) {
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
	if29d7f01e486d6b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

