//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05b0bb33a6aa88d1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v21: u32;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: u64;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v85: u64;
	let mut v87: u64;
	let mut v93: u32;
	let mut v95: u64;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: u64;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: u64;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v137: u64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	v15 = k;
	v21 = 0u32;
	v25 = 0u64;
	v29 = (l64(a0)[first(&v15)] as u64);
	v31 = eq64(a0, splat64(v29 as u64));
	v32 = bic_r(v15, v31);
	v33 = (l64(a1)[first(&v15)] as u64);
	v35 = eq64(a1, splat64(v33 as u64));
	v36 = bic_r(v15, v35);
	v37 = orr_r(v32, v36);
	v38 = any(&v37);
	if v38 {
		'b7: {
			v40 = lda_u64(a1, v15);
			v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v15);
			v44 = ceq_r(v42, splat(0u32 as u32));
			v45 = and_r(v15, v44);
			v46 = any(&v45);
			if v46 {
				'b8: {
					v50 = fla(cx.fp as u64 + 10240, 248);
					v51 = (l64(a0)[first(&v45)] as u64);
					v53 = eq64(a0, splat64(v51 as u64));
					v54 = bic_r(v45, v53);
					v55 = any(&v54);
					if v55 {
						i6b78d0161aa132ad(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, a0, splat64(a2 as u64));
						v63 = fla(cx.fp as u64 + 36352, 248);
						cpy(at((cx.fp as u64 + 10240), iota(0), 248), at((cx.fp as u64 + 36352), iota(0), 248), &v45, 248);
						break 'b8;
					} else {
						i4a93b96dbfff435d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, v51, a2);
						v67 = fla(cx.fp as u64 + 36352, 248);
						cpy(at((cx.fp as u64 + 10240), iota(0), 248), at((cx.fp as u64 + 36352), iota(0), 248), &v45, 248);
						break 'b8;
					}
				}
				'b15: {
					v70 = ia30808b8d9a55259(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, v50);
					v71 = bsl_r(v45, v70, splat(0u32 as u32));
					v73 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
					v79 = (((a2.wrapping_add(((((((v73 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
					v80 = bsl_r(v45, splat(v79 as u32), splat(0u32 as u32));
					(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v71)[last(&v45)] as u32));
					(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned((words1(v80)[last(&v45)] as u32));
					v85 = a2.wrapping_add(368u64);
					v87 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v93 = (((a2.wrapping_add(((((((v87 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v93);
					v95 = a2.wrapping_add(376u64);
					v96 = lda_u64(a1, v45);
					v98 = lda_u64(add64(v96, splat64(40u64 as u64)), v45);
					(((v95 as u64)) as *mut u64).write_unaligned((l64(v98)[last(&v45)] as u64));
					v100 = a2.wrapping_add(384u64);
					v101 = lda_u64(a1, v45);
					v103 = lda_u64(add64(v101, splat64(40u64 as u64)), v45);
					v104 = add64(a0, splat64(208u64 as u64));
					v105 = lda_u32(v104, v45);
					v107 = cne_r(v105, splat(4294967295u32 as u32));
					v108 = and_r(v45, v107);
					v109 = bic_r(v45, v107);
					v110 = any(&v108);
					if v110 {
						v112 = lda_u32(v104, v108);
						v113 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v108, a0, v112);
						v115 = lda_u64(add64(v113, splat64(384u64 as u64)), v108);
						v118 = v115;
						break 'b15;
					} else {
						v118 = splat64(v25 as u64);
						break 'b15;
					}
				}
				(((v100 as u64)) as *mut u64).write_unaligned((l64(add64(v103, bsl_w(v109, splat64(0u64 as u64), v118)))[last(&v45)] as u64));
				(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
				(v58, v59) = (v71, v80);
				break 'b7;
			} else {
				(v58, v59) = (splat(0u32 as u32), splat(0u32 as u32));
				break 'b7;
			}
		}
		if ((a3 == 0u64)) {
			return ;
		} else {
			'b16: {
				(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
				v128 = a3.wrapping_add(328u64);
				(((v128 as u64)) as *mut u64).write_unaligned((l64(cat_w(v42, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
				v131 = a3.wrapping_add(336u64);
				v132 = lda_u64(a1, v15);
				v134 = lda_u32(add64(v132, splat64(0u64 as u64)), v15);
				(((v131 as u64)) as *mut u64).write_unaligned((l64(cat_w(v134, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
				v137 = a3.wrapping_add(344u64);
				(((v137 as u64)) as *mut u64).write_unaligned((l64(cat_w(v58, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
				v140 = a3.wrapping_add(352u64);
				(((v140 as u64)) as *mut u64).write_unaligned((l64(cat_w(v59, R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
				v143 = a3.wrapping_add(360u64);
				v144 = bic_r(v15, v44);
				if v46 {
					v147 = lda_u32(add64(a0, splat64(208u64 as u64)), v45);
					v148 = add_r(v58, v59);
					v149 = (words1(v147)[first(&v45)] as u32);
					v150 = (words1(v148)[first(&v45)] as u32);
					v151 = i9961b12359dec994(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, a0, v149, v150);
					v154 = v151;
					break 'b16;
				} else {
					v154 = splat(v21 as u32);
					break 'b16;
				}
			}
			(((v143 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v144, splat(0u32 as u32), v154), R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			v158 = a3.wrapping_add(368u64);
			v160 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
			v162 = lda_u32(add64(v160, splat64(336u64 as u64)), v15);
			v164 = lda_u32(add64(v160, splat64(332u64 as u64)), v15);
			v166 = clt_r(v162, v164);
			v167 = bic_r(v15, v166);
			(((v158 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v167, v164, v162), R([vdupq_n_u32(0); 1])))[last(&v15)] as u64));
			return ;
		}
	} else {
		ia2be350f05321bf5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v15, v29, v33, a2, a3);
		return ;
	}
}

/// `wv_ours`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05b49dd6d433665e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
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
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v65: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add64(a2, splat64(324u64 as u64));
			v30 = lda_u32(v29, v1);
			v37 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v1, v39);
			v41 = bic_r(v1, v40);
			v42 = any(&v41);
			if v42 {
				'b8: {
					v48 = lda_u32(v29, v41);
					v55 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v48, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v41);
					v56 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v41, a0, v55, splat(a4 as u32));
					v57 = (a5 == 6u32);
					if v57 {
						v65 = splat(if v57 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v61 = ibfae45c222d288eb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v41, a0, v56);
						v63 = bsl_r(v41, cne_r(v61, splat(a5 as u32)), splat(if v57 { u32::MAX } else { 0 }));
						v65 = v63;
						break 'b8;
					}
				}
				'b11: {
					v66 = v65;
					v67 = bic_r(v41, v66);
					v68 = any(&v67);
					if v68 {
						v70 = lda_u32(v29, v67);
						v77 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v70, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v67);
						v78 = ic0cfca115ae16fff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v67, a0, a1, v77);
						v80 = bsl_r(v67, ceq_r(v78, R([vdupq_n_u32(0); 1])), v65);
						v83 = v80;
						break 'b11;
					} else {
						v83 = v65;
						break 'b11;
					}
				}
				v84 = v83;
				v85 = and_r(v41, v84);
				v86 = orr_r(v40, v85);
				v87 = bic_r(v41, v86);
				v88 = bsl_r(v87, v56, splat(4294967295u32 as u32));
				v46 = v88;
				break 'b5;
			} else {
				v46 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v44 = i4ba4235fdcf87c4a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i069b6bc6b123c1cb(cx: Cx) {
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
	i35f77029ed31f28c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `semi_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06bb51fac5e67b78(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: R<1>, a4: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v88: R<1>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v127: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (cx.fp as u64 + 6656);
		v20 = (cx.fp as u64 + 9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64 + 9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64 + 10240);
		{ let f = [(v20 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v32 = (cx.fp as u64 + 6912);
		{ let f = [(v30 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v32 as u64) as *mut u8, 8); }
		{ let f = [(v32 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v19 as u64) as *mut u8, 8); }
		v35 = (cx.fp as u64 + 7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		{ let f = [(v20 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v46 = (cx.fp as u64 + 7424);
		{ let f = [(v30 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v46 as u64) as *mut u8, 8); }
		{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 8); }
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = i6949ac66d7995fa7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = (cx.fp as u64 + 6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = i6949ac66d7995fa7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				(((a4 as u64)) as *mut u32).write_unaligned(v64);
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = iab75c14131cc0640(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v61, a0, splat(v78 as u32), a3, splat(v80 as u32));
					v82 = i77d0e707e362643d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v61, a0, v75, v77, v81);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v102);
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (cx.fp as u64 + 7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = iab75c14131cc0640(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, a0, splat(v117 as u32), a3, splat(v119 as u32));
							v121 = i77d0e707e362643d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v96, a0, v114, v116, v120);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					(((a4 as u64)) as *mut u32).write_unaligned(v144);
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = iab75c14131cc0640(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v140, a0, splat(v146 as u32), a3, splat(v148 as u32));
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = i77d0e707e362643d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v150, v152, v149);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (cx.fp as u64 + 7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = i77d0e707e362643d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v157, v158, v149);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06c11fd45928ff83(cx: Cx) {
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
	ic1de310265428731(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i070b7d629c2307fa(cx: Cx) {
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
	ib4cb2b317541010a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0712aeadc8574278(cx: Cx) {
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
	i9e284c4703ccf786(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i075cff12e57bcb6a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = iebb6c4b888b9d198(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i1b72d13565bcde15(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `order_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07665a7818c8d7e3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v202: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 51712);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v5, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v5, v99);
		v101 = bic_r(v5, v100);
		v102 = any(&v101);
		if v102 {
			v113 = fla(cx.fp as u64 + 19968, 144);
			v114 = fla(cx.fp as u64 + 24576, 144);
			ic3bf94733f23b89a(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla(cx.fp as u64 + 49152, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v101, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v120);
			v122 = fla(cx.fp as u64 + 20100, 144);
			v123 = ld_u32(((cx.fp as u64 + 20100)) as *const u8, iota(0), 144);
			v124 = fla(cx.fp as u64 + 20076, 144);
			v125 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = i9cf63458c37a4e4f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v121);
			v131 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v128 as u32)), R([vdupq_n_u32(0); 1])));
			v133 = ceq_r(v131, R([vdupq_n_u32(0); 1]));
			v134 = and_r(v101, v133);
			v135 = orr_r(v100, v134);
			v136 = bic_r(v101, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					i4092ed7f8cba6117(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v121);
					v141 = fla(cx.fp as u64 + 29440, 144);
					ic3bf94733f23b89a(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v54, v68, v71);
					cpy(at((cx.fp as u64 + 29440), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v136, 144);
					cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 29440), iota(0), 144), &v136, 144);
					v145 = fla(cx.fp as u64 + 20084, 144);
					v146 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
					v149 = fla(cx.fp as u64 + 20072, 144);
					v150 = ld_u32(((cx.fp as u64 + 20072)) as *const u8, iota(0), 144);
					{ let i = words1(v146); stj_u32(v136, v150, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v153 = add_r(v152, splat(4u32 as u32));
					v155 = add64(splat64(v121 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = fla(cx.fp as u64 + 20064, 144);
					v157 = ld_u32(((cx.fp as u64 + 20064)) as *const u8, iota(0), 144);
					{ let i = words1(v153); stj_u32(v136, v157, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v137 {
						v161 = 0u32;
						'l15: loop {
							v162 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
							v165 = add64(add64(splat64(v121 as u64), cat_w(v162, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
							v167 = (2u32.wrapping_mul(v161) as u64);
							v168 = add64(v165, splat64(v167 as u64));
							v169 = add64(v113, splat64(80u64 as u64));
							v171 = ((v161 as u64)).wrapping_mul(4u64);
							v173 = ld_u32(((cx.fp as u64 + 19968).wrapping_add(80u64).wrapping_add((v171 as u64))) as *const u8, iota(0), 144);
							{ let i = words1(v162); stj_u16(v136, and_r(v173, splat(0xffff)), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add(8u64).wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v137 {
								v202 = v161.wrapping_add(1u32);
								if v137 {
									if ((v202 < 4u32)) {
										v161 = v202;
										continue 'l15;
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
					} else {
						break 'b16;
					}
				}
				v177 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v178 = add_r(v177, splat(24u32 as u32));
				v180 = add64(splat64(v121 as u64), cat_w(v178, R([vdupq_n_u32(0); 1])));
				v181 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				{ let i = words1(v178); stj_u32(v136, v181, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v183 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v184 = add_r(v183, splat(28u32 as u32));
				v186 = add64(splat64(v121 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
				v187 = fla(cx.fp as u64 + 20080, 144);
				v188 = ld_u32(((cx.fp as u64 + 20080)) as *const u8, iota(0), 144);
				{ let i = words1(v184); stj_u32(v136, v188, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v190 = fla(cx.fp as u64 + 20096, 144);
				v191 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
				{ let i = words1(v191); stj_u32(v136, splat(64u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = add_r(v191, splat(4u32 as u32));
				{ let i = words1(v195); stj_u32(v136, splat(0u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07c21fa1e40e26e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	'b3: {
		v2 = k;
		v16 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<1, 2>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<1, 2>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<1, 2>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = i344d9ba1bc5aec21(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07c24db699a1eb4e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v92: R<1>;
	let mut v121: R<1>;
	v1 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v27 = v20.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
	(v29, v30, v31) = (v1, splat(v27 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v54 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v55 = and_r(v29, v54);
				v56 = any(&v55);
				if v56 {
					v60 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v63 = add_r(add_r(splat(v22 as u32), mul_r(v60, splat(v24 as u32))), splat(60u32 as u32));
					v66 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v55, v63), 1);
					v68 = cle_r(v66, a2);
					v69 = and_r(v55, v68);
					v70 = bic_r(v55, v68);
					v71 = bsl_r(v69, v60, v31);
					v72 = bsl_r(v70, v60, v30);
					(v29, v30, v31) = (v55, v72, v71);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = mul_r(v31, splat(128u32 as u32));
			v35 = add_r(v34, splat(128u32 as u32));
			v37 = clt_r(splat(v20 as u32), v35);
			v38 = bic_r(v1, v37);
			v39 = bsl_r(v38, v35, splat(v20 as u32));
			v42 = add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v24 as u32))), splat(60u32 as u32));
			v45 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v1, v42), 1);
			v47 = cgt_r(v34, splat(0u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v47);
			v50 = any(&v48);
			if v50 {
				v76 = ieaade22132379632(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v48, a0, a1, sub_r(v34, splat(1u32 as u32)));
				v79 = v76;
				break 'b9;
			} else {
				v79 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v80 = bsl_w(v49, splat64((0i64 as i64) as u64), v79);
		(v82, v83, v84, v85, v86, v87) = (v1, v34, v80, v45, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v88 = any(&v82);
				if v88 {
					v96 = clt_r(v83, v39);
					v97 = and_r(v82, v96);
					v98 = any(&v97);
					if v98 {
						v101 = ieaade22132379632(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v97, a0, a1, v83);
						v102 = ceq_r(v83, splat(0u32 as u32));
						v105 = orr_r(v102, ne64(v101, v84));
						v106 = and_r(v97, v105);
						v108 = ceq_r(v85, a2);
						v109 = and_r(v106, v108);
						v110 = bsl_r(v109, v83, v86);
						v111 = orr_r(v87, v109);
						v112 = bic_r(v106, v111);
						v114 = bsl_r(v112, add_r(v85, splat(1u32 as u32)), v85);
						v115 = bic_r(v97, v111);
						v116 = bsl_w(v115, v101, v84);
						v117 = any(&v115);
						if v117 {
							v121 = bsl_r(v115, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83, v84, v85, v86, v87) = (v115, v121, v116, v114, v110, v111);
							continue 'l10;
						} else {
							(v90, v91) = (v111, v110);
							break 'b15;
						}
					} else {
						(v90, v91) = (v87, v86);
						break 'b15;
					}
				} else {
					(v90, v91) = (v87, v86);
					break 'b15;
				}
			}
			v92 = bic_r(v1, v90);
			return bsl_r(v92, v39, v91);
		}
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i080f571df81951bf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v41: u64;
	let mut v47: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v0 = k;
		v13 = 8u32.wrapping_mul(a3);
		v19 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v19 as u32)));
		v27 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v35 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v33 as u32)));
		v41 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v47 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v53 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v55 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v53 as u32)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v58 = splat(if ((v21 == v21)) { u32::MAX } else { 0 });
		v59 = bic_r(v0, v58);
		v61 = splat(if ((v35 == v35)) { u32::MAX } else { 0 });
		v62 = bic_r(v0, v61);
		v63 = orr_r(v59, v62);
		v65 = splat(if ((v55 == v55)) { u32::MAX } else { 0 });
		v66 = bic_r(v0, v65);
		v67 = orr_r(v63, v66);
		v68 = any(&v67);
		if v68 {
			i4a02cee0c78bd8c8(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, splat64(v21 as u64), splat64(v27 as u64), splat64(v35 as u64), splat64(v41 as u64), splat64(v47 as u64), splat64(v55 as u64), splat64(a2 as u64));
			v71 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i1ad63f4a61d6068b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a2);
			v75 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v78 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `enc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i084462086c988ce8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(248u64 as u64)), v0);
			v18 = lda_u32(add64(a0, splat64(352u64 as u64)), v0);
			v20 = lda_u32(add64(a0, splat64(332u64 as u64)), v0);
			v21 = add_r(v20, a1);
			v22 = add64(a0, splat64(312u64 as u64));
			v23 = lda_u32(v22, v0);
			v30 = lda_u32(add64(v16, cat_w(add_r(v18, mul_r(splat(4u32 as u32), add_r(mul_r(v21, v23), a2))), R([vdupq_n_u32(0); 1]))), v0);
			v31 = lda_u32(v22, v0);
			v32 = bsl_r(v0, { let w0 = words1(v30); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i311b482a6951d9f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08665a1ef45f22f5(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i116f7d495338ea19(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `delta_key_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i086cfc476fcd1d5b(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v55: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: u8;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v65: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v82: bool;
	let mut v85: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v55 = true;
						break 'b8;
					} else {
						v55 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v55 {
						(v36, v37, v38, v39) = (v9, 0u32, v17, v13);
						'l11: loop {
							'b17: {
								v40 = v18.wrapping_add(64u64);
								v43 = v40.wrapping_add(((v37.wrapping_mul(16u32) as u64)));
								v45 = (((base_on(&v36, (v43.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 > 0u32)) {
									v60 = (((base_on(&v36, (v43.wrapping_add(8u64) as u64)) as u64)) as *const u8).read_unaligned();
									if ((((v60 as u32)) == a1)) {
										v65 = if any(&v36) { true } else { v38 };
										v66 = orr_r(v39, v36);
										(v69, v70) = (v66, v65);
										break 'b17;
									} else {
										(v69, v70) = (v39, v38);
										break 'b17;
									}
								} else {
									(v69, v70) = (v39, v38);
									break 'b17;
								}
							}
							v71 = bic_r(v36, v69);
							v72 = any(&v71);
							if v72 {
								v75 = if any(&v71) { v37.wrapping_add(1u32) } else { v37 };
								if v72 {
									'b24: {
										v78 = (v75 < v33);
										if v78 {
											v82 = if any(&v71) { ((v75 < 4u32)) } else { v78 };
											v85 = v82;
											break 'b24;
										} else {
											v85 = v78;
											break 'b24;
										}
									}
									if v85 {
										(v36, v37, v38, v39) = (v71, v75, v70, v69);
										continue 'l11;
									} else {
										(v48, v49) = (v69, v70);
										break 'b12;
									}
								} else {
									(v48, v49) = (v69, v70);
									break 'b12;
								}
							} else {
								(v48, v49) = (v69, v70);
								break 'b12;
							}
						}
					} else {
						(v48, v49) = (v13, v17);
						break 'b12;
					}
				}
				v50 = bic_r(v9, v48);
				v51 = if any(&v50) { false } else { v49 };
				v29 = v51;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08af0343b403dab0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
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
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v152: u32;
	let mut v155: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v137 = a2.wrapping_add(((v81.wrapping_mul(v47) as u64)));
								v138 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v140 = fla(cx.fp as u64 + 28672, 176);
								cpy(at((cx.fp as u64 + 28672), iota(0), 176), at((cx.fp as u64 + 20480), iota(0), 176), &v111, 176);
								v142 = (((v137 as u64)) as *const u64).read_unaligned();
								v144 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v111, v140, splat(((v142 as u32)) as u32));
								v146 = lda_u64(add64(v144, splat64(328u64 as u64)), v111);
								v147 = lo::<1, 2>(v146);
								v150 = v147;
								break 'b25;
							} else {
								v150 = splat(v42 as u32);
								break 'b25;
							}
						}
						v152 = (words1(bsl_r(v133, splat(0u32 as u32), v150))[first(&v57)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v152);
						if v58 {
							v155 = v81.wrapping_add(1u32);
							if v58 {
								if ((v155 < v45)) {
									v81 = v155;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09903f49efc752b3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v17: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v123: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: u64;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: u64;
	let mut v295: R<2>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v328: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v375: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: u64;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v456: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v471: R<2>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17)] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v17, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u32(add64(a0, splat64(0u64 as u64)), v17);
			v38 = lda_u32(add64(a0, splat64(4u64 as u64)), v17);
			v40 = lda_u32(add64(a0, splat64(12u64 as u64)), v17);
			v42 = lda_u64(add64(a0, splat64(24u64 as u64)), v17);
			v44 = ceq_r(v36, splat(0u32 as u32));
			v45 = and_r(v17, v44);
			v46 = bic_r(v17, v45);
			v47 = any(&v46);
			if v47 {
				'b8: {
					v54 = ceq_r(v36, splat(1u32 as u32));
					v55 = and_r(v46, v54);
					v56 = any(&v55);
					if v56 {
						v59 = i2f437fcbc10fd882(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v55, a0);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<1, 2>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<1, 2>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 1]))), v55);
						v85 = lda_u64(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
						v87 = shrv64(v81, and_r(lo::<1, 2>(cat_w(v77, R([vdupq_n_u32(0); 1]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 1]))), splat(63)))), v73)), v42);
						v97 = orr_r(v45, v55);
						(v100, v101) = (v97, v96);
						break 'b8;
					} else {
						(v100, v101) = (v45, v42);
						break 'b8;
					}
				}
				v102 = bic_r(v46, v100);
				v103 = any(&v102);
				if v103 {
					'b14: {
						v106 = ceq_r(v36, splat(2u32 as u32));
						v107 = and_r(v102, v106);
						v108 = any(&v107);
						if v108 {
							v112 = lda_u32(add64(a0, splat64(16u64 as u64)), v107);
							(v120, v121, v122) = (v107, v112, splat(0u32 as u32));
							'l13: loop {
								'b21: {
									v123 = any(&v120);
									if v123 {
										v168 = cgt_r(sub_r(v121, v122), splat(1u32 as u32));
										v169 = and_r(v120, v168);
										v170 = any(&v169);
										if v170 {
											v174 = R(core::array::from_fn(|r| vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1))));
											v175 = i67d22996f972bcfb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v169, a0, v174);
											v177 = cle_r(v175, a1);
											v178 = and_r(v169, v177);
											v179 = bic_r(v169, v177);
											v180 = bsl_r(v178, v174, v122);
											v181 = bsl_r(v179, v174, v121);
											v182 = bic_r(v169, v100);
											(v120, v121, v122) = (v182, v181, v180);
											continue 'l13;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								}
								v125 = bic_r(v107, v100);
								v126 = i2f437fcbc10fd882(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v125, a0);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 1]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<1, 2>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<1, 2>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 1]))), v125);
								v152 = lda_u64(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v125);
								v154 = shrv64(v148, and_r(lo::<1, 2>(cat_w(v144, R([vdupq_n_u32(0); 1]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 1]))), splat(63)))), v140)), v101);
								v164 = orr_r(v100, v125);
								(v115, v116) = (v164, v163);
								break 'b14;
							}
						} else {
							(v115, v116) = (v100, v101);
							break 'b14;
						}
					}
					v117 = bic_r(v102, v115);
					v118 = any(&v117);
					if v118 {
						'b26: {
							v186 = ceq_r(v36, splat(3u32 as u32));
							v187 = and_r(v117, v186);
							v188 = any(&v187);
							if v188 {
								'b27: {
									v192 = ceq_r(v38, splat(0u32 as u32));
									v193 = bic_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										v202 = i2f437fcbc10fd882(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v193, a0);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 1]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 1]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<1, 2>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<1, 2>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 1]))), v193);
										v226 = lda_u64(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
										v228 = shrv64(v222, and_r(lo::<1, 2>(cat_w(v218, R([vdupq_n_u32(0); 1]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 1]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = v240;
								v242 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v243 = v241;
								v246 = mul64(v242, cat_w((lo::<1, 2>(v243)), R([vdupq_n_u32(0); 1])));
								v247 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v251 = shl64(mul64(v247, sar64(v243, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v255 = add64(v42, add64(v251, shr64(v246, (16u64 as u32) % 64)));
								v257 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v258 = add64(v255, v257);
								v261 = bsl_w(v187, add64(v258, v238), v116);
								v262 = orr_r(v115, v187);
								(v197, v198) = (v262, v261);
								break 'b26;
							} else {
								(v197, v198) = (v115, v116);
								break 'b26;
							}
						}
						v199 = bic_r(v117, v197);
						v200 = any(&v199);
						if v200 {
							'b32: {
								v265 = ceq_r(v36, splat(4u32 as u32));
								v266 = and_r(v199, v265);
								v267 = any(&v266);
								if v267 {
									v270 = ia6690c83fb5c0cc6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v271 = v270;
									v272 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
									v274 = lda_u32(add64(a0, splat64(16u64 as u64)), v266);
									v275 = cat_w(v274, R([vdupq_n_u32(0); 1]));
									v276 = cat_w(v38, R([vdupq_n_u32(0); 1]));
									v281 = mul64(add64(shr64(add64(mul64(v275, v276), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v282 = v271;
									v283 = cat_w(v272, R([vdupq_n_u32(0); 1]));
									v284 = mul64(v283, v276);
									v286 = ceq_r(v38, splat(0u32 as u32));
									v287 = bic_r(v266, v286);
									v289 = cge_r(v38, splat(64u32 as u32));
									v290 = bic_r(v287, v289);
									v291 = (!0u64);
									v295 = bsl_w(v287, bsl_w(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v276), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v297 = lo::<1, 2>(shr64(v284, (6u64 as u32) % 64));
									v299 = lo::<1, 2>(and_r(v284, splat64(63u64 as u64)));
									v300 = mul_r(splat(8u32 as u32), v297);
									v303 = lda_u64(add64(v282, cat_w(v300, R([vdupq_n_u32(0); 1]))), v266);
									v307 = lda_u64(add64(v282, cat_w(add_r(v300, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v309 = shrv64(v303, and_r(lo::<1, 2>(cat_w(v299, R([vdupq_n_u32(0); 1]))), splat(63)));
									v310 = shl64(v307, (1u64 as u32) % 64);
									v315 = and_r(orr_r(v309, shlv64(v310, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v299), R([vdupq_n_u32(0); 1]))), splat(63)))), v295);
									v316 = cat_w(v40, R([vdupq_n_u32(0); 1]));
									v318 = add64(v281, mul64(v283, v316));
									v320 = ceq_r(v40, splat(0u32 as u32));
									v321 = bic_r(v266, v320);
									v323 = cge_r(v40, splat(64u32 as u32));
									v324 = bic_r(v321, v323);
									v328 = bsl_w(v321, bsl_w(v324, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v316), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v330 = lo::<1, 2>(shr64(v318, (6u64 as u32) % 64));
									v332 = lo::<1, 2>(and_r(v318, splat64(63u64 as u64)));
									v333 = mul_r(splat(8u32 as u32), v330);
									v336 = lda_u64(add64(v282, cat_w(v333, R([vdupq_n_u32(0); 1]))), v266);
									v340 = lda_u64(add64(v282, cat_w(add_r(v333, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v342 = shrv64(v336, and_r(lo::<1, 2>(cat_w(v332, R([vdupq_n_u32(0); 1]))), splat(63)));
									v343 = shl64(v340, (1u64 as u32) % 64);
									v348 = and_r(orr_r(v342, shlv64(v343, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v332), R([vdupq_n_u32(0); 1]))), splat(63)))), v328);
									v350 = lo::<1, 2>(and_r(v348, splat64(127u64 as u64)));
									v351 = i2f437fcbc10fd882(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v352 = shr64(v348, (7u64 as u32) % 64);
									v354 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
									v355 = cat_w(v350, R([vdupq_n_u32(0); 1]));
									v357 = add64(v352, mul64(v354, v355));
									v359 = ceq_r(v350, splat(0u32 as u32));
									v360 = bic_r(v266, v359);
									v362 = cge_r(v350, splat(64u32 as u32));
									v363 = bic_r(v360, v362);
									v367 = bsl_w(v360, bsl_w(v363, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v355), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v369 = lo::<1, 2>(shr64(v357, (6u64 as u32) % 64));
									v371 = lo::<1, 2>(and_r(v357, splat64(63u64 as u64)));
									v372 = mul_r(splat(8u32 as u32), v369);
									v375 = lda_u64(add64(v351, cat_w(v372, R([vdupq_n_u32(0); 1]))), v266);
									v379 = lda_u64(add64(v351, cat_w(add_r(v372, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v381 = shrv64(v375, and_r(lo::<1, 2>(cat_w(v371, R([vdupq_n_u32(0); 1]))), splat(63)));
									v382 = shl64(v379, (1u64 as u32) % 64);
									v387 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v371), R([vdupq_n_u32(0); 1]))), splat(63)))), v367);
									v389 = add64(v42, v315);
									v392 = bsl_w(v266, add64(v389, v387), v198);
									v393 = orr_r(v197, v266);
									(v396, v397) = (v393, v392);
									break 'b32;
								} else {
									(v396, v397) = (v197, v198);
									break 'b32;
								}
							}
							v398 = bic_r(v199, v396);
							v399 = any(&v398);
							if v399 {
								v401 = i2f437fcbc10fd882(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v402 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v403 = cat_w(v40, R([vdupq_n_u32(0); 1]));
								v404 = mul64(v402, v403);
								v406 = ceq_r(v40, splat(0u32 as u32));
								v407 = bic_r(v398, v406);
								v409 = cge_r(v40, splat(64u32 as u32));
								v410 = bic_r(v407, v409);
								v411 = (!0u64);
								v415 = bsl_w(v407, bsl_w(v410, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v403), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v417 = lo::<1, 2>(shr64(v404, (6u64 as u32) % 64));
								v419 = lo::<1, 2>(and_r(v404, splat64(63u64 as u64)));
								v420 = mul_r(splat(8u32 as u32), v417);
								v423 = lda_u64(add64(v401, cat_w(v420, R([vdupq_n_u32(0); 1]))), v398);
								v427 = lda_u64(add64(v401, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v398);
								v429 = shrv64(v423, and_r(lo::<1, 2>(cat_w(v419, R([vdupq_n_u32(0); 1]))), splat(63)));
								v430 = shl64(v427, (1u64 as u32) % 64);
								v435 = and_r(orr_r(v429, shlv64(v430, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v419), R([vdupq_n_u32(0); 1]))), splat(63)))), v415);
								v436 = ia6690c83fb5c0cc6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v437 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v438 = mul64(v435, v437);
								v440 = ceq_r(v38, splat(0u32 as u32));
								v441 = bic_r(v398, v440);
								v443 = cge_r(v38, splat(64u32 as u32));
								v444 = bic_r(v441, v443);
								v448 = bsl_w(v441, bsl_w(v444, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v437), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v450 = lo::<1, 2>(shr64(v438, (6u64 as u32) % 64));
								v452 = lo::<1, 2>(and_r(v438, splat64(63u64 as u64)));
								v453 = mul_r(splat(8u32 as u32), v450);
								v456 = lda_u64(add64(v436, cat_w(v453, R([vdupq_n_u32(0); 1]))), v398);
								v460 = lda_u64(add64(v436, cat_w(add_r(v453, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v398);
								v462 = shrv64(v456, and_r(lo::<1, 2>(cat_w(v452, R([vdupq_n_u32(0); 1]))), splat(63)));
								v463 = shl64(v460, (1u64 as u32) % 64);
								v471 = bsl_w(v398, add64(v42, and_r(orr_r(v462, shlv64(v463, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v452), R([vdupq_n_u32(0); 1]))), splat(63)))), v448)), v397);
								v51 = v471;
								break 'b5;
							} else {
								v51 = v397;
								break 'b5;
							}
						} else {
							v51 = v198;
							break 'b5;
						}
					} else {
						v51 = v116;
						break 'b5;
					}
				} else {
					v51 = v101;
					break 'b5;
				}
			} else {
				v51 = v42;
				break 'b5;
			}
		} else {
			v49 = i814d632c9f42623f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, v29, a1);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09983e0c485200f1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v19: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v128: R<2>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v159: bool;
	let mut v191: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v203: R<2>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v260: R<2>;
	let mut v242: bool;
	let mut v251: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v310: R<2>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v335: R<2>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v348: R<2>;
	let mut v303: R<2>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v427: bool;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<2>;
	let mut v437: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v522: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	'b5: {
		v8 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v33 = cat_w(a2, R([vdupq_n_u32(0); 1]));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v37 = add_r(a1, splat(4u32 as u32));
		v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v37), 1);
		v41 = cat_w(v40, R([vdupq_n_u32(0); 1]));
		v42 = add_r(a1, splat(24u32 as u32));
		v45 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v42), 1);
		v49 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v40, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v53 = cne_r(and_r(ge64(v41, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v54 = bic_r(v8, v53);
		v55 = bsl_w(v54, v49, splat64(18446744073709551615u64 as u64));
		v59 = cne_r(and_r(ceq_r(v36, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v59);
		v62 = bsl_w(v60, v45, splat64(0u64 as u64));
		v63 = any(&v61);
		if v63 {
			'b6: {
				v65 = add_r(a1, splat(48u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
				v70 = v68;
				v71 = (18446744073709551608u64 as u32);
				v72 = and_r(v65, splat(v71 as u32));
				v75 = bsl_r(v61, add_r(v72, mul_r(v70, splat(8u32 as u32))), splat(0u32 as u32));
				v79 = cne_r(and_r(ceq_r(v36, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v80 = and_r(v61, v79);
				v81 = bic_r(v61, v79);
				v82 = any(&v80);
				if v82 {
					v87 = mul64(v33, v41);
					v89 = lo::<1, 2>(shr64(v87, (6u64 as u32) % 64));
					v91 = and_r((lo::<1, 2>(v87)), splat(63u32 as u32));
					v93 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v93), 1);
					v97 = add_r(v93, splat(8u32 as u32));
					v100 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v97), 1);
					v103 = shrv64(v96, and_r(lo::<1, 2>(cat_w(and_r(v91, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
					v104 = shl64(v100, (1u64 as u32) % 64);
					v112 = bsl_w(v80, add64(v45, and_r(orr_r(v103, shlv64(v104, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v91), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55)), splat64(0u64 as u64));
					v115 = v112;
					break 'b6;
				} else {
					v115 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v116 = any(&v81);
				if v116 {
					'b14: {
						v121 = cne_r(and_r(ceq_r(v36, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v122 = and_r(v81, v121);
						v123 = bic_r(v81, v121);
						v124 = any(&v122);
						if v124 {
							'b15: {
								v130 = add_r(a1, splat(32u32 as u32));
								v133 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v130), 1);
								v134 = add_r(a1, splat(40u32 as u32));
								v137 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v134), 1);
								v138 = bsl_w(v122, v137, splat64(0u64 as u64));
								v141 = sar64(v133, ((16i64 as i64) as u32) % 64);
								v142 = and_r(v133, splat64(65535u64 as u64));
								v143 = mul64(v33, v141);
								v147 = bsl_w(v122, add64(v143, shr64(mul64(v33, v142), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v149 = and_r(eq64(v41, splat64(0u64 as u64)), splat(1));
								v151 = bsl_w(v122, mul64(v33, v41), splat64(0u64 as u64));
								v153 = cne_r(v149, splat((0i64 as i32) as u32));
								v154 = bic_r(v122, v153);
								v155 = any(&v154);
								if v155 {
									v162 = lo::<1, 2>(shr64(v151, (6u64 as u32) % 64));
									v164 = and_r((lo::<1, 2>(v151)), splat(63u32 as u32));
									v166 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v169 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v166), 1);
									v170 = add_r(v166, splat(8u32 as u32));
									v173 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v170), 1);
									v176 = shrv64(v169, and_r(lo::<1, 2>(cat_w(and_r(v164, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
									v177 = shl64(v173, (1u64 as u32) % 64);
									v184 = bsl_w(v154, and_r(orr_r(v176, shlv64(v177, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v164), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55), splat64(0u64 as u64));
									v187 = v184;
									break 'b15;
								} else {
									v187 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v191 = bsl_w(v122, add64(add64(add64(v45, v147), v138), v187), splat64(0u64 as u64));
							v158 = v191;
							break 'b14;
						} else {
							v158 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v159 = any(&v123);
						if v159 {
							'b23: {
								v196 = cne_r(and_r(ceq_r(v36, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v197 = and_r(v123, v196);
								v198 = bic_r(v123, v196);
								v199 = any(&v197);
								if v199 {
									'b25: {
										v205 = add_r(a1, splat(12u32 as u32));
										v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v205), 1);
										v210 = bsl_w(v197, cat_w(v208, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
										v215 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v210)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v219 = cne_r(and_r(ge64(v210, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v220 = bic_r(v197, v219);
										v222 = bsl_w(v197, bsl_w(v220, v215, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v223 = add_r(a1, splat(16u32 as u32));
										v226 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v223), 1);
										v227 = cat_w(v226, R([vdupq_n_u32(0); 1]));
										v228 = add_r(a1, splat(56u32 as u32));
										v231 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v228), 1);
										v233 = v231;
										v234 = and_r(v228, splat(v71 as u32));
										v237 = bsl_r(v197, add_r(v234, mul_r(v233, splat(8u32 as u32))), splat(0u32 as u32));
										v238 = bsl_w(v197, v227, splat64(0u64 as u64));
										if v199 {
											(v244, v245, v246, v247, v248, v249) = (v197, v238, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v19);
											'l24: loop {
												'b35: {
													v251 = bsl_w(v244, sub64(v245, v246), v247);
													v255 = cne_r(and_r(lt64(splat64(1u64 as u64), v251), splat(1)), splat((0i64 as i32) as u32));
													v256 = and_r(v244, v255);
													v257 = bic_r(v244, v255);
													v258 = any(&v256);
													if v258 {
														v265 = add64(v246, shr64(v251, (1u64 as u32) % 64));
														v266 = mul64(v265, v210);
														v268 = lo::<1, 2>(shr64(v266, (6u64 as u32) % 64));
														v270 = and_r((lo::<1, 2>(v266)), splat(63u32 as u32));
														v272 = add_r(v237, R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
														v275 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v272), 1);
														v276 = add_r(v272, splat(8u32 as u32));
														v279 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v276), 1);
														v282 = shrv64(v275, and_r(lo::<1, 2>(cat_w(and_r(v270, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
														v283 = shl64(v279, (1u64 as u32) % 64);
														v293 = cne_r(and_r(ge64(v33, and_r(orr_r(v282, shlv64(v283, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v270), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v222)), splat(1)), splat((0i64 as i32) as u32));
														v294 = bic_r(v256, v293);
														v295 = bsl_w(v294, v246, v265);
														v296 = bsl_w(v294, v265, v245);
														v297 = bsl_w(v256, v295, v246);
														v298 = bsl_w(v256, v296, v245);
														(v301, v302) = (v297, v298);
														break 'b35;
													} else {
														(v301, v302) = (v246, v245);
														break 'b35;
													}
												}
												v303 = bsl_w(v257, v301, v248);
												v304 = orr_r(v249, v257);
												v305 = bic_r(v244, v304);
												v306 = any(&v305);
												if v306 {
													(v244, v245, v246, v247, v248, v249) = (v305, v302, v301, v251, v303, v304);
													continue 'l24;
												} else {
													v260 = v303;
													break 'b25;
												}
											}
										} else {
											v260 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v199 {
										v310 = mul64(v260, v41);
										v312 = lo::<1, 2>(shr64(v310, (6u64 as u32) % 64));
										v314 = and_r((lo::<1, 2>(v310)), splat(63u32 as u32));
										v316 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v319 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v316), 1);
										v320 = add_r(v316, splat(8u32 as u32));
										v323 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v320), 1);
										v326 = shrv64(v319, and_r(lo::<1, 2>(cat_w(and_r(v314, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
										v327 = shl64(v323, (1u64 as u32) % 64);
										v335 = bsl_w(v197, add64(v45, and_r(orr_r(v326, shlv64(v327, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v314), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55)), splat64(0u64 as u64));
										v241 = v335;
										break 'b23;
									} else {
										v241 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v241 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v242 = any(&v198);
								if v242 {
									'b36: {
										v341 = cne_r(and_r(ceq_r(v36, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v342 = and_r(v198, v341);
										v343 = bic_r(v198, v341);
										v344 = any(&v342);
										if v344 {
											v350 = add_r(a1, splat(12u32 as u32));
											v353 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v350), 1);
											v354 = cat_w(v353, R([vdupq_n_u32(0); 1]));
											v358 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v353, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v362 = cne_r(and_r(ge64(v354, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v363 = bic_r(v342, v362);
											v364 = bsl_w(v363, v358, splat64(18446744073709551615u64 as u64));
											v365 = mul64(v33, v354);
											v367 = lo::<1, 2>(shr64(v365, (6u64 as u32) % 64));
											v369 = and_r((lo::<1, 2>(v365)), splat(63u32 as u32));
											v371 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v367.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v374 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v371), 1);
											v375 = add_r(v371, splat(8u32 as u32));
											v378 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v375), 1);
											v381 = shrv64(v374, and_r(lo::<1, 2>(cat_w(and_r(v369, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v382 = shl64(v378, (1u64 as u32) % 64);
											v388 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v369), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v364);
											v389 = add_r(a1, splat(56u32 as u32));
											v392 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v389), 1);
											v394 = v392;
											v395 = and_r(v389, splat(v71 as u32));
											v397 = add_r(v395, mul_r(v394, splat(8u32 as u32)));
											v398 = mul64(v388, v41);
											v400 = lo::<1, 2>(shr64(v398, (6u64 as u32) % 64));
											v402 = and_r((lo::<1, 2>(v398)), splat(63u32 as u32));
											v404 = add_r(v397, R(core::array::from_fn(|r| vshlq_u32(v400.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v407 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v404), 1);
											v408 = add_r(v404, splat(8u32 as u32));
											v411 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v408), 1);
											v414 = shrv64(v407, and_r(lo::<1, 2>(cat_w(and_r(v402, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v415 = shl64(v411, (1u64 as u32) % 64);
											v423 = bsl_w(v342, add64(v45, and_r(orr_r(v414, shlv64(v415, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v402), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55)), splat64(0u64 as u64));
											v426 = v423;
											break 'b36;
										} else {
											v426 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v427 = any(&v343);
										if v427 {
											v429 = add_r(a1, splat(12u32 as u32));
											v432 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v429), 1);
											v433 = cat_w(v432, R([vdupq_n_u32(0); 1]));
											v437 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v432, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v441 = cne_r(and_r(ge64(v433, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v442 = bic_r(v343, v441);
											v443 = bsl_w(v442, v437, splat64(18446744073709551615u64 as u64));
											v444 = add_r(a1, splat(16u32 as u32));
											v447 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v444), 1);
											v448 = cat_w(v447, R([vdupq_n_u32(0); 1]));
											v449 = add_r(a1, splat(56u32 as u32));
											v452 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v449), 1);
											v454 = v452;
											v455 = and_r(v449, splat(v71 as u32));
											v457 = add_r(v455, mul_r(v454, splat(8u32 as u32)));
											v462 = shl64(add64(shr64(add64(mul64(v448, v41), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v463 = shr64(v33, (7u64 as u32) % 64);
											v464 = mul64(v463, v41);
											v466 = lo::<1, 2>(shr64(v464, (6u64 as u32) % 64));
											v468 = and_r((lo::<1, 2>(v464)), splat(63u32 as u32));
											v470 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v466.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v473 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v470), 1);
											v474 = add_r(v470, splat(8u32 as u32));
											v477 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v474), 1);
											v480 = shrv64(v473, and_r(lo::<1, 2>(cat_w(and_r(v468, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v481 = shl64(v477, (1u64 as u32) % 64);
											v487 = and_r(orr_r(v480, shlv64(v481, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v468), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v55);
											v489 = add64(v462, mul64(v463, v433));
											v491 = lo::<1, 2>(shr64(v489, (6u64 as u32) % 64));
											v493 = and_r((lo::<1, 2>(v489)), splat(63u32 as u32));
											v495 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v498 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v495), 1);
											v499 = add_r(v495, splat(8u32 as u32));
											v502 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v499), 1);
											v505 = shrv64(v498, and_r(lo::<1, 2>(cat_w(and_r(v493, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v506 = shl64(v502, (1u64 as u32) % 64);
											v512 = and_r(orr_r(v505, shlv64(v506, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v493), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v443);
											v513 = and_r(v512, splat64(127u64 as u64));
											v514 = shr64(v512, (7u64 as u32) % 64);
											v517 = add64(v514, mul64(and_r(v33, splat64(127u64 as u64)), v513));
											v522 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v513)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v526 = cne_r(and_r(ge64(v513, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v527 = bic_r(v343, v526);
											v528 = bsl_w(v527, v522, splat64(18446744073709551615u64 as u64));
											v530 = lo::<1, 2>(shr64(v517, (6u64 as u32) % 64));
											v532 = and_r((lo::<1, 2>(v517)), splat(63u32 as u32));
											v534 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v530.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v537 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v534), 1);
											v538 = add_r(v534, splat(8u32 as u32));
											v541 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v538), 1);
											v544 = shrv64(v537, and_r(lo::<1, 2>(cat_w(and_r(v532, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v545 = shl64(v541, (1u64 as u32) % 64);
											v551 = and_r(orr_r(v544, shlv64(v545, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v532), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v528);
											v554 = bsl_w(v343, add64(add64(v45, v487), v551), v426);
											v557 = v554;
											break 'b41;
										} else {
											v557 = v426;
											break 'b41;
										}
									}
									v558 = bsl_w(v198, v557, v241);
									v347 = v558;
									break 'b34;
								} else {
									v347 = v241;
									break 'b34;
								}
							}
							v348 = bsl_w(v123, v347, v158);
							v202 = v348;
							break 'b20;
						} else {
							v202 = v158;
							break 'b20;
						}
					}
					v203 = bsl_w(v81, v202, v115);
					v127 = v203;
					break 'b11;
				} else {
					v127 = v115;
					break 'b11;
				}
			}
			v128 = bsl_w(v61, v127, v62);
			v85 = v128;
			break 'b5;
		} else {
			v85 = v62;
			break 'b5;
		}
	}
	return v85;
}

/// `xt_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09a80e36369e292b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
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
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = fla(cx.fp as u64 + 8192, 280);
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v0)] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v0)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a5)[first(&v0)] as u64);
		v31 = eq64(a5, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			i5e8bdc134e44fc94(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v0, a0, a1, a2, a3, a4, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v37 = fla(cx.fp as u64 + 45568, 280);
			cpy(at((cx.fp as u64 + 8192), iota(0), 280), at((cx.fp as u64 + 45568), iota(0), 280), &v0, 280);
			break 'b3;
		} else {
			ibf7bc70efff8024b(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v0, v10, v14, v19, v24, a4, v29, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v41 = fla(cx.fp as u64 + 45568, 280);
			cpy(at((cx.fp as u64 + 8192), iota(0), 280), at((cx.fp as u64 + 45568), iota(0), 280), &v0, 280);
			break 'b3;
		}
	}
	v44 = fla(cx.fp as u64 + 17408, 280);
	cpy(at((cx.fp as u64 + 17408), iota(0), 280), at((cx.fp as u64 + 8192), iota(0), 280), &v0, 280);
	return ;
}

/// `po_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09ee20f8e32a922f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v65: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v102: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v1)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a4)[first(&v1)] as u64);
		v32 = eq64(a4, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = i17ba69fe83fbec5b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
			sta_u32(a3, v1, splat(4294967295u32 as u32));
			sta_u32(a4, v1, splat(4294967295u32 as u32));
			v40 = lda_u64(a1, v1);
			v41 = i2075be578262df09(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
			v42 = i0094954b5bae17ba(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, v40, v37, v41);
			v44 = cne_r(v42, splat(4294967295u32 as u32));
			v45 = and_r(v1, v44);
			v46 = bic_r(v1, v45);
			v47 = any(&v46);
			if v47 {
				v53 = lo::<1, 2>(v37);
				v54 = add64(a1, splat64(8u64 as u64));
				v55 = lda_u64(v54, v46);
				v57 = lda_u32(add64(v55, splat64(320u64 as u64)), v46);
				(v60, v61, v62) = (v46, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v63 = any(&v60);
						if v63 {
							v73 = clt_r(v61, v57);
							v76 = and_r(v73, ceq_r(v62, splat(4294967295u32 as u32)));
							v77 = and_r(v60, v76);
							v78 = any(&v77);
							if v78 {
								v81 = cne_r(v53, splat(0u32 as u32));
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = lda_u64(v54, v83);
								v91 = lda_u32(add64(v84, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v61), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v83);
								v94 = and_r(v81, ceq_r(v91, v53));
								v95 = and_r(v77, v94);
								v96 = bsl_r(v95, v61, v62);
								v97 = bic_r(v77, v45);
								v98 = any(&v97);
								if v98 {
									v102 = bsl_r(v97, add_r(v61, splat(1u32 as u32)), v61);
									(v60, v61, v62) = (v97, v102, v96);
									continue 'l6;
								} else {
									v65 = v96;
									break 'b11;
								}
							} else {
								v65 = v62;
								break 'b11;
							}
						} else {
							v65 = v62;
							break 'b11;
						}
					}
					v67 = ceq_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v46, v67);
					v69 = orr_r(v45, v68);
					v70 = bic_r(v46, v69);
					v71 = any(&v70);
					if v71 {
						v105 = lda_u64(v54, v70);
						v106 = mul_r(splat(8u32 as u32), v65);
						v112 = lda_u32(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
						sta_u32(a4, v70, v112);
						v114 = lda_u64(v54, v70);
						v120 = lda_u32(add64(v114, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
						sta_u32(a3, v70, v120);
						v122 = bsl_r(v70, v65, splat(4294967295u32 as u32));
						v51 = v122;
						break 'b5;
					} else {
						v51 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v51 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v49 = i052b5e5064175b96(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, v25, v30);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `clif_f16_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a1cf56700405d1b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v29 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))))), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}

