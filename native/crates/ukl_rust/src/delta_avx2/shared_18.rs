//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dfc292ead283b9e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v45: R<2>;
	let mut v46: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v11 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v35);
	v37 = fla(cx.fp as u64 + 25600, 64);
	cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v2, 64);
	v39 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
	v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v2, v43);
	v45 = fla(cx.fp as u64 + 20748, 64);
	v46 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
	return bsl_r(v44, v46, splat(0u32 as u32));
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e19c14a713596e4(cx: Cx) {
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
	ic5b9387b0a4fa423(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e7fcb4594e67067(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	v7 = k;
	v37 = 0u32;
	v48 = (l64(a3)[first(&v7)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v7, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 37376);
		{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v7, v62);
		v64 = bic_r(v7, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words1(v60)[first(&v64)] as u32);
				v70 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(8u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v129 = lda_u32(add64(v83, splat64(60u64 as u64)), v125);
					v133 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v129.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v134 = and_r(v125, v133);
					v135 = bic_r(v125, v133);
					v136 = any(&v134);
					if v136 {
						v140 = lda_u32(add64(v77, splat64(4u64 as u64)), v134);
						v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v54, v140);
						v143 = lda_u32(add64(v141, splat64(320u64 as u64)), v134);
						v144 = add_r(splat(320u32 as u32), v143);
						v146 = lda_u32(add64(v141, splat64(616u64 as u64)), v134);
						v148 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v144, v146).0[r], vdupq_n_s32(-2))));
						v151 = v148;
						break 'b12;
					} else {
						v151 = splat(v37 as u32);
						break 'b12;
					}
				}
				v154 = clt_r(v96, bsl_r(v135, splat(0u32 as u32), v151));
				v155 = and_r(v125, v154);
				v156 = any(&v155);
				if v156 {
					v158 = add64(v77, splat64(4u64 as u64));
					v159 = lda_u32(v158, v155);
					v160 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v155, v54, v159);
					v161 = lda_u32(v158, v155);
					v162 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v155, v54, v161);
					v164 = lda_u32(add64(v162, splat64(616u64 as u64)), v155);
					sta_u32(add64(v160, cat_w(add_r(v164, mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v155, splat(0u32 as u32));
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
		ia3dea5640f89ee58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ea4dad9c708f397(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	v0 = k;
	v4 = 0u32;
	v10 = false;
	(v12, v13, v14, v15, v16, v17) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v12, v22), 1);
				v26 = bsl_r(v12, v25, v14);
				v28 = clt_r(v13, v26);
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v37 = bsl_r(v29, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v13)))), v15);
					v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v37), 1);
					v41 = ceq_r(v40, splat(2u32 as u32));
					v43 = orr_r(v41, ceq_r(v40, splat(4u32 as u32)));
					v46 = bsl_r(v29, orr_r(v43, ceq_r(v40, splat(5u32 as u32))), v16);
					v47 = v46;
					v48 = and_r(v29, v47);
					v51 = bsl_r(v48, orr_r(v17, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v13.0[r], vdupq_n_u32(31))))))), v17);
					if v30 {
						v55 = bsl_r(v29, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16, v17) = (v29, v55, v26, v37, v46, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ee968363cdeade9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	v6 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (l64(a3)[first(&v6)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b9: {
				v64 = lda_u32(a3, v59);
				v66 = ceq_r(v64, splat(0u32 as u32));
				v67 = and_r(v59, v66);
				v68 = any(&v67);
				if v68 {
					v71 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v67, 176);
					v73 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v67, v71);
					v75 = ne64(v73, splat64(0u64 as u64));
					v76 = and_r(v67, v75);
					v77 = any(&v76);
					if v77 {
						sta_u32(v73, v76, splat(0u32 as u32));
						(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v87 = any(&v83);
					if v87 {
						v92 = lda_u32(add64(a3, splat64(8u64 as u64)), v83);
						v94 = clt_r(v84, v92);
						v95 = and_r(v83, v94);
						v96 = any(&v95);
						if v96 {
							'b17: {
								v102 = mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v104 = mul64(cat_w(v102, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v105 = add64(splat64(a4 as u64), v104);
								v106 = add64(splat64(a5 as u64), v104);
								v107 = lda_u32(a3, v95);
								v112 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(32u32 as u32), v107), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v95);
								v113 = cne_r(v112, splat(0u32 as u32));
								v114 = v113;
								v115 = and_r(v95, v114);
								v116 = any(&v115);
								if v116 {
									v120 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v115, v102), 4);
									v121 = cne_r(v120, splat(0u32 as u32));
									v122 = v121;
									v123 = bic_r(v115, v122);
									v125 = ld_u32(base_on(&v123, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v123, v102), 4);
									v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v85);
									v130 = bsl_r(v115, ceq_r(v128, R([vdupq_n_u32(0); 1])), v113);
									(v133, v134) = (v130, v128);
									break 'b17;
								} else {
									(v133, v134) = (v113, v85);
									break 'b17;
								}
							}
							'b20: {
								v135 = v133;
								v136 = and_r(v95, v135);
								v137 = any(&v136);
								if v137 {
									v139 = lda_u32(a3, v136);
									v143 = add64(v105, mul64(cat_w(add_r(splat(160u32 as u32), v139), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v144 = lda_u32(v143, v136);
									sta_u32(v143, v136, add_r(v144, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v149 = bic_r(v95, v135);
								if v137 {
									v152 = lda_u32(add64(a3, splat64(16u64 as u64)), v136);
									v155 = add64(splat64(a2 as u64), cat_w(mul_r(v84, v152), R([vdupq_n_u32(0); 1])));
									v156 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v136, 176);
									v158 = i1db150cdc4f64314(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v136, v156, v155);
									v159 = bsl_r(v136, v158, v86);
									v162 = v159;
									break 'b23;
								} else {
									v162 = v86;
									break 'b23;
								}
							}
							v163 = bsl_r(v149, splat(0u32 as u32), v162);
							v164 = (l64(v105)[first(&v95)] as u64);
							v165 = (words1(v163)[first(&v95)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v164, a3, v165);
							v167 = bic_r(v95, v58);
							v168 = any(&v167);
							if v168 {
								v171 = bsl_r(v167, add_r(v84, splat(1u32 as u32)), v84);
								(v83, v84, v85, v86) = (v167, v171, v134, v163);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9672e18d24b12119(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f2354d52fb1eacb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = iafe9a0acf062b7f4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v28, mul_r(a3, splat(776u32 as u32))), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = ic2892f349fd69630(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f3eb3ef3d0468ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(splat64(a1 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = iab6e39c53fa5e9b2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = iab6e39c53fa5e9b2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f431edac1d6eee5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v7 = fla(cx.fp as u64 + 7424, 208);
		v8 = fla(cx.fp as u64 + 14080, 208);
		ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
		v10 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v1, 208);
		v13 = fla(cx.fp as u64 + 20736, 64);
		v14 = a1.wrapping_add(4u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v16 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
		v17 = fla(cx.fp as u64 + 7628, 208);
		v18 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v19 = fla(cx.fp as u64 + 22784, 64);
		v21 = splat(if ((v16 == v16)) { u32::MAX } else { 0 });
		v22 = bic_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v16 as u64), v18);
			v26 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v18);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v1, 64);
	v34 = (((v14 as u64)) as *const u32).read_unaligned();
	v35 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v34);
	v36 = i04899f29c4251e59(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7, v13, a5);
	return v36;
}

/// `ic_data`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f437fcbc10fd882(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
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
		v6 = (l64(a0)[first(&v3)] as u64);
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

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f62ed165ce35a5c(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	'b5: {
		v3 = k;
		v14 = (l64(a0)[first(&v3)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = (l64(a3)[first(&v3)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v3)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v3, v51);
				v53 = any(&v52);
				if v53 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v45, v47);
					v56 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v49, v47);
					v60 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 25600, 64);
			cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v3, 64);
			v68 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v3);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v3, v72);
			v74 = any(&v73);
			if v74 {
				cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v73, 64);
				v77 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
				v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
				v83 = bsl_r(v73, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v79, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
				v31 = v83;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i3436f6b3b9b9c5ff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fa5126b0e3ae3fe(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i31e86cff99645ecc(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v31 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v11, a1, a2, false);
					v35 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v61 = (((v40 as u64)) as *const u32).read_unaligned();
				v62 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v61 as u32));
				v63 = fla(cx.fp as u64 + 25088, 104);
				v65 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v66 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v65 as u32));
				v67 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
				v69 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v71 = lda_u32(add64(v69, splat64(4u64 as u64)), v2);
				v72 = fla(cx.fp as u64 + 28416, 104);
				v73 = (l64(v66)[first(&v2)] as u64);
				v75 = eq64(v66, splat64(v73 as u64));
				v76 = bic_r(v2, v75);
				v77 = (l64(v22)[first(&v2)] as u64);
				v79 = eq64(v22, splat64(v77 as u64));
				v80 = bic_r(v2, v79);
				v81 = orr_r(v76, v80);
				v82 = any(&v81);
				if v82 {
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v66, v22, v71);
					v85 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v73, v77, v71);
					v89 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
			v94 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v96 = lda_u32(add64(v94, splat64(8u64 as u64)), v2);
			v98 = cne_r(v96, splat(0u32 as u32));
			v99 = bic_r(v2, v98);
			v100 = fla(cx.fp as u64 + 25188, 104);
			v101 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v102 = fla(cx.fp as u64 + 25176, 104);
			v103 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v105 = bsl_r(v99, mul_r(v101, v103), splat(0u32 as u32));
			v28 = v105;
			break 'b5;
		} else {
			v26 = ie9e2fb7655f1941c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fa9dc919045814e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = icdfb8aeec928de1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fc82dafc7e2b581(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v110: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v23 = clt_r(a1, a2);
			v24 = v23;
			v25 = and_r(v4, v24);
			v28 = lda_u8(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v25);
			v32 = and_r(v23, ceq_r(v28, splat((43i64 as i32) as u32)));
			v33 = and_r(v4, v32);
			v35 = bsl_r(v33, add_r(a1, splat(1u32 as u32)), a1);
			v37 = ceq_r(v35, a2);
			v38 = and_r(v4, v37);
			v39 = bic_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v48, v49, v50, v51, v52, v53, v54) = (v39, v35, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v38, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v48);
						if v55 {
							v65 = clt_r(v49, a2);
							v66 = and_r(v48, v65);
							v67 = any(&v66);
							if v67 {
								v72 = lda_u8(add64(a0, cat_w(v49, R([vdupq_n_u32(0); 1]))), v66);
								v73 = v72;
								v74 = sub_r(v73, splat(48u32 as u32));
								v76 = clt_r(v74, splat(10u32 as u32));
								v77 = and_r(v66, v76);
								v78 = bic_r(v66, v76);
								v79 = bsl_r(v77, v74, v50);
								v81 = sub_r(orr_r(v73, splat(32u32 as u32)), splat(97u32 as u32));
								v83 = clt_r(v81, splat(6u32 as u32));
								v84 = and_r(v78, v83);
								v85 = bic_r(v78, v83);
								v88 = bsl_r(v85, splat(16u32 as u32), bsl_r(v84, add_r(v81, splat(10u32 as u32)), v51));
								v89 = bsl_r(v78, v88, v79);
								v91 = ceq_r(v89, splat(16u32 as u32));
								v92 = and_r(v66, v91);
								v93 = bsl_r(v92, splat(4294967295u32 as u32), v52);
								v94 = orr_r(v53, v92);
								v95 = bic_r(v66, v94);
								v96 = mul64(v54, splat64(16u64 as u64));
								v99 = bsl_w(v95, add64(v96, cat_w(v89, R([vdupq_n_u32(0); 1]))), v54);
								v101 = lt64(splat64(4294967295u64 as u64), v99);
								v102 = and_r(v95, v101);
								v103 = bsl_r(v102, splat(4294967295u32 as u32), v93);
								v104 = orr_r(v94, v102);
								v105 = bic_r(v66, v104);
								v106 = any(&v105);
								if v106 {
									v110 = bsl_r(v105, add_r(v49, splat(1u32 as u32)), v49);
									(v48, v49, v50, v51, v52, v53, v54) = (v105, v110, v89, v88, v103, v104, v99);
									continue 'l6;
								} else {
									(v57, v58, v59) = (v104, v99, v103);
									break 'b11;
								}
							} else {
								(v57, v58, v59) = (v53, v54, v52);
								break 'b11;
							}
						} else {
							(v57, v58, v59) = (v53, v54, v52);
							break 'b11;
						}
					}
					v60 = bic_r(v39, v57);
					v62 = bsl_r(v60, (lo::<1, 2>(v58)), v59);
					v44 = v62;
					break 'b5;
				}
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = i55d14f44ebbc9e35(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fe241d1a808fe86(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i1e4fe43e9dbcebaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `chains_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fe3702f3434cbd9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: u64;
	let mut v139: u32;
	let mut v140: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 44032);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v98, v76, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 1]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				'b15: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v125 = splat(if ((v68 == v68)) { u32::MAX } else { 0 });
					v126 = bic_r(v119, v125);
					v127 = any(&v126);
					if v127 {
						i8c07052169919586(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, splat64(v51 as u64), splat64(v68 as u64));
						v131 = fla(cx.fp as u64 + 41472, 208);
						cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 41472), &v119, 208);
						break 'b15;
					} else {
						ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v68);
						v135 = (cx.fp as u64 + 41472);
						cpy(at((cx.fp as u64 + 19968), iota(0), 208), [(v135 as u64); 8], &v119, 208);
						break 'b15;
					}
				}
				v139 = (((v65.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v139);
				i9a19f6b85a6e615b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v123, splat64(v140 as u64), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ff3729059153cdf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ie7951df812d19641(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_f16_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i300d517e27a9f21d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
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
			v24 = i2552e6491d17198e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i76b3a5fab0d84d22(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `layer_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3017ca466a537e85(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: i64;
	let mut v20: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v31: u64;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v3);
			v15 = lda_u64(a0, v3);
			v18 = (((112u32 & ((!7u32)))) as i64);
			v20 = lda_u32(add64(v15, splat64(112u64 as u64)), v3);
			v26 = add64(v14, cat_w((lo::<1, 2>(add64(splat64(v18 as u64), mul64(sx64(v20), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v29 = add64(v26, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
			v33 = v29;
			break 'b3;
		} else {
			v31 = ic1941d70578c9e0d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30264842641ad5de(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 7936, 352);
			v23 = fla(cx.fp as u64 + 19200, 352);
			if986ce9ee5d585f6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 60928, 352);
			cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v0, 352);
			cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v0, 352);
			v28 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, splat64(a3 as u64));
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, splat64(a4 as u64)), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, cat_w(a5, R([vdupq_n_u32(0); 1]))), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = i440d407ab6ad1878(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i302676aad284cb63(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: bool;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v84: u32;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = any(&v21);
	if v22 {
		if ((a3 == 0u32)) {
			return ;
		} else {
			'b8: {
				v29 = a2.wrapping_add(a3);
				if ((a2 < v29)) {
					v32 = a2;
					'l7: loop {
						v33 = a1.wrapping_add(v32);
						v34 = lda_u64(a0, v2);
						v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
						v37 = add_r(v36, splat(72u32 as u32));
						v40 = and_r(v37, splat(((!7u32)) as u32));
						v41 = lda_u64(a0, v2);
						v44 = lda_u32(add64(v41, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
						v47 = add_r(v40, mul_r(v44, splat((8i64 as i32) as u32)));
						v52 = lda_u64(add64(v34, cat_w(add_r(v47, splat(8u32.wrapping_mul(v32) as u32)), R([vdupq_n_u32(0); 1]))), v2);
						v53 = (l64(v52)[first(&v2)] as u64);
						i3854d65e70047397(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v33, v53);
						v55 = any(&v2);
						if v55 {
							v84 = v32.wrapping_add(1u32);
							if v55 {
								if ((v84 < v29)) {
									v32 = v84;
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
			v57 = a4.wrapping_add(a3);
			v58 = lda_u64(a0, v2);
			v59 = add64(a0, splat64(8u64 as u64));
			v60 = lda_u32(v59, v2);
			v63 = add64(v58, cat_w(add_r(v60, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v63, v2, splat64(((v57 as u64)) as u64));
			v66 = a5.wrapping_add(a6);
			v67 = lda_u64(a0, v2);
			v68 = lda_u32(v59, v2);
			v71 = add64(v67, cat_w(add_r(v68, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v71, v2, splat64(((v66 as u64)) as u64));
			v74 = lda_u64(a0, v2);
			v75 = lda_u32(v59, v2);
			v78 = add64(v74, cat_w(add_r(v75, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v78, v2, splat64(((v29 as u64)) as u64));
			return ;
		}
	} else {
		i579f34afdc9e7edf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2, a3, a4, a5, a6);
		return ;
	}
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30557a1b51501c61(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i305f280dccf84cbb(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u32;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, a1, v4, v4, v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = splat(if ((v9 != 4294967295u32)) { u32::MAX } else { 0 });
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = (cx.fp as u64 + 6400);
					v25 = (cx.fp as u64 + 8960);
					ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, splat(v9 as u32));
					v27 = fla(cx.fp as u64 + 20992, 80);
					{ let f = at((cx.fp as u64 + 20992), iota(0), 80); core::ptr::copy(f[first(&v20)] as *const u8, (v25 as u64) as *mut u8, 80); }
					{ let f = [(v25 as u64); 8]; core::ptr::copy(f[first(&v20)] as *const u8, (v24 as u64) as *mut u8, 80); }
					v30 = (cx.fp as u64 + 6444);
					v31 = (((v30 as u64)) as *const u32).read_unaligned();
					v33 = splat(if ((a2 >= v31)) { u32::MAX } else { 0 });
					v34 = and_r(v20, v33);
					v35 = (cx.fp as u64 + 6448);
					v36 = (((base_on(&v34, (v35 as u64)) as u64)) as *const u32).read_unaligned();
					v38 = splat(if ((a2 < v36)) { u32::MAX } else { 0 });
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = if any(&v40) { 4294967295u32 } else { (if any(&v39) { v9 } else { v10 }) };
					v43 = if any(&v34) { v42 } else { v11 };
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = (cx.fp as u64 + 6452);
					v47 = (((base_on(&v45, (v46 as u64)) as u64)) as *const u32).read_unaligned();
					v48 = if any(&v45) { v47 } else { v9 };
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return (if any(&v15) { 4294967295u32 } else { v11 });
	}
}

/// `wv_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3060231c236d71ab(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	'b5: {
		v2 = k;
		v19 = cle_r(a1, splat(1u32 as u32));
		v20 = and_r(v2, v19);
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v25 = ceq_r(a1, splat(2u32 as u32));
				v26 = and_r(v21, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v32 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v26, a0, a2);
						v36 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v32, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
						v37 = v36;
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v47 = ie49a829aefd06bca(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v38, a0, a2);
							v49 = bsl_r(v38, cne_r(v47, splat(4294967295u32 as u32)), v36);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v36;
							break 'b9;
						}
					}
					v53 = bsl_r(v26, v52, splat(if true { u32::MAX } else { 0 }));
					v54 = orr_r(v20, v26);
					(v42, v43) = (v54, v53);
					break 'b8;
				} else {
					(v42, v43) = (v20, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v44 = bic_r(v21, v42);
			v45 = any(&v44);
			if v45 {
				'b16: {
					v57 = ceq_r(a1, splat(3u32 as u32));
					v58 = and_r(v44, v57);
					v59 = any(&v58);
					if v59 {
						'b17: {
							v62 = i05f5508fec541e97(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v58, a0, a2);
							v63 = v62;
							v64 = and_r(v58, v63);
							v65 = any(&v64);
							if v65 {
								v73 = ie49a829aefd06bca(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v64, a0, a2);
								v75 = bsl_r(v64, cne_r(v73, splat(4294967295u32 as u32)), v62);
								v78 = v75;
								break 'b17;
							} else {
								v78 = v62;
								break 'b17;
							}
						}
						v79 = bsl_r(v58, v78, v43);
						v80 = orr_r(v42, v58);
						(v68, v69) = (v80, v79);
						break 'b16;
					} else {
						(v68, v69) = (v42, v43);
						break 'b16;
					}
				}
				v70 = bic_r(v44, v68);
				v71 = any(&v70);
				if v71 {
					'b22: {
						v83 = ceq_r(a1, splat(4u32 as u32));
						v84 = and_r(v70, v83);
						v85 = any(&v84);
						if v85 {
							v89 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v91 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
							v94 = ld_u32((0u64.wrapping_add((v89 as u64))) as *const u8, ix_on(v84, v91), 1);
							v96 = bsl_r(v84, cne_r(v94, splat(0u32 as u32)), v69);
							v97 = orr_r(v68, v84);
							(v100, v101) = (v97, v96);
							break 'b22;
						} else {
							(v100, v101) = (v68, v69);
							break 'b22;
						}
					}
					v102 = bic_r(v70, v100);
					v103 = any(&v102);
					if v103 {
						'b29: {
							v106 = ceq_r(a1, splat(5u32 as u32));
							v107 = and_r(v102, v106);
							v108 = any(&v107);
							if v108 {
								'b30: {
									v111 = fla(cx.fp as u64 + 768, 8);
									{ let i = words1(iota(0)); stj_u64(v107, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v113 = i1049a92f58293b73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v107, splat64(a0 as u64), a2, v111);
									v114 = v113;
									v115 = bic_r(v107, v114);
									v116 = any(&v115);
									if v116 {
										v125 = fla(cx.fp as u64 + 1024, 24);
										v126 = i836f3cdae4da1170(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, splat64(a0 as u64), a2, v125);
										v127 = bsl_r(v115, v126, v113);
										v130 = v127;
										break 'b30;
									} else {
										v130 = v113;
										break 'b30;
									}
								}
								v131 = bsl_r(v107, v130, v101);
								v132 = orr_r(v100, v107);
								(v119, v120) = (v132, v131);
								break 'b29;
							} else {
								(v119, v120) = (v100, v101);
								break 'b29;
							}
						}
						v121 = bic_r(v102, v119);
						v123 = bsl_r(v121, ceq_r(a2, splat(0u32 as u32)), v120);
						v30 = v123;
						break 'b5;
					} else {
						v30 = v101;
						break 'b5;
					}
				} else {
					v30 = v69;
					break 'b5;
				}
			} else {
				v30 = v43;
				break 'b5;
			}
		} else {
			v30 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30b24723842380a0(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v31: R<1>;
	let mut v56: R<1>;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, splat(0u32 as u32), v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(v25, a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<1, 2>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<1, 2>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v56 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26) = (v35, v56, v52);
								continue 'l3;
							} else {
								v29 = v52;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v31 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = i47c9d3c7d89426cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `member_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30bf2a1ff27867de(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
					v46 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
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
					v57 = id361c4f06d74fd9e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = if0a3fd1da431a65b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v60, v64, a2);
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
						v78 = fla(cx.fp as u64 + 8448, 352);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla(cx.fp as u64 + 19712, 352);
						v85 = (l64(a0)[first(&v75)] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75)] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							i3db0de76ca52184d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, a0, v80, v81, a2, v83);
							v98 = fla(cx.fp as u64 + 50688, 352);
							cpyb((cx.fp as u64 + 19712), (cx.fp as u64 + 50688), &v75, 352);
							break 'b16;
						} else {
							i7c637844c36f704b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, v85, v80, v89, a2, v83);
							v102 = fla(cx.fp as u64 + 50688, 352);
							cpyb((cx.fp as u64 + 19712), (cx.fp as u64 + 50688), &v75, 352);
							break 'b16;
						}
					}
					cpyb((cx.fp as u64 + 8448), (cx.fp as u64 + 19712), &v75, 352);
					v106 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v75, v78);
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
													v150 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v145, add64(v78, splat64(184u64 as u64)), v109, v128);
													v151 = lda_u64(a1, v145);
													v152 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v145, v151, a2, v128);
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
											v163 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v138, v78);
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
			v36 = i287cf53d8043d451(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wv_given`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30df865c97b0d132(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v193: R<1>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v28 = (l64(a0)[first(&v4)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v4, v30);
		v32 = (l64(a1)[first(&v4)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v4, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a0, splat64(184u64 as u64));
				v40 = lda_u64(v39, v4);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v4);
				v46 = lda_u32(add64(v42, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v47 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v40, v46);
				v48 = ceq_r(v47, splat(4294967295u32 as u32));
				v49 = v48;
				v50 = bic_r(v4, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a0, splat64(192u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = lda_u64(v57, v50);
					v61 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
					v63 = lda_u32(add64(v59, splat64(324u64 as u64)), v50);
					v70 = lda_u32(add64(v58, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, v61), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v77 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v70), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v79 = bsl_r(v50, cne_r(v77, v47), v48);
					v82 = v79;
					break 'b6;
				} else {
					v82 = v48;
					break 'b6;
				}
			}
			'b9: {
				v83 = v82;
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = add64(a0, splat64(192u64 as u64));
					v89 = lda_u64(v88, v84);
					v90 = lda_u64(v88, v84);
					v92 = lda_u32(add64(a0, splat64(200u64 as u64)), v84);
					v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v84);
					v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v92), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v84);
					v102 = if611ac99791f9739(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v84, v87, v101);
					v104 = bsl_r(v84, ceq_r(v102, R([vdupq_n_u32(0); 1])), v82);
					v107 = v104;
					break 'b9;
				} else {
					v107 = v82;
					break 'b9;
				}
			}
			v108 = v107;
			v109 = and_r(v4, v108);
			v110 = bic_r(v4, v109);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(v39, v110);
				v120 = lda_u32(add64(v113, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v47), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v121 = add64(a0, splat64(192u64 as u64));
				v122 = lda_u64(v121, v110);
				v123 = lda_u64(v121, v110);
				v125 = lda_u32(add64(a0, splat64(200u64 as u64)), v110);
				v127 = lda_u32(add64(v123, splat64(324u64 as u64)), v110);
				v134 = lda_u32(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v127, v125), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v136 = ceq_r(v120, splat(4294967295u32 as u32));
				v137 = and_r(v110, v136);
				v138 = orr_r(v109, v137);
				v139 = bic_r(v110, v138);
				v140 = any(&v139);
				if v140 {
					(v145, v146, v147, v148, v149, v150, v151) = (v139, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v138, splat64(v27 as u64));
					'l14: loop {
						'b19: {
							v152 = any(&v145);
							if v152 {
								v159 = lda_u64(v41, v145);
								v163 = lda_u32(add64(v159, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v145);
								v164 = bsl_r(v145, v163, v147);
								v166 = clt_r(v146, v164);
								v167 = and_r(v145, v166);
								v168 = any(&v167);
								if v168 {
									'b22: {
										v175 = bsl_r(v167, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v148);
										v176 = lda_u64(v41, v167);
										v179 = lda_u32(add64(v176, cat_w(v175, R([vdupq_n_u32(0); 1]))), v167);
										v180 = ceq_r(v179, splat(3u32 as u32));
										v181 = v180;
										v182 = and_r(v167, v181);
										v183 = any(&v182);
										if v183 {
											v186 = lda_u64(v39, v182);
											v187 = i36ce9d7f890c0cf9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v186, v47, v120, v134, v146);
											v188 = lda_u64(v39, v182);
											v189 = lda_u64(v41, v182);
											v193 = lda_u32(add64(v189, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v182);
											v196 = i36ce9d7f890c0cf9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v188, v47, v120, v134, and_r(R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v198 = bsl_r(v182, ne64(v187, v196), v180);
											v201 = v198;
											break 'b22;
										} else {
											v201 = v180;
											break 'b22;
										}
									}
									'b27: {
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v149);
										v205 = orr_r(v150, v203);
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											'b28: {
												v209 = ceq_r(v179, splat(4u32 as u32));
												v211 = orr_r(v209, ceq_r(v179, splat(5u32 as u32)));
												v212 = v211;
												v213 = and_r(v206, v212);
												v214 = any(&v213);
												if v214 {
													v223 = lda_u64(v39, v213);
													v224 = i36ce9d7f890c0cf9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v213, a0, v223, v47, v120, v134, v146);
													v225 = lda_u64(v41, v213);
													v229 = lda_u32(add64(v225, cat_w(add_r(v175, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v230 = cat_w(v229, R([vdupq_n_u32(0); 1]));
													v234 = lda_u32(add64(v225, cat_w(add_r(v175, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v239 = bsl_w(v213, orr_r(v230, shl64(cat_w(v234, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v151);
													v241 = bsl_r(v213, ne64(v224, v239), v211);
													(v244, v245) = (v241, v239);
													break 'b28;
												} else {
													(v244, v245) = (v211, v151);
													break 'b28;
												}
											}
											v246 = v244;
											v247 = and_r(v206, v246);
											v248 = bsl_r(v247, splat(if false { u32::MAX } else { 0 }), v204);
											v249 = orr_r(v205, v247);
											(v217, v218, v219) = (v249, v248, v245);
											break 'b27;
										} else {
											(v217, v218, v219) = (v205, v204, v151);
											break 'b27;
										}
									}
									v220 = bic_r(v167, v217);
									v221 = any(&v220);
									if v221 {
										v252 = bsl_r(v220, add_r(v146, splat(1u32 as u32)), v146);
										(v145, v146, v147, v148, v149, v150, v151) = (v220, v252, v164, v175, v218, v217, v219);
										continue 'l14;
									} else {
										(v154, v155) = (v217, v218);
										break 'b19;
									}
								} else {
									(v154, v155) = (v150, v149);
									break 'b19;
								}
							} else {
								(v154, v155) = (v150, v149);
								break 'b19;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = bsl_r(v156, splat(if true { u32::MAX } else { 0 }), v155);
						v55 = v157;
						break 'b5;
					}
				} else {
					v55 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = i12615921e1cbea56(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v28, v32, a2);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30e33aa9a44e4bff(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v65: R<1>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v1, splat(0u32 as u32), splat(v6 as u32), a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v22);
					if v28 {
						v36 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v38 = clt_r(v23, v36);
						v39 = and_r(v22, v38);
						v40 = any(&v39);
						if v40 {
							v47 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v23, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v39);
							v48 = bsl_r(v39, v47, v24);
							v49 = ceq_r(v48, splat(16u32 as u32));
							v50 = v49;
							v51 = and_r(v39, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v39, v56);
							v58 = bsl_r(v57, v23, v26);
							v59 = orr_r(v27, v57);
							v60 = bic_r(v39, v59);
							v61 = any(&v60);
							if v61 {
								v65 = bsl_r(v60, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26, v27) = (v60, v65, v48, v53, v58, v59);
								continue 'l3;
							} else {
								(v30, v31) = (v59, v58);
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
				v32 = bic_r(v1, v30);
				v33 = bsl_r(v32, splat(4294967295u32 as u32), v31);
				v20 = v33;
				break 'b4;
			}
		} else {
			v18 = i5aaf7d4d2e2e9a25(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `k0_pass_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30f763816b91f155(cx: Cx) {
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
	i049c82cbea223ce7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3111462fb6eaa0d4(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i318c286328601583(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			idbc6fffd95c03b36(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31ac96214b45afa3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

