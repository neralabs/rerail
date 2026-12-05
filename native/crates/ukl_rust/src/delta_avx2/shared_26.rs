//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `named_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55badf41ff572e42(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v85: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v72: R<2>;
	let mut v75: u32;
	let mut v95: u32;
	v0 = k;
	v14 = fla(cx.fp as u64 + 7424, 12);
	zrob((cx.fp as u64 + 7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7428, 12);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v21, |j| (((cx.fp as u64 + 7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 7432, 12);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					'b10: {
						v33 = fla(cx.fp as u64 + 8448, 32);
						v35 = ((v32 as u64)).wrapping_mul(8u64);
						v36 = add64(v33, splat64(v35 as u64));
						v37 = lda_u64(a1, v0);
						v38 = lo::<1, 2>(v37);
						v40 = ((v28 as u64)).wrapping_mul(4u64);
						v42 = ld_u32(((cx.fp as u64 + 7424).wrapping_add((v40 as u64))) as *const u8, iota(0), 12);
						v43 = add_r(v42, splat(v32 as u32));
						v44 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v38, a2);
						v45 = fla(cx.fp as u64 + 17152, 80);
						v46 = (l64(a0)[first(&v0)] as u64);
						v48 = eq64(a0, splat64(v46 as u64));
						v49 = bic_r(v0, v48);
						v50 = any(&v49);
						if v50 {
							ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v44);
							v65 = fla(cx.fp as u64 + 29184, 80);
							cpyb((cx.fp as u64 + 17152), (cx.fp as u64 + 29184), &v0, 80);
							break 'b10;
						} else {
							ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v46, v44);
							v69 = fla(cx.fp as u64 + 29184, 80);
							cpyb((cx.fp as u64 + 17152), (cx.fp as u64 + 29184), &v0, 80);
							break 'b10;
						}
					}
					v72 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v45, a2, v43);
					{ let i = words1(iota(0)); stj_u64(v0, v72, |j| (((cx.fp as u64 + 8448).wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					if v30 {
						v75 = v32.wrapping_add(1u32);
						if v30 {
							if ((v75 < 4u32)) {
								v32 = v75;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b11: {
			v53 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v54 = lo::<1, 2>(v53);
			v55 = fla(cx.fp as u64 + 8448, 32);
			v56 = fla(cx.fp as u64 + 9472, 12);
			v57 = i82845bb43f5d7793(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v54, v55, v56);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v85 = bsl_r(v59, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v88 = add64(a3, splat64((((v28 as u64)).wrapping_mul(4u64)) as u64));
				v89 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 12);
				sta_u32(v88, v59, v89);
				v93 = v85;
				break 'b11;
			} else {
				v93 = v29;
				break 'b11;
			}
		}
		if v30 {
			v95 = v28.wrapping_add(1u32);
			if v30 {
				if ((v95 < 3u32)) {
					(v28, v29) = (v95, v93);
					continue 'l1;
				} else {
					return v93;
				}
			} else {
				return v93;
			}
		} else {
			return v93;
		}
	}
}

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55c0de7d497c004c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		ic7ae3f4e95abbb5a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28416, 104);
		i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v42 as u64), v10, v47);
		v50 = fla(cx.fp as u64 + 57856, 104);
		cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
		cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
		v54 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v56 = lda_u32(add64(v54, splat64(8u64 as u64)), v3);
		v58 = cne_r(v56, splat(0u32 as u32));
		v59 = bic_r(v3, v58);
		v60 = any(&v59);
		if v60 {
			v62 = fla(cx.fp as u64 + 25188, 104);
			v63 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v65 = cne_r(v63, splat(0u32 as u32));
			v66 = and_r(v59, v65);
			v67 = bic_r(v59, v65);
			v68 = ld_u64(((cx.fp as u64 + 25088)) as *const u8, iota(0), 104);
			v69 = fla(cx.fp as u64 + 25148, 104);
			v70 = ld_u32(((cx.fp as u64 + 25148)) as *const u8, iota(0), 104);
			v74 = lda_u32(add64(v68, cat_w(add_r(v70, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v66);
			v76 = bsl_r(v59, bsl_r(v67, splat(0u32 as u32), v74), splat(0u32 as u32));
			v79 = v76;
			break 'b6;
		} else {
			v79 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v79;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55c7f7896ee6a3e4(cx: Cx) {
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
	i838c27ac3e1c3918(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d14f44ebbc9e35(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v38: R<1>;
	let mut v47: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v102: R<1>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = ld_u8(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
		v26 = and_r(v17, ceq_r(v22, splat((43i64 as i32) as u32)));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, add_r(a1, splat(1u32 as u32)), a1);
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 1]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<1, 2>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55e0aacc2879737a(cx: Cx) {
	let mut v14: R<1>;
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
	let mut v43: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: bool;
	let mut v65: i32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v111: u32;
	let mut v92: u32;
	let mut v97: u32;
	let mut v115: u32;
	let mut v119: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v141: u32;
	let mut v142: bool;
	let mut v156: R<1>;
	let mut v153: u32;
	let mut v154: bool;
	let mut v147: u32;
	let mut v148: bool;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v161: u32;
	let mut v163: R<1>;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u32;
	let mut v190: u32;
	let mut v173: u32;
	let mut v167: i32;
	let mut v169: R<1>;
	let mut v195: u32;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v212: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v230: u64;
	let mut v231: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v726: u64;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v730: u64;
	let mut v731: u32;
	let mut v732: i64;
	let mut v736: i64;
	let mut v734: i64;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v738: u64;
	let mut v740: u32;
	let mut v743: u64;
	let mut v746: u64;
	let mut v267: u32;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: u64;
	let mut v280: u32;
	let mut v281: R<2>;
	let mut v344: R<2>;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v351: R<1>;
	let mut v347: R<2>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v396: R<1>;
	let mut v286: u32;
	let mut v294: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: u32;
	let mut v296: u64;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: u64;
	let mut v307: u32;
	let mut v308: R<2>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v313: u32;
	let mut v321: u32;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v323: u64;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v521: u32;
	let mut v528: u32;
	let mut v529: R<1>;
	let mut v523: u32;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v336: u32;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v445: R<1>;
	let mut v446: u32;
	let mut v447: R<1>;
	let mut v580: u32;
	let mut v539: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: u32;
	let mut v581: bool;
	let mut v545: bool;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v502: u32;
	let mut v477: R<2>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v486: R<2>;
	let mut v490: u32;
	let mut v583: R<2>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v547: R<1>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v493: u32;
	let mut v494: u32;
	let mut v590: R<1>;
	let mut v560: R<2>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v548: R<1>;
	let mut v549: u32;
	let mut v497: u64;
	let mut v498: u32;
	let mut v500: u32;
	let mut v592: u32;
	let mut v599: u32;
	let mut v594: u32;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v575: R<1>;
	let mut v513: u32;
	let mut v600: u32;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v644: R<1>;
	let mut v646: R<2>;
	let mut v647: u64;
	let mut v648: u32;
	let mut v649: R<2>;
	let mut v654: R<1>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<1>;
	let mut v663: R<1>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<1>;
	let mut v672: R<1>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v681: R<1>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<1>;
	let mut v690: R<1>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v699: R<1>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<1>;
	let mut v708: R<1>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v609: R<2>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v614: bool;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v616: R<1>;
	let mut v617: u32;
	let mut v636: R<1>;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
		v15 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as u64);
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v48 = (cx.tg as u64 + 0);
		v49 = 0u32;
		v59 = false;
		v65 = 0i32;
		v68 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v18.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v42 != 0)) {
			v74 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v78 = (((v42.wrapping_add((((v43 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v74 >= v78)) {
				return;
			} else {
				v83 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v88 = (((v42.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v83 >= v88)) {
					return;
				} else {
					v92 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v97 = (((v42.wrapping_add((((v43.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v92 >= v97)) {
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
	v102 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v103 = iota(cx.lid0);
	v104 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v105 = (cx.fp as u64 + 16896);
	v106 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v15, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41);
	v108 = (cx.fp as u64 + 52736);
	{ let f = [(v108 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v106 as u64) as *mut u8, 176); }
	{ let f = [(v106 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v105 as u64) as *mut u8, 176); }
	v111 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v20, v18, v102);
	if ((v111 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v115 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v20, v18, v111);
			v119 = v16.wrapping_add((((v111.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v122 = v17.wrapping_add(((v111.wrapping_mul(v70) as u64)));
			v128 = ((v111.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v129 = v19.wrapping_add(v128);
			v130 = v20.wrapping_add(v128);
			v131 = v102.wrapping_sub(v115);
			v133 = ceq_r(v103, splat(0u32 as u32));
			v134 = any(&v133);
			if v134 {
				'b17: {
					v136 = v48.wrapping_add(0u64);
					v141 = (((v129.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v142 = (v131 >= v141);
					if v142 {
						v156 = splat(if v142 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v153 = (((v130.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v154 = (v153 != 0u32);
							if v154 {
								v165 = splat(if v154 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v161 = (((v130.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v163 = bsl_r(v133, splat(if ((v161 != 0u32)) { u32::MAX } else { 0 }), splat(if v154 { u32::MAX } else { 0 }));
								v165 = v163;
								break 'b24;
							}
						}
						v167 = (words1(and_r(v165, splat(1)))[first(&v133)] as i32);
						v169 = bsl_r(v133, splat(if ((v167 != 0)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
						v156 = v169;
						break 'b17;
					}
				}
				'b27: {
					v157 = (words1(v156)[first(&v133)] != 0);
					if v157 {
						v173 = 1u32;
						break 'b27;
					} else {
						v173 = 0u32;
						break 'b27;
					}
				}
				(((v136 as u64)) as *mut u32).write_unaligned(v173);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v147 = (((v48.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v148 = (v147 != 0u32);
		if v148 {
			return;
		} else {
			'b28: {
				v177 = (cx.fp as u64 + 29184);
				{ let f = [(v122 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v177 as u64) as *mut u8, 24); }
				v180 = (((v119.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v181 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v105, v180);
				v183 = (((v119.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v184 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v14, v105, v183);
				v185 = (((v177 as u64)) as *const u64).read_unaligned();
				v186 = (v185 as u32);
				v188 = (((v181.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v190 = (((v181.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v188 < v190)) {
					v195 = v188;
					break 'b28;
				} else {
					v195 = v190;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v195)) {
					(v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (0u32, splat(v65 as u32), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), 4294967295u32, splat(v49 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v213 = add_r(splat(v198 as u32), v103);
							v214 = clt_r(v213, splat(v195 as u32));
							v215 = v214;
							v216 = any(&v215);
							if v216 {
								v230 = (((v181.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v231 = mul_r(splat(4u32 as u32), v213);
								v236 = ld_u32((0u64.wrapping_add((v230 as u64)).wrapping_add((v181 as u64))) as *const u8, ix_on(v215, v231), 1);
								v237 = bsl_r(v215, v236, v199);
								v239 = bsl_r(v215, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v237.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v214);
								(v242, v243) = (v239, v237);
								break 'b37;
							} else {
								(v242, v243) = (v214, v199);
								break 'b37;
							}
						}
						'b45: {
							v244 = v242;
							v245 = any(&v244);
							if v245 {
								'b47: {
									v247 = (cx.fp as u64 + 29196);
									v248 = (((v247 as u64)) as *const u32).read_unaligned();
									v249 = fla(cx.fp as u64 + 32256, 12);
									v250 = fla(cx.fp as u64 + 35840, 176);
									cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v105 as u64); 8], &v244, 176);
									if v245 {
										v267 = 0u32;
										'l46: loop {
											v268 = fla(cx.fp as u64 + 42752, 32);
											v270 = ((v267 as u64)).wrapping_mul(8u64);
											v271 = add64(v268, splat64(v270 as u64));
											v273 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v244, v181, v213, v248.wrapping_add(v267));
											{ let i = words1(iota(0)); stj_u64(v244, v273, |j| (((cx.fp as u64 + 42752).wrapping_add((v270 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v245 {
												v286 = v267.wrapping_add(1u32);
												if v245 {
													if ((v286 < 4u32)) {
														v267 = v286;
														continue 'l46;
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											} else {
												break 'b47;
											}
										}
									} else {
										break 'b47;
									}
								}
								'b59: {
									v276 = fla(cx.fp as u64 + 42752, 32);
									v277 = i82845bb43f5d7793(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v244, v250, splat(v186 as u32), v276, v249);
									v278 = bsl_r(v244, v277, splat(if false { u32::MAX } else { 0 }));
									v279 = (cx.fp as u64 + 29200);
									v280 = (((v279 as u64)) as *const u32).read_unaligned();
									v281 = fla(cx.fp as u64 + 32768, 12);
									cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v105 as u64); 8], &v244, 176);
									if v245 {
										v294 = 0u32;
										'l58: loop {
											v296 = ((v294 as u64)).wrapping_mul(8u64);
											v297 = add64(v276, splat64(v296 as u64));
											v299 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v244, v181, v213, v280.wrapping_add(v294));
											{ let i = words1(iota(0)); stj_u64(v244, v299, |j| (((cx.fp as u64 + 42752).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v245 {
												v313 = v294.wrapping_add(1u32);
												if v245 {
													if ((v313 < 4u32)) {
														v294 = v313;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								'b76: {
									v302 = i82845bb43f5d7793(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v244, v250, splat(v186 as u32), v276, v281);
									v303 = bsl_r(v244, v302, v200);
									v305 = bsl_r(v244, and_r(v303, v278), splat(if false { u32::MAX } else { 0 }));
									v306 = (cx.fp as u64 + 29204);
									v307 = (((v306 as u64)) as *const u32).read_unaligned();
									v308 = fla(cx.fp as u64 + 33280, 12);
									cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v105 as u64); 8], &v244, 176);
									if v245 {
										v321 = 0u32;
										'l75: loop {
											v323 = ((v321 as u64)).wrapping_mul(8u64);
											v324 = add64(v276, splat64(v323 as u64));
											v326 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v244, v181, v213, v307.wrapping_add(v321));
											{ let i = words1(iota(0)); stj_u64(v244, v326, |j| (((cx.fp as u64 + 42752).wrapping_add((v323 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v245 {
												v336 = v321.wrapping_add(1u32);
												if v245 {
													if ((v336 < 4u32)) {
														v321 = v336;
														continue 'l75;
													} else {
														break 'b76;
													}
												} else {
													break 'b76;
												}
											} else {
												break 'b76;
											}
										}
									} else {
										break 'b76;
									}
								}
								v329 = i82845bb43f5d7793(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v244, v250, splat(v186 as u32), v276, v308);
								v330 = bsl_r(v244, v329, v201);
								v332 = bsl_r(v244, and_r(v330, v305), splat(if false { u32::MAX } else { 0 }));
								(v254, v255, v256) = (v332, v303, v330);
								break 'b45;
							} else {
								(v254, v255, v256) = (splat(if false { u32::MAX } else { 0 }), v200, v201);
								break 'b45;
							}
						}
						'b70: {
							v257 = fla(cx.fp as u64 + 34304, 8);
							v258 = v254;
							v259 = bic_r(v14, v258);
							v261 = bsl_r(v259, splat(0u32 as u32), bsl_r(v258, splat(1u32 as u32), v202));
							v262 = and_r(v103, splat(7));
							v263 = R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-3))));
							v264 = v104.checked_div(8u32).unwrap_or(0);
							v265 = (v264 <= 1u32);
							if v265 {
								v344 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v349, v350, v351) = (v261, 1u32, v203);
								'l54: loop {
									v352 = { let v = words1(v349); let l = words1(splat(v350 as u32)); let b = bits(&v14); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v353 = iota(cx.lid0 % 32);
									v355 = cge_r(v353, splat(v350 as u32));
									v356 = bic_r(v14, v355);
									v358 = bsl_r(v356, v349, bsl_r(v355, v352, v351));
									v360 = cge_r(v262, splat(v350 as u32));
									v362 = bsl_r(v360, add_r(v349, v358), v349);
									v363 = v350.wrapping_shl(1u32 as u32);
									if ((v363 < 8u32)) {
										(v349, v350, v351) = (v362, v363, v358);
										continue 'l54;
									} else {
										v367 = { let v = words1(v362); let l = words1(splat(7u32 as u32)); let b = bits(&v14); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v367; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
										v369 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v362, v261), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v372 = fla(cx.fp as u64 + 37636, 8);
										v373 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
										v374 = (((cx.fp as u64 + 37888).wrapping_add(first(&v14) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v374 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v376 = fla(cx.fp as u64 + 38912, 8);
										cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 37632), &v14, 8);
										(v379, v380, v381, v382) = (v358, v204, v205, v206);
										break 'b70;
									}
								}
							} else {
								v347 = fla(cx.fp as u64 + 37888, 4);
								(v394, v395, v396) = (v261, 1u32, v204);
								'l55: loop {
									v397 = { let v = words1(v394); let l = words1(splat(v395 as u32)); let b = bits(&v14); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v398 = iota(cx.lid0 % 32);
									v400 = cge_r(v398, splat(v395 as u32));
									v401 = bic_r(v14, v400);
									v403 = bsl_r(v401, v394, bsl_r(v400, v397, v396));
									v405 = cge_r(v262, splat(v395 as u32));
									v407 = bsl_r(v405, add_r(v394, v403), v394);
									v408 = v395.wrapping_shl(1u32 as u32);
									if ((v408 < 8u32)) {
										(v394, v395, v396) = (v407, v408, v403);
										continue 'l55;
									} else {
										'b79: {
											{ let v: R<1> = v407; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
											v414 = ceq_r(v262, splat(7u32 as u32));
											v415 = any(&v414);
											if v415 {
												v419 = add64(splat64(v48 as u64), mul64(cat_w(v263, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v420 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(v263); stj_u32(v414, v420, |j| ((0u64.wrapping_add((v48 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b79;
											} else {
												break 'b79;
											}
										}
										'b110: {
											if ((v264 <= 8u32)) {
												v428 = clt_r(v262, splat(v264 as u32));
												v429 = bic_r(v14, v428);
												v433 = ld_u32(base_on(&v428, 0u64.wrapping_add((v48 as u64))), ix_on(v428, v262), 4);
												v435 = bsl_r(v429, splat(0u32 as u32), bsl_r(v428, v433, v205));
												(v445, v446, v447) = (v435, 1u32, v206);
												'l94: loop {
													v448 = { let v = words1(v445); let l = words1(splat(v446 as u32)); let b = bits(&v14); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v450 = cge_r(v398, splat(v446 as u32));
													v451 = bic_r(v14, v450);
													v453 = bsl_r(v451, v445, bsl_r(v450, v448, v447));
													v455 = cge_r(v262, splat(v446 as u32));
													v457 = bsl_r(v455, add_r(v445, v453), v445);
													v458 = v446.wrapping_shl(1u32 as u32);
													if ((v458 < 8u32)) {
														(v445, v446, v447) = (v457, v458, v453);
														continue 'l94;
													} else {
														v462 = fla(cx.fp as u64 + 37632, 8);
														v463 = sub_r(v457, v435);
														v465 = { let v = words1(v463); let l = words1(and_r(v263, splat(7u32 as u32))); let b = bits(&v14); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v466 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v465, v466), v261), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v470 = fla(cx.fp as u64 + 37636, 8);
														v471 = { let v = words1(v457); let l = words1(splat(7u32 as u32)); let b = bits(&v14); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v471, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v438, v439) = (v435, v453);
														break 'b110;
													}
												}
											} else {
												'b105: {
													if v134 {
														'b113: {
															if v134 {
																if ((0u32 < v264)) {
																	(v493, v494) = (0u32, 0u32);
																	'l118: loop {
																		v497 = v48.wrapping_add((((v493 as u64)).wrapping_mul(4u64)));
																		v498 = (((v497 as u64)) as *const u32).read_unaligned();
																		(((v497 as u64)) as *mut u32).write_unaligned(v494);
																		v500 = v494.wrapping_add(v498);
																		if v134 {
																			v513 = v493.wrapping_add(1u32);
																			if v134 {
																				if ((v513 < v264)) {
																					(v493, v494) = (v513, v500);
																					continue 'l118;
																				} else {
																					v502 = v500;
																					break 'b113;
																				}
																			} else {
																				v502 = v500;
																				break 'b113;
																			}
																		} else {
																			v502 = v500;
																			break 'b113;
																		}
																	}
																} else {
																	v502 = 0u32;
																	break 'b113;
																}
															} else {
																v502 = 0u32;
																break 'b113;
															}
														}
														(((v48.wrapping_add((((v264 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v502);
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v477 = fla(cx.fp as u64 + 37632, 8);
												v481 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, v263, 4);
												v482 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v481, v482), v261), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v486 = fla(cx.fp as u64 + 37636, 8);
												v490 = (((v48.wrapping_add((((v264 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v490 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v438, v439) = (v205, v206);
												break 'b110;
											}
										}
										v441 = fla(cx.fp as u64 + 37632, 8);
										v442 = fla(cx.fp as u64 + 38912, 8);
										cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 37632), &v14, 8);
										(v379, v380, v381, v382) = (v203, v403, v438, v439);
										break 'b70;
									}
								}
							}
						}
						'b84: {
							v383 = fla(cx.fp as u64 + 38912, 8);
							v384 = fla(cx.fp as u64 + 34560, 8);
							cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 38912), &v14, 8);
							cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 34560), &v14, 8);
							v389 = and_r(v242, ceq_r(v254, R([vdupq_n_u32(0); 1])));
							v390 = bic_r(v14, v389);
							v392 = bsl_r(v390, splat(4294967295u32 as u32), bsl_r(v389, v213, v207));
							if v265 {
								v521 = { let v = words1(v392); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v528, v529) = (v521, v208);
								break 'b84;
							} else {
								'b93: {
									v523 = { let v = words1(v392); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v525 = ceq_r(v262, splat(0u32 as u32));
									v526 = any(&v525);
									if v526 {
										{ let i = words1(v263); stj_u32(v525, splat(v523 as u32), |j| ((0u64.wrapping_add((v48 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b93;
									} else {
										break 'b93;
									}
								}
								v539 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v542, v543, v544) = (v14, v262, v208);
								'l100: loop {
									'b117: {
										v545 = any(&v542);
										if v545 {
											v553 = clt_r(v543, splat(v264 as u32));
											v554 = and_r(v542, v553);
											v555 = any(&v554);
											if v555 {
												v560 = add64(splat64(v48 as u64), mul64(cat_w(v543, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v561 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v554, v543), 4);
												v562 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v564 = clt_r(v561, v562);
												v565 = and_r(v554, v564);
												v566 = bic_r(v554, v564);
												v567 = ld_u32(base_on(&v565, 0u64.wrapping_add((v48 as u64))), ix_on(v565, v543), 4);
												v568 = bsl_r(v565, v567, v544);
												v569 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v570 = bsl_r(v566, v569, v568);
												{ let i = words1(iota(0)); stj_u32(v554, v570, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v555 {
													v575 = bsl_r(v554, add_r(v543, splat(8u32 as u32)), v543);
													(v542, v543, v544) = (v554, v575, v570);
													continue 'l100;
												} else {
													v547 = v570;
													break 'b117;
												}
											} else {
												v547 = v544;
												break 'b117;
											}
										} else {
											v547 = v544;
											break 'b117;
										}
									}
									v548 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v549 = { let v = words1(v548); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v528, v529) = (v549, v547);
									break 'b84;
								}
							}
						}
						'b99: {
							if ((v528 < v209)) {
								v580 = v528;
								break 'b99;
							} else {
								v580 = v209;
								break 'b99;
							}
						}
						'b114: {
							v581 = any(&v258);
							if v581 {
								v583 = fla(cx.fp as u64 + 33288, 12);
								v584 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v586 = bsl_r(v258, R(core::array::from_fn(|r| vshlq_u32(v584.0[r], vdupq_n_s32(-3)))), v210);
								v589 = v586;
								break 'b114;
							} else {
								v589 = v210;
								break 'b114;
							}
						}
						'b125: {
							v590 = bsl_r(v259, splat(0u32 as u32), v589);
							if v265 {
								v592 = { let v = words1(v590); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v599 = v592;
								break 'b125;
							} else {
								'b132: {
									v594 = { let v = words1(v590); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v596 = ceq_r(v262, splat(0u32 as u32));
									v597 = any(&v596);
									if v597 {
										{ let i = words1(v263); stj_u32(v596, splat(v594 as u32), |j| ((0u64.wrapping_add((v48 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b132;
									} else {
										break 'b132;
									}
								}
								v609 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v612, v613) = (v14, v262);
								'l136: loop {
									'b143: {
										v614 = any(&v612);
										if v614 {
											v621 = clt_r(v613, splat(v264 as u32));
											v622 = and_r(v612, v621);
											v623 = any(&v622);
											if v623 {
												v629 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v622, v613), 4);
												v630 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stj_u32(v622, add_r(v630, v629), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v623 {
													v636 = bsl_r(v622, add_r(v613, splat(8u32 as u32)), v613);
													(v612, v613) = (v622, v636);
													continue 'l136;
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
									v616 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v617 = { let v = words1(v616); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v599 = v617;
									break 'b125;
								}
							}
						}
						'b135: {
							v600 = v211.wrapping_add(v599);
							if v581 {
								v639 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v641 = mul_r(splat(8u32 as u32), add_r(splat(v212 as u32), v639));
								v644 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v641, splat(0u32 as u32))));
								v646 = add64(splat64(v184 as u64), cat_w(v644, R([vdupq_n_u32(0); 1])));
								v647 = (cx.fp as u64 + 29192);
								v648 = (((v647 as u64)) as *const u32).read_unaligned();
								v649 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v258, v181, v213, v648);
								{ let i = words1(v644); stj_u64(v258, v649, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v654 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v641, splat(1u32 as u32))));
								v656 = add64(splat64(v184 as u64), cat_w(v654, R([vdupq_n_u32(0); 1])));
								v657 = fla(cx.fp as u64 + 32256, 12);
								v658 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words1(v654); stj_u64(v258, cat_w(v658, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v663 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v641, splat(2u32 as u32))));
								v665 = add64(splat64(v184 as u64), cat_w(v663, R([vdupq_n_u32(0); 1])));
								v666 = fla(cx.fp as u64 + 32768, 12);
								v667 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words1(v663); stj_u64(v258, cat_w(v667, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v672 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v641, splat(3u32 as u32))));
								v674 = add64(splat64(v184 as u64), cat_w(v672, R([vdupq_n_u32(0); 1])));
								v675 = fla(cx.fp as u64 + 33280, 12);
								v676 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words1(v672); stj_u64(v258, cat_w(v676, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v681 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v641, splat(4u32 as u32))));
								v683 = add64(splat64(v184 as u64), cat_w(v681, R([vdupq_n_u32(0); 1])));
								v684 = fla(cx.fp as u64 + 32260, 12);
								v685 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words1(v681); stj_u64(v258, cat_w(v685, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v690 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v641, splat(5u32 as u32))));
								v692 = add64(splat64(v184 as u64), cat_w(v690, R([vdupq_n_u32(0); 1])));
								v693 = fla(cx.fp as u64 + 32264, 12);
								v694 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words1(v690); stj_u64(v258, cat_w(v694, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v699 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v641, splat(6u32 as u32))));
								v701 = add64(splat64(v184 as u64), cat_w(v699, R([vdupq_n_u32(0); 1])));
								v702 = fla(cx.fp as u64 + 32772, 12);
								v703 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words1(v699); stj_u64(v258, cat_w(v703, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v708 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v641, splat(7u32 as u32))));
								v710 = add64(splat64(v184 as u64), cat_w(v708, R([vdupq_n_u32(0); 1])));
								v711 = fla(cx.fp as u64 + 32776, 12);
								v712 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words1(v708); stj_u64(v258, cat_w(v712, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b135;
							} else {
								break 'b135;
							}
						}
						v717 = fla(cx.fp as u64 + 34308, 8);
						v718 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v719 = (((cx.fp as u64 + 34308).wrapping_add(first(&v14) as u64 * 8)) as *const u32).read_unaligned();
						v720 = v212.wrapping_add(v719);
						v721 = v198.wrapping_add(v104);
						if ((v721 < v195)) {
							(v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210, v211, v212) = (v721, v243, v255, v256, v261, v379, v380, v381, v382, v392, v529, v580, v590, v600, v720);
							continue 'l31;
						} else {
							(v218, v219, v220) = (v580, v720, v600);
							break 'b32;
						}
					}
				} else {
					(v218, v219, v220) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v223 = cne_r(v103, splat(0u32 as u32));
			v224 = bic_r(v14, v223);
			v225 = any(&v224);
			if v225 {
				'b42: {
					v726 = v184.wrapping_add(336u64);
					if ((v218 != 4294967295u32)) {
						v730 = (cx.fp as u64 + 29192);
						v731 = (((v730 as u64)) as *const u32).read_unaligned();
						v732 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v224, v181, v218, v731);
						v736 = v732;
						break 'b42;
					} else {
						v734 = (9223372036854775808u64 as i64);
						v736 = v734;
						break 'b42;
					}
				}
				(((v726 as u64)) as *mut i64).write_unaligned(v736);
				v738 = v184.wrapping_add(320u64);
				v740 = 32u32.wrapping_add(64u32.wrapping_mul(v219));
				(((v738 as u64)) as *mut u64).write_unaligned(((v740 as u64)));
				v743 = v184.wrapping_add(328u64);
				(((v743 as u64)) as *mut u64).write_unaligned(((v219 as u64)));
				v746 = v184.wrapping_add(344u64);
				(((v746 as u64)) as *mut u64).write_unaligned(((v220 as u64)));
				(((v130.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v740);
				return;
			} else {
				return;
			}
		}
	}
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55ec1b4c8cf795ec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = if90b96f63ff7f142(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i561b1cb7dcae4695(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
			v23 = i32b82f359b0b7781(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = ia8bf704212735f72(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i565054571764f59c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v0);
			v22 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			v27 = lda_u32(add64(v20, mul64(cat_w(add_r(v22, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v0);
			v28 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v27);
			v30 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v28, and_r(a3, splat(268435455u32 as u32)), a4);
			v34 = v30;
			break 'b3;
		} else {
			v32 = ia8ec64c0e5ff0367(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, a2, a3, a4);
			v34 = v32;
			break 'b3;
		}
	}
	return v34;
}

/// `ix_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i565079d31272bfae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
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
		v8 = fla(cx.fp as u64 + 6912, 472);
		v9 = fla(cx.fp as u64 + 22016, 216);
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
			v17 = fla(cx.fp as u64 + 67584, 216);
			cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 67584), &v1, 216);
			break 'b3;
		} else {
			i694b21298f970716(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10);
			v21 = (cx.fp as u64 + 67584);
			cpy(at((cx.fp as u64 + 22016), iota(0), 216), [(v21 as u64); 8], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 6912), iota(0), 472), at((cx.fp as u64 + 22016), iota(0), 216), &v1, 216);
		v25 = fla(cx.fp as u64 + 7128, 472);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words1(iota(0)); stj_u32(v1, (lo::<1, 2>(v27)), |j| (((cx.fp as u64 + 7128)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla(cx.fp as u64 + 28928, 240);
		v32 = (l64(a1)[first(&v1)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			i6df03863e247ecfb(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, a1);
			v40 = fla(cx.fp as u64 + 69120, 240);
			cpyb((cx.fp as u64 + 28928), (cx.fp as u64 + 69120), &v1, 240);
			break 'b6;
		} else {
			id852a85fa59428d3(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10, v32);
			v44 = (cx.fp as u64 + 69120);
			cpy(at((cx.fp as u64 + 28928), iota(0), 240), [(v44 as u64); 8], &v1, 240);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 6912).wrapping_add(232u64), iota(0), 472), at((cx.fp as u64 + 28928), iota(0), 240), &v1, 240);
	v48 = fla(cx.fp as u64 + 7132, 472);
	v49 = i2a2498295c1a19b6(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v30);
	{ let i = words1(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64 + 7132)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 7136, 472);
	v52 = ld_u32(((cx.fp as u64 + 7128)) as *const u8, iota(0), 472);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64 + 7136)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7140, 472);
	{ let i = words1(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
				v68 = ld_u32(((cx.fp as u64 + 7132)) as *const u8, iota(0), 472);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
					{ let i = words1(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla(cx.fp as u64 + 36864, 472);
		cpyb((cx.fp as u64 + 36864), (cx.fp as u64 + 6912), &v1, 472);
		return ;
	}
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56be03f47a7ffdcf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = id51b79007ded254b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cand_id`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56dd8faaab5834db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v29: R<1>;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	'b3: {
		v0 = k;
		v5 = 0u32;
		v11 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v13 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		if v11 {
			v29 = a2;
			break 'b3;
		} else {
			v21 = v13.wrapping_sub(v15);
			v23 = clt_r(a2, splat(v21 as u32));
			v24 = and_r(v0, v23);
			v25 = add_r(splat(v15 as u32), a2);
			v26 = bic_r(v0, v24);
			v27 = any(&v26);
			if v27 {
				v32 = bsl_r(v26, sub_r(a2, splat(v21 as u32)), a2);
				(v35, v36, v37, v38, v39, v40) = (v26, splat(v17 as u32), v32, splat(v5 as u32), v25, v24);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v46 = cne_r(v36, splat(v18 as u32));
							v49 = and_r(v46, cne_r(v36, splat(4294967295u32 as u32)));
							v50 = and_r(v35, v49);
							v51 = any(&v50);
							if v51 {
								'b14: {
									v54 = fla(cx.fp as u64 + 6912, 80);
									v55 = fla(cx.fp as u64 + 9472, 80);
									ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v50, a0, v36);
									v57 = fla(cx.fp as u64 + 22016, 80);
									cpyb((cx.fp as u64 + 9472), (cx.fp as u64 + 22016), &v50, 80);
									cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 9472), &v50, 80);
									v60 = iefc178e6637cfa91(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v50, v54);
									v62 = clt_r(v37, v60);
									v63 = and_r(v50, v62);
									v64 = any(&v63);
									if v64 {
										v67 = i80f6d1b70db0c549(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v63, splat64(a0 as u64), v54, v37);
										v69 = clt_r(v67, splat(v15 as u32));
										v70 = and_r(v63, v69);
										v71 = bic_r(v63, v69);
										v73 = bsl_r(v71, splat(4294967295u32 as u32), bsl_r(v70, v67, v38));
										v74 = bsl_r(v63, v73, v39);
										v75 = orr_r(v40, v63);
										(v78, v79, v80) = (v75, v73, v74);
										break 'b14;
									} else {
										(v78, v79, v80) = (v40, v38, v39);
										break 'b14;
									}
								}
								v81 = bic_r(v50, v78);
								v83 = bsl_r(v81, sub_r(v37, v60), v37);
								v84 = fla(cx.fp as u64 + 6964, 80);
								v85 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
								v86 = bsl_r(v81, v85, v36);
								(v35, v36, v37, v38, v39, v40) = (v81, v86, v83, v79, v80, v78);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v43 = bic_r(v26, v40);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v39);
					v29 = v44;
					break 'b3;
				}
			} else {
				v29 = v25;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56e52d501d8b9ef5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: R<1>;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i35d5aa60148313fb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		if ((v20 == 0u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v24 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19, a4);
			v28 = (((a0.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a1, splat(v28 as u32));
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i571e72e0d83d0344(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: i64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: u64;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	'b5: {
		v0 = k;
		v15 = 0i64;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v22 = add64(a0, splat64(184u64 as u64));
			v23 = lda_u32(v22, v0);
			v25 = ceq_r(v23, splat(4294967295u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v28 = any(&v27);
			if v28 {
				'b8: {
					v34 = fla(cx.fp as u64 + 7936, 352);
					v35 = lda_u32(v22, v27);
					v36 = fla(cx.fp as u64 + 19200, 352);
					v37 = (l64(a0)[first(&v27)] as u64);
					v39 = eq64(a0, splat64(v37 as u64));
					v40 = bic_r(v27, v39);
					v41 = any(&v40);
					if v41 {
						v44 = (words1(v35)[first(&v27)] as u32);
						ic31d75274601bc59(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v27, a0, v44, 0u32, a1, 1u32, a2);
						v46 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v27, 352);
						break 'b8;
					} else {
						v49 = (words1(v35)[first(&v27)] as u32);
						if986ce9ee5d585f6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v27, v37, v49, 0u32, a1, 1u32, a2);
						v51 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v27, 352);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v27, 352);
				v55 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v27, v34);
				(v57, v58, v59, v60, v61, v62, v63, v64) = (v27, v55, splat64(v15 as u64), splat64(v15 as u64), splat64(v15 as u64), splat64(v15 as u64), splat(4294967295u32 as u32), v26);
				'l9: loop {
					'b14: {
						v65 = any(&v57);
						if v65 {
							v73 = cne_r(v58, splat(4294967295u32 as u32));
							v74 = and_r(v57, v73);
							v75 = any(&v74);
							if v75 {
								'b17: {
									v78 = lda_u32(v22, v74);
									v79 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v74, a0, v78, v58);
									v80 = fla(cx.fp as u64 + 37632, 80);
									v81 = (l64(a0)[first(&v74)] as u64);
									v83 = eq64(a0, splat64(v81 as u64));
									v84 = bic_r(v74, v83);
									v85 = any(&v84);
									if v85 {
										ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v74, a0, v79);
										v89 = fla(cx.fp as u64 + 49664, 80);
										cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v74, 80);
										break 'b17;
									} else {
										ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v74, v81, v79);
										v93 = fla(cx.fp as u64 + 49664, 80);
										cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v74, 80);
										break 'b17;
									}
								}
								'b22: {
									v96 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v74, v80, v58, splat(2u32 as u32));
									v97 = bsl_w(v74, v96, v59);
									v98 = eq64(v97, a3);
									v99 = v98;
									v100 = and_r(v74, v99);
									v101 = any(&v100);
									if v101 {
										'b23: {
											v103 = lda_u32(v22, v100);
											v104 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v100, a0, v103, v58);
											v105 = (l64(a0)[first(&v100)] as u64);
											v107 = eq64(a0, splat64(v105 as u64));
											v108 = bic_r(v100, v107);
											v109 = any(&v108);
											if v109 {
												ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v100, a0, v104);
												v119 = fla(cx.fp as u64 + 49664, 80);
												cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v100, 80);
												break 'b23;
											} else {
												ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v100, v105, v104);
												v123 = fla(cx.fp as u64 + 49664, 80);
												cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v100, 80);
												break 'b23;
											}
										}
										v126 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v100, v80, v58, splat(3u32 as u32));
										v127 = bsl_w(v100, v126, v60);
										v129 = bsl_r(v100, eq64(v127, a4), v98);
										(v112, v113) = (v129, v127);
										break 'b22;
									} else {
										(v112, v113) = (v98, v60);
										break 'b22;
									}
								}
								'b28: {
									v114 = v112;
									v115 = and_r(v74, v114);
									v116 = any(&v115);
									if v116 {
										'b29: {
											v131 = lda_u32(v22, v115);
											v132 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v115, a0, v131, v58);
											v133 = (l64(a0)[first(&v115)] as u64);
											v135 = eq64(a0, splat64(v133 as u64));
											v136 = bic_r(v115, v135);
											v137 = any(&v136);
											if v137 {
												ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v115, a0, v132);
												v147 = fla(cx.fp as u64 + 49664, 80);
												cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v115, 80);
												break 'b29;
											} else {
												ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v115, v133, v132);
												v151 = fla(cx.fp as u64 + 49664, 80);
												cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v115, 80);
												break 'b29;
											}
										}
										v154 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v115, v80, v58, splat(4u32 as u32));
										v155 = bsl_w(v115, v154, v61);
										v158 = bsl_r(v115, eq64(v155, cat_w(a5, R([vdupq_n_u32(0); 1]))), v112);
										(v140, v141) = (v158, v155);
										break 'b28;
									} else {
										(v140, v141) = (v112, v61);
										break 'b28;
									}
								}
								'b34: {
									v142 = v140;
									v143 = and_r(v74, v142);
									v144 = any(&v143);
									if v144 {
										'b35: {
											v160 = lda_u32(v22, v143);
											v161 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v143, a0, v160, v58);
											v162 = (l64(a0)[first(&v143)] as u64);
											v164 = eq64(a0, splat64(v162 as u64));
											v165 = bic_r(v143, v164);
											v166 = any(&v165);
											if v166 {
												ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v143, a0, v161);
												v176 = fla(cx.fp as u64 + 49664, 80);
												cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v143, 80);
												break 'b35;
											} else {
												ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v143, v162, v161);
												v180 = fla(cx.fp as u64 + 49664, 80);
												cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v143, 80);
												break 'b35;
											}
										}
										v183 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v143, v80, v58, splat(5u32 as u32));
										v184 = bsl_w(v143, v183, v62);
										v186 = bsl_r(v143, (lo::<1, 2>(v184)), v63);
										v187 = orr_r(v64, v143);
										(v169, v170, v171) = (v187, v184, v186);
										break 'b34;
									} else {
										(v169, v170, v171) = (v64, v62, v63);
										break 'b34;
									}
								}
								v172 = bic_r(v74, v169);
								v173 = any(&v172);
								if v173 {
									v189 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v172, v34);
									v190 = bsl_r(v172, v189, v58);
									(v57, v58, v59, v60, v61, v62, v63, v64) = (v172, v190, v97, v113, v141, v170, v171, v169);
									continue 'l9;
								} else {
									(v67, v68) = (v169, v171);
									break 'b14;
								}
							} else {
								(v67, v68) = (v64, v63);
								break 'b14;
							}
						} else {
							(v67, v68) = (v64, v63);
							break 'b14;
						}
					}
					v69 = bic_r(v27, v67);
					v70 = bsl_r(v69, splat(4294967295u32 as u32), v68);
					v32 = v70;
					break 'b5;
				}
			} else {
				v32 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v30 = i511cafa85f5e2d90(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3, a4, a5);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i572bf22a79332b89(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v54: R<1>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = (((a1 as u64)) as *const u32).read_unaligned();
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = fla(cx.fp as u64 + 5888, 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v12 = fla(cx.fp as u64 + 5892, 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v9 as u32), |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = i4b796f88b95e169d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v7);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 5900, 24);
	v18 = i4b796f88b95e169d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v9);
	{ let i = words1(iota(0)); stj_u32(v0, v18, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	(v21, v22, v23) = (v0, splat(v9 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v29 = cne_r(v22, splat(4294967295u32 as u32));
				v32 = and_r(v29, cne_r(v22, splat(v7 as u32)));
				v33 = and_r(v21, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla(cx.fp as u64 + 7168, 80);
					v38 = fla(cx.fp as u64 + 9728, 80);
					ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
					v40 = fla(cx.fp as u64 + 22016, 80);
					cpyb((cx.fp as u64 + 9728), (cx.fp as u64 + 22016), &v33, 80);
					cpyb((cx.fp as u64 + 7168), (cx.fp as u64 + 9728), &v33, 80);
					v43 = iefc178e6637cfa91(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v37);
					v45 = bsl_r(v33, add_r(v23, v43), v23);
					v46 = fla(cx.fp as u64 + 7220, 80);
					v47 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v47, v22);
					(v21, v22, v23) = (v33, v48, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v26 = fla(cx.fp as u64 + 5908, 24);
			v27 = (v7 == 4294967295u32);
			if v27 {
				v54 = splat(if v27 { u32::MAX } else { 0 });
				break 'b9;
			} else {
				v52 = cne_r(v22, splat(v7 as u32));
				v54 = v52;
				break 'b9;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u8(v0, and_r(v54, splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla(cx.fp as u64 + 5904, 24);
			v57 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = bic_r(v0, v58);
			v61 = any(&v59);
			if v61 {
				v63 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v64 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v66 = cgt_r(v63, v64);
				v67 = and_r(v59, v66);
				v68 = bic_r(v59, v66);
				v69 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v70 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v71 = bsl_r(v68, v70, v69);
				v74 = v71;
				break 'b12;
			} else {
				v74 = splat(v4 as u32);
				break 'b12;
			}
		}
		v75 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v76 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v60, add_r(sub_r(v75, v76), v23), v74), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v81 = fla(cx.fp as u64 + 12288, 24);
		cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 5888), &v0, 24);
		return ;
	}
}

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i579f34afdc9e7edf(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i7e7b7de815b010fd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57a1016ef1af65f6(cx: Cx) {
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
	i370665c1a32843ac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57c15c5eaba9e14b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ie74e7b89efc86932(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57d3b5f9af46a0a7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = if805c62db663345c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = if805c62db663345c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i585446b614d1c049(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	'b4: {
		v1 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v22 = (l64(a0)[first(&v1)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = (l64(a1)[first(&v1)] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v1)] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v1, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a3)[first(&v1)] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a4)[first(&v1)] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v1, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v1)] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = orr_r(v45, v49);
		v51 = (l64(a6)[first(&v1)] as u64);
		v53 = eq64(a6, splat64(v51 as u64));
		v54 = bic_r(v1, v53);
		v55 = orr_r(v50, v54);
		v56 = (l64(a7)[first(&v1)] as u64);
		v58 = eq64(a7, splat64(v56 as u64));
		v59 = bic_r(v1, v58);
		v60 = orr_r(v55, v59);
		v61 = any(&v60);
		if v61 {
			v64 = lda_u32(add64(a7, splat64(320u64 as u64)), v1);
			v65 = sub_r(v64, splat(1u32 as u32));
			v66 = i59fce7871c25a248(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
			v67 = and_r(v66, v65);
			(v73, v74, v75, v76, v77) = (v1, splat(0u32 as u32), v67, splat(v17 as u32), v15);
			'l3: loop {
				'b9: {
					v78 = any(&v73);
					if v78 {
						v86 = cle_r(v74, v65);
						v87 = and_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v97 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v75), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v87);
								v99 = ceq_r(v97, splat(0u32 as u32));
								v100 = and_r(v87, v99);
								v101 = bsl_r(v100, splat(4294967295u32 as u32), v76);
								v102 = orr_r(v77, v100);
								v103 = bic_r(v87, v102);
								v104 = any(&v103);
								if v104 {
									v108 = iebd23501324adbb8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v97, splat(1u32 as u32)), a11, a12);
									v109 = v108;
									v110 = and_r(v103, v109);
									v111 = bsl_r(v110, v75, v101);
									v112 = orr_r(v102, v110);
									v113 = bic_r(v103, v112);
									v116 = bsl_r(v113, and_r(add_r(v75, splat(1u32 as u32)), v65), v75);
									(v119, v120, v121) = (v112, v116, v111);
									break 'b12;
								} else {
									(v119, v120, v121) = (v102, v75, v101);
									break 'b12;
								}
							}
							v122 = bic_r(v87, v119);
							v123 = any(&v122);
							if v123 {
								v126 = bsl_r(v122, add_r(v74, splat(1u32 as u32)), v74);
								(v73, v74, v75, v76, v77) = (v122, v126, v120, v121, v119);
								continue 'l3;
							} else {
								(v80, v81) = (v119, v121);
								break 'b9;
							}
						} else {
							(v80, v81) = (v77, v76);
							break 'b9;
						}
					} else {
						(v80, v81) = (v77, v76);
						break 'b9;
					}
				}
				v82 = bic_r(v1, v80);
				v83 = bsl_r(v82, splat(4294967295u32 as u32), v81);
				v71 = v83;
				break 'b4;
			}
		} else {
			v69 = i405c908b9806728c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v22, v26, v31, v36, v41, v46, v51, v56, a8, a9, a10, a11, a12);
			v71 = v69;
			break 'b4;
		}
	}
	return v71;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i587dfa6db66927cc(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v5: R<1>;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v94: u64;
	'b3: {
		v5 = k;
		v18 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const i64).read_unaligned();
		v21 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v26 = (cx.fp as u64 + 8192);
		v27 = (cx.fp as u64 + 15872);
		(((v27 as u64)) as *mut u32).write_unaligned(0u32);
		v29 = (cx.fp as u64 + 15876);
		(((v29 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = (cx.fp as u64 + 15880);
		(((v31 as u64)) as *mut u32).write_unaligned(0u32);
		v33 = (cx.fp as u64 + 15884);
		(((v33 as u64)) as *mut u32).write_unaligned(0u32);
		v35 = (cx.fp as u64 + 15888);
		(((v35 as u64)) as *mut u32).write_unaligned(v18);
		v37 = (cx.fp as u64 + 15896);
		(((v37 as u64)) as *mut i64).write_unaligned(v19);
		v39 = (cx.fp as u64 + 15904);
		(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v41 = (cx.fp as u64 + 15912);
		(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v43 = (cx.fp as u64 + 15920);
		(((v43 as u64)) as *mut u64).write_unaligned(1u64);
		v45 = (cx.fp as u64 + 15928);
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		v47 = (cx.fp as u64 + 17920);
		{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 64); }
		v49 = (cx.fp as u64 + 10240);
		{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 64); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v26 as u64) as *mut u8, 64); }
		if v21 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v62 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v64 = 64u32.wrapping_sub(((v62 as u32)));
				v65 = (v18 as u64);
				v70 = v65.wrapping_mul(((v64 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v71 = (a1 as u64);
				v76 = v71.wrapping_mul(((v23 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v70.wrapping_add(v76) >= v25)) {
					v80 = (cx.fp as u64 + 13312);
					{ let f = [(v26 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v80 as u64) as *mut u8, 64); }
					return ;
				} else {
					(((v26 as u64)) as *mut u32).write_unaligned(5u32);
					v84 = (cx.fp as u64 + 8196);
					(((v84 as u64)) as *mut u32).write_unaligned(v23);
					v86 = (cx.fp as u64 + 8200);
					(((v86 as u64)) as *mut u32).write_unaligned(v64);
					v88 = (cx.fp as u64 + 8204);
					(((v88 as u64)) as *mut u32).write_unaligned(a1);
					v90 = (cx.fp as u64 + 8240);
					(((v90 as u64)) as *mut u64).write_unaligned(v70);
					v92 = (cx.fp as u64 + 8248);
					(((v92 as u64)) as *mut u64).write_unaligned(v76);
					v94 = (cx.fp as u64 + 13312);
					{ let f = [(v26 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v94 as u64) as *mut u8, 64); }
					return ;
				}
			}
		}
	}
	v53 = (cx.fp as u64 + 13312);
	{ let f = [(v26 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v53 as u64) as *mut u8, 64); }
	return ;
}

