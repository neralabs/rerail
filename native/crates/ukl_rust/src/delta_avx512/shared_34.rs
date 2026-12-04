//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b4ab6f9ca6ec983(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: u32;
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
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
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
			v35 = lda_u32(add64(a1, splat64((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v37 = add_r(v35, splat(8u32.wrapping_mul(a3) as u32));
			v38 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(0u32 as u32), 4u32);
			v39 = lo::<1, 2>(v38);
			v40 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(4u32 as u32), 4u32);
			v41 = lo::<1, 2>(v40);
			v43 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
			v44 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, v43, 4u32);
			v45 = lo::<1, 2>(v44);
			v47 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, add_r(v43, splat(4u32 as u32)), 4u32);
			v48 = lo::<1, 2>(v47);
			(v54, v55, v56) = (v1, v45, v48);
			'l3: loop {
				'b9: {
					v57 = any(&v54);
					if v57 {
						v65 = clt_r(v55, v56);
						v66 = and_r(v54, v65);
						v67 = any(&v66);
						if v67 {
							v71 = R(core::array::from_fn(|r| vshlq_u32(add_r(v55, v56).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
							v73 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v66, a0, v41, mul_r(splat(8u32 as u32), v71), 4u32);
							v76 = clt_r((lo::<1, 2>(v73)), a4);
							v77 = and_r(v66, v76);
							v78 = bic_r(v66, v76);
							v80 = bsl_r(v77, add_r(v71, splat(1u32 as u32)), v55);
							v81 = bsl_r(v78, v71, v56);
							(v54, v55, v56) = (v66, v80, v81);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v59 = clt_r(v55, v48);
					v60 = v59;
					v61 = and_r(v1, v60);
					v62 = any(&v61);
					if v62 {
						v85 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v61, a0, v41, mul_r(splat(8u32 as u32), v55), 4u32);
						v88 = bsl_r(v61, ceq_r((lo::<1, 2>(v85)), a4), v59);
						v91 = v88;
						break 'b12;
					} else {
						v91 = v59;
						break 'b12;
					}
				}
				'b15: {
					v92 = v91;
					v93 = and_r(v1, v92);
					v94 = any(&v93);
					if v94 {
						v98 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v93, a0, v41, add_r(mul_r(splat(8u32 as u32), v55), splat(4u32 as u32)), 4u32);
						v99 = lo::<1, 2>(v98);
						(v102, v103) = (v93, v99);
						break 'b15;
					} else {
						(v102, v103) = (v7, splat(v11 as u32));
						break 'b15;
					}
				}
				v104 = bic_r(v1, v102);
				v105 = bsl_r(v104, splat(0u32 as u32), v103);
				v52 = v105;
				break 'b4;
			}
		} else {
			v50 = i2ae579d8d2ad615c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v52 = v50;
			break 'b4;
		}
	}
	return v52;
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b64f12fed48525d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	v2 = k;
	v21 = (l64(a0)[first(&v2)] as u64);
	v23 = eq64(a0, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = (l64(a1)[first(&v2)] as u64);
	v27 = eq64(a1, splat64(v25 as u64));
	v28 = bic_r(v2, v27);
	v29 = orr_r(v24, v28);
	v30 = any(&v29);
	if v30 {
		v32 = add64(a0, splat64(240u64 as u64));
		v33 = lda_u64(v32, v2);
		v34 = add64(a0, splat64(300u64 as u64));
		v35 = lda_u32(v34, v2);
		v38 = lda_u32(add64(v33, cat_w(v35, R([vdupq_n_u32(0); 1]))), v2);
		(v42, v43, v44) = (v2, v38, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v42);
				if v45 {
					v104 = cgt_r(sub_r(v43, v44), splat(1u32 as u32));
					v105 = and_r(v42, v104);
					v106 = any(&v105);
					if v106 {
						v110 = R(core::array::from_fn(|r| vshlq_u32(add_r(v44, v43).0[r], vdupq_n_s32(-1))));
						v111 = lda_u64(v32, v105);
						v112 = lda_u32(v34, v105);
						v113 = add_r(v112, splat(64u32 as u32));
						v119 = lda_u32(add64(v111, cat_w(add_r(add_r(v113, mul_r(v110, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v105);
						v121 = cle_r(v119, a2);
						v122 = and_r(v105, v121);
						v123 = bic_r(v105, v121);
						v124 = bsl_r(v122, v110, v44);
						v125 = bsl_r(v123, v110, v43);
						(v42, v43, v44) = (v105, v125, v124);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v47 = lda_u32(v34, v2);
				v48 = add_r(v47, splat(64u32 as u32));
				v50 = add_r(v48, mul_r(v44, splat(32u32 as u32)));
				v51 = lda_u64(v32, v2);
				v54 = lda_u32(add64(v51, cat_w(v50, R([vdupq_n_u32(0); 1]))), v2);
				v55 = lda_u64(v32, v2);
				v59 = lda_u32(add64(v55, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v60 = lda_u64(v32, v2);
				v64 = lda_u32(add64(v60, cat_w(add_r(v50, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v65 = lda_u64(v32, v2);
				v69 = lda_u32(add64(v65, cat_w(add_r(v50, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v70 = lda_u64(v32, v2);
				v74 = lda_u32(add64(v70, cat_w(add_r(v50, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v75 = lda_u64(v32, v2);
				v79 = lda_u32(add64(v75, cat_w(add_r(v50, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v80 = lda_u64(v32, v2);
				v84 = lda_u32(add64(v80, cat_w(add_r(v50, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v85 = sub_r(a2, v84);
				v86 = fla(cx.fp as u64 + 14336, 32);
				v88 = ceq_r(v64, splat(1u32 as u32));
				v89 = bic_r(v2, v88);
				v90 = bsl_r(v89, v69, splat(0u32 as u32));
				v92 = ceq_r(v64, splat(2u32 as u32));
				v93 = bic_r(v2, v92);
				v94 = bsl_r(v93, v74, splat(0u32 as u32));
				v95 = fla(cx.fp as u64 + 15360, 32);
				v96 = (l64(v32)[first(&v2)] as u64);
				v98 = eq64(v32, splat64(v96 as u64));
				v99 = bic_r(v2, v98);
				v100 = any(&v99);
				if v100 {
					i980db000d105f057(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v32, v90, v94, v79);
					v129 = fla(cx.fp as u64 + 23552, 32);
					cpy(at((cx.fp as u64 + 15360), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v2, 32);
					break 'b11;
				} else {
					i7ab273c5ff744081(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v96, v90, v94, v79);
					v133 = fla(cx.fp as u64 + 23552, 32);
					cpy(at((cx.fp as u64 + 15360), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v2, 32);
					break 'b11;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 14336), iota(0), 32), at((cx.fp as u64 + 15360), iota(0), 32), &v2, 32);
				v137 = and_r(v2, v88);
				v138 = any(&v137);
				if v138 {
					'b17: {
						v140 = fla(cx.fp as u64 + 16384, 32);
						v141 = (l64(v32)[first(&v137)] as u64);
						v143 = eq64(v32, splat64(v141 as u64));
						v144 = bic_r(v137, v143);
						v145 = any(&v144);
						if v145 {
							i630d5b4cd364b587(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v137, v32, v69, v74);
							v172 = fla(cx.fp as u64 + 23552, 32);
							cpy(at((cx.fp as u64 + 16384), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v137, 32);
							break 'b17;
						} else {
							i07baecfd5bc39d7d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v137, v141, v69, v74);
							v176 = fla(cx.fp as u64 + 23552, 32);
							cpy(at((cx.fp as u64 + 16384), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v137, 32);
							break 'b17;
						}
					}
					cpy(at((cx.fp as u64 + 14336), iota(0), 32), at((cx.fp as u64 + 16384), iota(0), 32), &v137, 32);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v149 = ceq_r(v59, splat(0u32 as u32));
			v150 = bic_r(v2, v149);
			v152 = add_r(v54, bsl_r(v150, splat(56u32 as u32), splat(48u32 as u32)));
			v155 = cat_w(and_r(v152, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v158 = lda_u32(add64(a1, cat_w(v152, R([vdupq_n_u32(0); 1]))), v2);
			v162 = lo::<1, 2>(add64(v155, mul64(sx64(v158), splat64((8i64 as i64) as u64))));
			v166 = add64(a1, cat_w(add_r(v162, mul_r(splat(8u32 as u32), v85)), R([vdupq_n_u32(0); 1])));
			v168 = i1b5a75f9d07d721b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v54, v86, v59, bsl_r(v93, splat(0u32 as u32), v74), v85);
			sta_u64(v166, v2, v168);
			return ;
		}
	} else {
		i53db44d460be518e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2);
		return ;
	}
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b89d8a4fb3d4a10(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v45: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v47: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	'b4: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v27 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v26 as u32));
			v28 = (((a2 as u64)) as *const u64).read_unaligned();
			v30 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, splat(((v28 as u32)) as u32));
			v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v33 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v32 as u32));
			v35 = lda_u64(add64(v30, splat64(328u64 as u64)), v4);
			v36 = lo::<1, 2>(v35);
			(v42, v43, v44) = (v4, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v55 = clt_r(v43, v36);
						v56 = and_r(v42, v55);
						v57 = any(&v56);
						if v57 {
							v64 = lda_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1]))), v56);
							v66 = bsl_r(v56, add_r(v44, v64), v44);
							if v57 {
								v70 = bsl_r(v56, add_r(v43, splat(1u32 as u32)), v43);
								(v42, v43, v44) = (v56, v70, v66);
								continue 'l3;
							} else {
								v47 = v66;
								break 'b9;
							}
						} else {
							v47 = v44;
							break 'b9;
						}
					} else {
						v47 = v44;
						break 'b9;
					}
				}
				sta_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v36)), R([vdupq_n_u32(0); 1]))), v4, v47);
				v40 = v36;
				break 'b4;
			}
		} else {
			v38 = if2ce2962022f8ecf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v40 = splat(v38 as u32);
			break 'b4;
		}
	}
	return v40;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb02ddd318be0fc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		ib2860d13266d6f98(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bba85ae48515a97(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v29: i64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: i64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v86: bool;
	let mut v81: u32;
	let mut v83: u32;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v94: u32;
	let mut v235: R<2>;
	let mut v233: R<2>;
	let mut v97: i64;
	let mut v101: i64;
	let mut v102: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: i64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v124: i64;
	let mut v129: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v237: R<2>;
	let mut v175: R<2>;
	let mut v179: u64;
	let mut v245: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v191: R<2>;
	let mut v195: u64;
	let mut v316: u32;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: u64;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v220: bool;
	let mut v218: bool;
	let mut v221: bool;
	let mut v223: u32;
	'b4: {
		v4 = k;
		v29 = 0i64;
		v34 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v41 = fla(cx.fp as u64 + 12800, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 12808, 88);
		v44 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v44 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 12816, 88);
		v47 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v47, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v49 = add64(v41, splat64(40u64 as u64));
		v50 = (cx.fp as u64 + 20992);
		(((v50 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v53 = (cx.fp as u64 + 21000);
		(((v53 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v55 = (cx.fp as u64 + 21504);
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v55 as u64) as *mut u8, 16); }
		v57 = (cx.fp as u64 + 15616);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v57 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v57 as u64); 16], &v4, 16);
		v60 = add64(v41, splat64(56u64 as u64));
		(((v50 as u64)) as *mut u64).write_unaligned(0u64);
		(((v53 as u64)) as *mut i64).write_unaligned(v44);
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v55 as u64) as *mut u8, 16); }
		v64 = (cx.fp as u64 + 16128);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v64 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v64 as u64); 16], &v4, 16);
		v67 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v69 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v71 = fla(cx.fp as u64 + 12884, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(v36 as u32), |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < v36)) {
			(v75, v76, v77, v78, v79) = (0u32, splat64(v29 as u64), splat64(v29 as u64), splat64(v29 as u64), false);
			'l3: loop {
				'b9: {
					v81 = v38.wrapping_add(v75.wrapping_mul(v40));
					v83 = v36.wrapping_sub(v75.wrapping_mul(128u32));
					if ((128u32 < v83)) {
						v94 = 128u32;
						break 'b9;
					} else {
						v94 = v83;
						break 'b9;
					}
				}
				'b15: {
					v97 = (((v34.wrapping_add(((v81 as u64))) as u64)) as *const i64).read_unaligned();
					v101 = (((v34.wrapping_add(((v81.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v102 = (cx.fp as u64 + 18176);
					v106 = (((v34.wrapping_add(((v81.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v102 as u64)) as *mut u64).write_unaligned(v106);
					v108 = (cx.fp as u64 + 18184);
					v112 = (((v34.wrapping_add(((v81.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v108 as u64)) as *mut i64).write_unaligned(v112);
					v114 = (cx.fp as u64 + 18688);
					v118 = (((v34.wrapping_add(((v81.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v114 as u64)) as *mut u64).write_unaligned(v118);
					v120 = (cx.fp as u64 + 18696);
					v124 = (((v34.wrapping_add(((v81.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v120 as u64)) as *mut i64).write_unaligned(v124);
					v129 = (((v34.wrapping_add(((v81.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v132 = v34.wrapping_add(((v81.wrapping_add(48u32) as u64)));
					v133 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
					(((v132 as u64)) as *mut u64).write_unaligned((l64(v133)[last(&v4)] as u64));
					v137 = v34.wrapping_add(((v81.wrapping_add(60u32) as u64)));
					v138 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
					(((v137 as u64)) as *mut u32).write_unaligned((words1(v138)[last(&v4)] as u32));
					v140 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
					v142 = lt64s(splat64(v97 as u64), v140);
					v143 = and_r(v4, v142);
					v144 = bic_r(v4, v142);
					v145 = bsl_w(v143, splat64(v97 as u64), v76);
					v146 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
					v147 = bsl_w(v144, v146, v145);
					{ let i = words1(iota(0)); stj_u64(v4, v147, |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v149 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
					v151 = lt64s(v149, splat64(v101 as u64));
					v152 = and_r(v4, v151);
					v153 = bic_r(v4, v151);
					v154 = bsl_w(v152, splat64(v101 as u64), v77);
					v155 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
					v156 = bsl_w(v153, v155, v154);
					{ let i = words1(iota(0)); stj_u64(v4, v156, |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v158 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
					v160 = lt64s(v158, splat64(v97 as u64));
					v161 = and_r(v4, v160);
					v162 = bic_r(v4, v160);
					v163 = bsl_w(v161, splat64(v97 as u64), v78);
					v164 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
					v165 = bsl_w(v162, v164, v163);
					{ let i = words1(iota(0)); stj_u64(v4, v165, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v167 = fla(cx.fp as u64 + 19456, 16);
					v168 = (l64(v49)[first(&v4)] as u64);
					v170 = eq64(v49, splat64(v168 as u64));
					v171 = bic_r(v4, v170);
					v172 = any(&v171);
					if v172 {
						ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v49, splat64(v102 as u64));
						v175 = fla(cx.fp as u64 + 22528, 16);
						cpy(at((cx.fp as u64 + 19456), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v4, 16);
						break 'b15;
					} else {
						i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v168, v102);
						v179 = (cx.fp as u64 + 22528);
						cpy(at((cx.fp as u64 + 19456), iota(0), 16), [(v179 as u64); 16], &v4, 16);
						break 'b15;
					}
				}
				'b21: {
					cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19456), iota(0), 16), &v4, 16);
					v183 = fla(cx.fp as u64 + 19968, 16);
					v184 = (l64(v60)[first(&v4)] as u64);
					v186 = eq64(v60, splat64(v184 as u64));
					v187 = bic_r(v4, v186);
					v188 = any(&v187);
					if v188 {
						i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v60, splat64(v114 as u64));
						v191 = fla(cx.fp as u64 + 22528, 16);
						cpy(at((cx.fp as u64 + 19968), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v4, 16);
						break 'b21;
					} else {
						iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v184, v114);
						v195 = (cx.fp as u64 + 22528);
						cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v195 as u64); 16], &v4, 16);
						break 'b21;
					}
				}
				'b25: {
					cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 19968), iota(0), 16), &v4, 16);
					v199 = (v129 & 65535u32);
					v200 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u32(v4, add_r(v200, splat(v199 as u32)), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v203 = (v94 as u64);
					v204 = (v101 as u64);
					v207 = (v204.wrapping_sub(((v97 as u64))).leading_zeros() as u64);
					v211 = v203.wrapping_mul(((64u32.wrapping_sub(((v207 as u32))) as u64)));
					v212 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v4, add64(v212, splat64(v211 as u64)), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					if v79 {
						v220 = v79;
						break 'b25;
					} else {
						v218 = (v129.wrapping_shr(16u32 as u32) != 0u32);
						v220 = v218;
						break 'b25;
					}
				}
				v221 = any(&v4);
				if v221 {
					v223 = v75.wrapping_add(1u32);
					if v221 {
						if ((v223.wrapping_mul(128u32) < v36)) {
							(v75, v76, v77, v78, v79) = (v223, v147, v156, v165, v220);
							continue 'l3;
						} else {
							v86 = v220;
							break 'b4;
						}
					} else {
						v86 = v220;
						break 'b4;
					}
				} else {
					v86 = v220;
					break 'b4;
				}
			}
		} else {
			v86 = false;
			break 'b4;
		}
	}
	'b10: {
		v87 = fla(cx.fp as u64 + 12824, 88);
		v88 = (v36 == 0u32);
		if v88 {
			v235 = splat64((0i64 as i64) as u64);
			break 'b10;
		} else {
			v233 = i6575236c42f58cda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, 0u32);
			v235 = v233;
			break 'b10;
		}
	}
	'b16: {
		{ let i = words1(iota(0)); stj_u64(v4, v235, |j| (((cx.fp as u64 + 12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v237 = fla(cx.fp as u64 + 12832, 88);
		if v88 {
			v245 = splat64((0i64 as i64) as u64);
			break 'b16;
		} else {
			v240 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
			v242 = i6575236c42f58cda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, v36.wrapping_sub(1u32));
			v243 = i55659589d2c498d3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v240, v242, v36);
			v245 = v243;
			break 'b16;
		}
	}
	'b22: {
		{ let i = words1(iota(0)); stj_u64(v4, v245, |j| (((cx.fp as u64 + 12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v248 = add64(splat64(v34 as u64), cat_w(a2, R([vdupq_n_u32(0); 1])));
		v249 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
		{ let i = words1(a2); stj_u64(v4, v249, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v251 = add_r(a2, splat(8u32 as u32));
		v253 = add64(splat64(v34 as u64), cat_w(v251, R([vdupq_n_u32(0); 1])));
		v254 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(v251); stj_u64(v4, v254, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v256 = add_r(a2, splat(16u32 as u32));
		v258 = add64(splat64(v34 as u64), cat_w(v256, R([vdupq_n_u32(0); 1])));
		v259 = fla(cx.fp as u64 + 12840, 88);
		v260 = ld_u64(((cx.fp as u64 + 12840)) as *const u8, iota(0), 88);
		{ let i = words1(v256); stj_u64(v4, v260, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v262 = add_r(a2, splat(24u32 as u32));
		v264 = add64(splat64(v34 as u64), cat_w(v262, R([vdupq_n_u32(0); 1])));
		v265 = fla(cx.fp as u64 + 12848, 88);
		v266 = ld_u64(((cx.fp as u64 + 12848)) as *const u8, iota(0), 88);
		{ let i = words1(v262); stj_u64(v4, v266, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v268 = add_r(a2, splat(32u32 as u32));
		v270 = add64(splat64(v34 as u64), cat_w(v268, R([vdupq_n_u32(0); 1])));
		v271 = fla(cx.fp as u64 + 12856, 88);
		v272 = ld_u64(((cx.fp as u64 + 12856)) as *const u8, iota(0), 88);
		{ let i = words1(v268); stj_u64(v4, v272, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v274 = add_r(a2, splat(40u32 as u32));
		v276 = add64(splat64(v34 as u64), cat_w(v274, R([vdupq_n_u32(0); 1])));
		v277 = fla(cx.fp as u64 + 12864, 88);
		v278 = ld_u64(((cx.fp as u64 + 12864)) as *const u8, iota(0), 88);
		{ let i = words1(v274); stj_u64(v4, v278, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v280 = add_r(a2, splat(48u32 as u32));
		v282 = add64(splat64(v34 as u64), cat_w(v280, R([vdupq_n_u32(0); 1])));
		v283 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
		{ let i = words1(v280); stj_u64(v4, v283, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v285 = add_r(a2, splat(56u32 as u32));
		v287 = add64(splat64(v34 as u64), cat_w(v285, R([vdupq_n_u32(0); 1])));
		v288 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
		{ let i = words1(v285); stj_u32(v4, v288, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v290 = add_r(a2, splat(60u32 as u32));
		v292 = add64(splat64(v34 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
		v293 = ld_u32(((cx.fp as u64 + 12884)) as *const u8, iota(0), 88);
		{ let i = words1(v290); stj_u32(v4, v293, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v295 = add_r(a2, splat(64u32 as u32));
		v297 = add64(splat64(v34 as u64), cat_w(v295, R([vdupq_n_u32(0); 1])));
		v298 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
		{ let i = words1(v295); stj_u64(v4, v298, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v300 = add_r(a2, splat(72u32 as u32));
		v302 = add64(splat64(v34 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
		v303 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
		{ let i = words1(v300); stj_u64(v4, v303, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v305 = add_r(a2, splat(80u32 as u32));
		v307 = add64(splat64(v34 as u64), cat_w(v305, R([vdupq_n_u32(0); 1])));
		v308 = ld_u64(((cx.fp as u64 + 12832)) as *const u8, iota(0), 88);
		{ let i = words1(v305); stj_u64(v4, v308, |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v310 = add_r(a2, splat(88u32 as u32));
		v312 = add64(splat64(v34 as u64), cat_w(v310, R([vdupq_n_u32(0); 1])));
		if v86 {
			v316 = 1u32;
			break 'b22;
		} else {
			v316 = 0u32;
			break 'b22;
		}
	}
	{ let i = words1(v310); stj_u32(v4, splat(v316 as u32), |j| ((0u64.wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bceb8a8fa071697(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v9: R<1>;
	let mut v21: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v99: R<2>;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v182: u64;
	let mut v183: bool;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v209: u64;
	let mut v210: bool;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	v9 = k;
	v21 = 0u64;
	v26 = fla(cx.fp as u64 + 3072, 248);
	cpy(at((cx.fp as u64 + 3072), iota(0), 248), l64(a0), &v9, 88);
	v28 = fla(cx.fp as u64 + 3160, 248);
	v29 = add64(a0, splat64(84u64 as u64));
	v30 = lda_u32(v29, v9);
	v31 = ceq_r(v30, splat(0u32 as u32));
	v32 = v31;
	v33 = bic_r(v9, v32);
	v34 = lda_u64(a0, v33);
	v35 = add64(a0, splat64(8u64 as u64));
	v36 = lda_u64(v35, v33);
	{ let i = words1(iota(0)); stj_u8(v9, and_r(orr_r(v31, eq64(v34, v36)), splat(1)), |j| (((cx.fp as u64 + 3160)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v40 = add64(v26, splat64(96u64 as u64));
	v41 = lda_u32(v29, v9);
	v42 = lda_u32(v29, v9);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = bic_r(v9, v44);
	v46 = lda_u64(a0, v45);
	v47 = bsl_w(v45, v46, splat64((0i64 as i64) as u64));
	v48 = fla(cx.fp as u64 + 24064, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24064)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 24068, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24068)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 24072, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24072)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v54 = fla(cx.fp as u64 + 24076, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24076)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v56 = fla(cx.fp as u64 + 24080, 64);
	{ let i = words1(iota(0)); stj_u32(v9, v41, |j| (((cx.fp as u64 + 24080)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 24088, 64);
	{ let i = words1(iota(0)); stj_u64(v9, v47, |j| (((cx.fp as u64 + 24088)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v60 = fla(cx.fp as u64 + 24096, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24096)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 24104, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24104)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 24112, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(1u64 as u64), |j| (((cx.fp as u64 + 24112)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 24120, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(0u64 as u64), |j| (((cx.fp as u64 + 24120)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v68 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 24064), iota(0), 64), &v9, 64);
	v70 = fla(cx.fp as u64 + 11008, 64);
	cpy(at((cx.fp as u64 + 11008), iota(0), 64), at((cx.fp as u64 + 26112), iota(0), 64), &v9, 64);
	cpy(at((cx.fp as u64 + 3072).wrapping_add(96u64), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 64), &v9, 64);
	v73 = cne_r(ld_u8(((cx.fp as u64 + 3160)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v74 = v73;
	v75 = and_r(v9, v74);
	v76 = fla(cx.fp as u64 + 15360, 248);
	cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v75, 248);
	v78 = bic_r(v9, v75);
	v79 = any(&v78);
	if v79 {
		'b5: {
			v81 = lda_u32(v29, v78);
			v82 = fla(cx.fp as u64 + 13312, 16);
			v83 = add64(a0, splat64(56u64 as u64));
			v84 = add64(a0, splat64(40u64 as u64));
			v85 = fla(cx.fp as u64 + 13824, 16);
			v86 = (l64(v83)[first(&v78)] as u64);
			v88 = eq64(v83, splat64(v86 as u64));
			v89 = bic_r(v78, v88);
			v90 = (l64(v84)[first(&v78)] as u64);
			v92 = eq64(v84, splat64(v90 as u64));
			v93 = bic_r(v78, v92);
			v94 = orr_r(v89, v93);
			v95 = any(&v94);
			if v95 {
				i42f61da1f112c601(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v83, v84);
				v99 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v78, 16);
				break 'b5;
			} else {
				if4aef8914117357b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v86, v90);
				v103 = (cx.fp as u64 + 25088);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), [(v103 as u64); 16], &v78, 16);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 13312), iota(0), 16), at((cx.fp as u64 + 13824), iota(0), 16), &v78, 16);
			v107 = lda_u64(v84, v78);
			v109 = sar64(v107, ((63i64 as i64) as u32) % 64);
			v111 = lda_u64(add64(a0, splat64(48u64 as u64)), v78);
			v112 = eq64(v109, v111);
			v113 = fla(cx.fp as u64 + 3304, 248);
			v114 = (!0u64);
			{ let i = words1(iota(0)); stj_u64(v78, splat64(v114 as u64), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v116 = fla(cx.fp as u64 + 3248, 248);
			{ let i = words1(iota(0)); stj_u32(v78, splat(64u32 as u32), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v118 = fla(cx.fp as u64 + 3256, 248);
			{ let i = words1(iota(0)); stj_u64(v78, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v120 = fla(cx.fp as u64 + 13320, 16);
			v121 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 16);
			v124 = and_r(eq64(v121, splat64((0i64 as i64) as u64)), v112);
			v125 = and_r(v78, v124);
			v126 = any(&v125);
			if v126 {
				v128 = ld_u64(((cx.fp as u64 + 13312)) as *const u8, iota(0), 16);
				v129 = { let w0 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				{ let i = words1(iota(0)); stj_u32(v125, sub_r(splat(64u32 as u32), (lo::<1, 2>(v129))), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v133 = cat_w(v81, R([vdupq_n_u32(0); 1]));
				v134 = ld_u32(((cx.fp as u64 + 3248)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v125, add64(shr64(add64(mul64(v133, cat_w(v134, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v141 = lda_u64(v84, v125);
				{ let i = words1(iota(0)); stj_u64(v125, v141, |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v146 = fla(cx.fp as u64 + 3232, 248);
			v147 = lda_u64(v35, v78);
			v148 = v147;
			v149 = lda_u64(a0, v78);
			v151 = sub64(v148, v149);
			v152 = { let w0 = l64(v151); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v152))), |j| (((cx.fp as u64 + 3232)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v156 = fla(cx.fp as u64 + 3264, 248);
			v157 = cat_w(v81, R([vdupq_n_u32(0); 1]));
			v158 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
			{ let i = words1(iota(0)); stj_u64(v78, add64(shr64(add64(mul64(v157, cat_w(v158, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3264)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v165 = fla(cx.fp as u64 + 3236, 248);
			v166 = { let w0 = l64(v157); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v166))), |j| (((cx.fp as u64 + 3236)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v170 = fla(cx.fp as u64 + 3272, 248);
			v171 = add64(a0, splat64(80u64 as u64));
			v172 = lda_u32(v171, v78);
			v174 = cgt_r(v172, splat(a1 as u32));
			v175 = and_r(v78, v174);
			v176 = bic_r(v78, v174);
			v177 = any(&v175);
			if v177 {
				v179 = v114.checked_div(4u64).unwrap_or(0);
				v182 = v179;
				break 'b11;
			} else {
				v182 = v21;
				break 'b11;
			}
		}
		'b14: {
			v183 = any(&v176);
			if v183 {
				v185 = lda_u32(v171, v176);
				v186 = cat_w(v185, R([vdupq_n_u32(0); 1]));
				v187 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
				v193 = bsl_w(v176, add64(shr64(add64(mul64(v186, cat_w(v187, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v182 as u64));
				v196 = v193;
				break 'b14;
			} else {
				v196 = splat64(v182 as u64);
				break 'b14;
			}
		}
		'b17: {
			{ let i = words1(iota(0)); stj_u64(v78, v196, |j| (((cx.fp as u64 + 3272)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v198 = fla(cx.fp as u64 + 3280, 248);
			v199 = lda_u32(v171, v78);
			v201 = cgt_r(v199, splat(a1 as u32));
			v202 = and_r(v78, v201);
			v203 = bic_r(v78, v201);
			v204 = any(&v202);
			if v204 {
				v206 = v114.checked_div(4u64).unwrap_or(0);
				v209 = v206;
				break 'b17;
			} else {
				v209 = v21;
				break 'b17;
			}
		}
		'b20: {
			v210 = any(&v203);
			if v210 {
				v212 = lda_u32(v171, v203);
				v213 = cat_w(v212, R([vdupq_n_u32(0); 1]));
				v214 = ld_u32(((cx.fp as u64 + 3236)) as *const u8, iota(0), 248);
				v220 = bsl_w(v203, add64(shr64(add64(mul64(v213, cat_w(v214, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v209 as u64));
				v223 = v220;
				break 'b20;
			} else {
				v223 = splat64(v209 as u64);
				break 'b20;
			}
		}
		{ let i = words1(iota(0)); stj_u64(v78, v223, |j| (((cx.fp as u64 + 3280)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v227 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v81, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
		v228 = fla(cx.fp as u64 + 3240, 248);
		v230 = lda_u64(add64(a0, splat64(16u64 as u64)), v78);
		v231 = v230;
		v232 = lda_u64(a0, v78);
		v234 = sub64(v231, v232);
		v235 = { let w0 = l64(v234); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v235))), |j| (((cx.fp as u64 + 3240)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v239 = fla(cx.fp as u64 + 3244, 248);
		v240 = add64(a0, splat64(72u64 as u64));
		v241 = lda_u64(v240, v78);
		v242 = { let w0 = l64(v241); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words1(iota(0)); stj_u32(v78, add_r(splat(7u32 as u32), sub_r(splat(64u32 as u32), (lo::<1, 2>(v242)))), |j| (((cx.fp as u64 + 3244)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v247 = fla(cx.fp as u64 + 3288, 248);
		v248 = lda_u64(v240, v78);
		{ let i = words1(iota(0)); stj_u64(v78, add64(shr64(v248, 6), splat64(2u64 as u64)), |j| (((cx.fp as u64 + 3288)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v252 = fla(cx.fp as u64 + 3296, 248);
		v253 = cat_w(v227, R([vdupq_n_u32(0); 1]));
		v254 = ld_u32(((cx.fp as u64 + 3240)) as *const u8, iota(0), 248);
		v259 = add64(shr64(add64(mul64(v253, cat_w(v254, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v260 = ld_u32(((cx.fp as u64 + 3244)) as *const u8, iota(0), 248);
		{ let i = words1(iota(0)); stj_u64(v78, add64(v259, add64(shr64(add64(mul64(v253, cat_w(v260, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64))), |j| (((cx.fp as u64 + 3296)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v268 = ld_u64(((cx.fp as u64 + 3264)) as *const u8, iota(0), 248);
		v269 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v270 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v273 = lt64(add64(v269, v270), v268);
		v274 = and_r(v78, v273);
		v275 = bic_r(v78, v273);
		v276 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v277 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v279 = bsl_w(v275, v268, add64(v276, v277));
		v280 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v282 = lt64(v280, v279);
		v283 = and_r(v78, v282);
		v284 = bic_r(v78, v282);
		v285 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v286 = bsl_w(v284, v279, v285);
		v287 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v288 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v291 = lt64(add64(v287, v288), v286);
		v292 = and_r(v78, v291);
		v293 = bic_r(v78, v291);
		v294 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v295 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v297 = bsl_w(v293, v286, add64(v294, v295));
		v298 = fla(cx.fp as u64 + 3312, 248);
		{ let i = words1(iota(0)); stj_u64(v78, v297, |j| (((cx.fp as u64 + 3312)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v78, 248);
		return ;
	} else {
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bf798f66e7b08db(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: u64;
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
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	'b5: {
		v1 = k;
		v18 = 0u32;
		v21 = (l64(a0)[first(&v1)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1)] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1)] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1)] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1)] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v58 = lda_u32(add64(a6, splat64(324u64 as u64)), v1);
				v65 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v66 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v65, splat(a11 as u32));
				v67 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
				v68 = ceq_r(v67, a9);
				v69 = v68;
				v70 = and_r(v1, v69);
				v71 = any(&v70);
				if v71 {
					v80 = lda_u32(add64(a1, cat_w(add_r(v66, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v84 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v86 = bsl_r(v70, ceq_r(v80, v84), v68);
					(v89, v90, v91, v92) = (v1, splat(0u32 as u32), splat(v18 as u32), v86);
					break 'b6;
				} else {
					(v89, v90, v91, v92) = (v1, splat(0u32 as u32), splat(v18 as u32), v68);
					break 'b6;
				}
			}
			'l6: loop {
				v93 = any(&v89);
				if v93 {
					v98 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v89);
					v99 = bsl_r(v89, v98, v91);
					v102 = and_r(clt_r(v90, v99), v92);
					v103 = and_r(v89, v102);
					v104 = any(&v103);
					if v104 {
						v107 = (words1(v90)[first(&v103)] as u32);
						v108 = if572f8094be82abe(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a7, a8, v107);
						v109 = if572f8094be82abe(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a10, v66, v107);
						v111 = bsl_r(v103, eq64(v108, v109), v92);
						if v104 {
							v115 = bsl_r(v103, add_r(v90, splat(1u32 as u32)), v90);
							(v89, v90, v91, v92) = (v103, v115, v99, v111);
							continue 'l6;
						} else {
							v75 = v111;
							break 'b5;
						}
					} else {
						v75 = v92;
						break 'b5;
					}
				} else {
					v75 = v92;
					break 'b5;
				}
			}
		} else {
			v73 = i18470b2833745844(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, a7, a8, a9, a10, a11, a12);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c03a44a44ed5e81(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i3b6d8cb8aa8ef176(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c687eefac105b19(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u64;
	let mut v24: bool;
	let mut v45: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v40: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v56: bool;
	let mut v53: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v82: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v69: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v74: u64;
	let mut v78: u64;
	let mut v76: u64;
	let mut v79: u64;
	'b3: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v15 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v17 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v15 {
			v26 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v24 = (v17 < 32u32);
				if v24 {
					v45 = v17;
					break 'b6;
				} else {
					v45 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v45)) {
				(v28, v29, v30, v31, v32, v33) = (1u32, v7, v7, 0u64, v7, v9);
				'l9: loop {
					'b12: {
						v34 = (v19 as u64);
						v35 = (v28 as u64);
						v40 = if any(&v4) { v34.wrapping_mul(v35).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64) } else { v29 };
						if ((v40 >= v21)) {
							(v50, v51, v52) = (v30, v31, v32);
							break 'b12;
						} else {
							v56 = any(&v4);
							if v56 {
								'b21: {
									v60 = v21.wrapping_sub(v40).wrapping_sub(1u64).wrapping_mul(64u64);
									v62 = v60.checked_div(((v17 as u64))).unwrap_or(0);
									v63 = 1u64.wrapping_shl(v35 as u32);
									if ((v63 < v62)) {
										v67 = if any(&v4) { v63 } else { v30 };
										v71 = v67;
										break 'b21;
									} else {
										v69 = if any(&v4) { v62 } else { v30 };
										v71 = v69;
										break 'b21;
									}
								}
								'b27: {
									if ((v71 > v31)) {
										v74 = if any(&v4) { v71 } else { v32 };
										v78 = v74;
										break 'b27;
									} else {
										v76 = if any(&v4) { v31 } else { v32 };
										v78 = v76;
										break 'b27;
									}
								}
								v79 = if any(&v4) { v78 } else { v31 };
								(v50, v51, v52) = (v71, v79, v78);
								break 'b12;
							} else {
								(v50, v51, v52) = (v30, v31, v32);
								break 'b12;
							}
						}
					}
					v53 = any(&v4);
					if v53 {
						v82 = if any(&v4) { v28.wrapping_add(1u32) } else { v28 };
						if v53 {
							'b26: {
								if v24 {
									v87 = if any(&v4) { v17 } else { v33 };
									v91 = v87;
									break 'b26;
								} else {
									v89 = if any(&v4) { 32u32 } else { v33 };
									v91 = v89;
									break 'b26;
								}
							}
							if ((v82 < v91)) {
								(v28, v29, v30, v31, v32, v33) = (v82, v40, v50, v51, v52, v91);
								continue 'l9;
							} else {
								v26 = v51;
								break 'b3;
							}
						} else {
							v26 = v51;
							break 'b3;
						}
					} else {
						v26 = v51;
						break 'b3;
					}
				}
			} else {
				v26 = 0u64;
				break 'b3;
			}
		}
	}
	return v26;
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c6f1bb8c01832e2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v136: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v164: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64 + 7936);
	v81 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64 + 37376);
	{ let f = [(v83 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
	{ let f = [(v81 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v80 as u64) as *mut u8, 176); }
	v86 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(16u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v147);
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, ((v150 as u32)));
					ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v148, v152);
					v154 = (((v146 as u64)) as *const u32).read_unaligned();
					v155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v154);
					v156 = (((v80 as u64)) as *const u64).read_unaligned();
					v157 = (((v146 as u64)) as *const u32).read_unaligned();
					v158 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v156, v157);
					v160 = (((v158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v155, v160);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v164 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v164.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v169 = v94.wrapping_add(16u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v170);
				(((v171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v174 = (((v169 as u64)) as *const u32).read_unaligned();
				v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v174);
				(((v175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v169 as u64)) as *const u32).read_unaligned();
				v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v178);
				(((v179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v169 as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v182);
				(((v183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v169 as u64)) as *const u32).read_unaligned();
				v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v186);
				(((v187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v190);
				(((v191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v194 = (((v169 as u64)) as *const u32).read_unaligned();
				v195 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v194);
				(((v195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v198 = (((v169 as u64)) as *const u32).read_unaligned();
				v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v198);
				(((v199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v169 as u64)) as *const u32).read_unaligned();
				v203 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v202);
				(((v203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v169 as u64)) as *const u32).read_unaligned();
				v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v206);
				(((v207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v210 = (((v169 as u64)) as *const u32).read_unaligned();
				v211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v210);
				(((v211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v214 = (((v169 as u64)) as *const u32).read_unaligned();
				v215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v214);
				(((v215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v169 as u64)) as *const u32).read_unaligned();
				v219 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v218);
				(((v219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v169 as u64)) as *const u32).read_unaligned();
				v223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v222);
				(((v223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v169 as u64)) as *const u32).read_unaligned();
				v227 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v226);
				(((v227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v169 as u64)) as *const u32).read_unaligned();
				v231 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v230);
				(((v231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v169 as u64)) as *const u32).read_unaligned();
				v235 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v234);
				(((v235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v169 as u64)) as *const u32).read_unaligned();
				v239 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v238);
				(((v239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v169 as u64)) as *const u32).read_unaligned();
				v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v242);
				(((v243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v169 as u64)) as *const u32).read_unaligned();
				v247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v246);
				(((v247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v169 as u64)) as *const u32).read_unaligned();
				v251 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v250);
				(((v251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v169 as u64)) as *const u32).read_unaligned();
				v255 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v254);
				(((v255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v169 as u64)) as *const u32).read_unaligned();
				v259 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v258);
				(((v259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v169 as u64)) as *const u32).read_unaligned();
				v263 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v262);
				(((v263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v169 as u64)) as *const u32).read_unaligned();
				v267 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v266);
				(((v267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v169 as u64)) as *const u32).read_unaligned();
				v271 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v270);
				(((v271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v169 as u64)) as *const u32).read_unaligned();
				v275 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v274);
				(((v275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v169 as u64)) as *const u32).read_unaligned();
				v279 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v278);
				(((v279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v169 as u64)) as *const u32).read_unaligned();
				v283 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v282);
				(((v283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v169 as u64)) as *const u32).read_unaligned();
				v287 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v286);
				(((v287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v290 = (((v169 as u64)) as *const u32).read_unaligned();
				v291 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v290);
				(((v291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v294 = (((v169 as u64)) as *const u32).read_unaligned();
				v295 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v294);
				(((v295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v298 = (((v169 as u64)) as *const u32).read_unaligned();
				v299 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v298);
				v300 = (((v80 as u64)) as *const u64).read_unaligned();
				v301 = (((v169 as u64)) as *const u32).read_unaligned();
				v302 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v300, v301);
				v304 = (((v302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v299, v304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c70764714a6d45d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v193: u64;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v204: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v244: R<2>;
	let mut v248: u64;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v273: R<2>;
	let mut v274: u64;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v286: R<2>;
	let mut v290: u64;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 105984);
	{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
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
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 208);
				v114 = fla(cx.fp as u64 + 26624, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v68, v71, true);
				v116 = fla(cx.fp as u64 + 108544, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 108544), iota(0), 208), &v101, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v101, 208);
				v119 = fla(cx.fp as u64 + 33280, 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v121);
				v123 = fla(cx.fp as u64 + 20172, 208);
				v124 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v125 = fla(cx.fp as u64 + 35328, 64);
				v127 = splat(if ((v122 == v122)) { u32::MAX } else { 0 });
				v128 = bic_r(v101, v127);
				v129 = any(&v128);
				if v129 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v122 as u64), v124);
					v133 = fla(cx.fp as u64 + 92160, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 92160), iota(0), 64), &v101, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v122, v124);
					v137 = fla(cx.fp as u64 + 92160, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 92160), iota(0), 64), &v101, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v101, 64);
				v141 = (((v120 as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v141);
				v143 = fla(cx.fp as u64 + 37632, 104);
				v145 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v145);
				v147 = fla(cx.fp as u64 + 89088, 64);
				cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v101, 64);
				v149 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v151 = lda_u32(add64(v149, splat64(4u64 as u64)), v101);
				v152 = fla(cx.fp as u64 + 40960, 104);
				v154 = splat(if ((v146 == v146)) { u32::MAX } else { 0 });
				v155 = bic_r(v101, v154);
				v156 = (l64(v113)[first(&v101)] as u64);
				v158 = eq64(v113, splat64(v156 as u64));
				v159 = bic_r(v101, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					ie41ace405800b064(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v146 as u64), v113, v151);
					v164 = fla(cx.fp as u64 + 114688, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 114688), iota(0), 104), &v101, 104);
					break 'b16;
				} else {
					ie9601eca27612266(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v146, v156, v151);
					v168 = fla(cx.fp as u64 + 114688, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 114688), iota(0), 104), &v101, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v101, 104);
				cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v101, 64);
				v173 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(0u64 as u64)), v101);
				v177 = clt_r(v82, v175);
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					i74d068a39fcd00a9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, v119, v82);
					i202e3a2fd0222d30(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, v119, v82);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v185 = fla(cx.fp as u64 + 44288, 216);
				v186 = any(&v159);
				if v186 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
					v189 = fla(cx.fp as u64 + 104448, 216);
					cpy(at((cx.fp as u64 + 44288), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v101, 216);
					break 'b22;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v156);
					v193 = (cx.fp as u64 + 104448);
					cpy(at((cx.fp as u64 + 44288), iota(0), 216), [(v193 as u64); 16], &v101, 216);
					break 'b22;
				}
			}
			'b25: {
				v196 = ld_u32(((cx.fp as u64 + 44288)) as *const u8, iota(0), 216);
				v197 = fla(cx.fp as u64 + 51200, 216);
				if v186 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
					v200 = fla(cx.fp as u64 + 104448, 216);
					cpy(at((cx.fp as u64 + 51200), iota(0), 216), at((cx.fp as u64 + 104448), iota(0), 216), &v101, 216);
					break 'b25;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v156);
					v204 = (cx.fp as u64 + 104448);
					cpy(at((cx.fp as u64 + 51200), iota(0), 216), [(v204 as u64); 16], &v101, 216);
					break 'b25;
				}
			}
			'b30: {
				v208 = ld_u32(((cx.fp as u64 + 51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v209 = add_r(v196, v208);
				cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v101, 64);
				v211 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v213 = lda_u32(add64(v211, splat64(4u64 as u64)), v101);
				v216 = clt_r(v82, mul_r(v209, v213));
				v217 = and_r(v101, v216);
				v218 = any(&v217);
				if v218 {
					'b31: {
						v220 = fla(cx.fp as u64 + 58112, 472);
						v221 = (l64(v113)[first(&v217)] as u64);
						v223 = eq64(v113, splat64(v221 as u64));
						v224 = bic_r(v217, v223);
						v226 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v227 = bic_r(v217, v226);
						v228 = orr_r(v224, v227);
						v229 = any(&v228);
						if v229 {
							i4ce3f84f7271cf49(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, v113, splat64(v142 as u64));
							v244 = fla(cx.fp as u64 + 125952, 472);
							cpy(at((cx.fp as u64 + 58112), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v217, 472);
							break 'b31;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, v221, v142);
							v248 = (cx.fp as u64 + 125952);
							cpy(at((cx.fp as u64 + 58112), iota(0), 472), [(v248 as u64); 16], &v217, 472);
							break 'b31;
						}
					}
					i98a4af59b852f609(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, splat64(v142 as u64), v143, v220, v82);
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v232 = fla(cx.fp as u64 + 20152, 208);
			v233 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
			v234 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v233);
			cpy(at((cx.fp as u64 + 89088), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v101, 64);
			v236 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
			v238 = lda_u32(add64(v236, splat64(4u64 as u64)), v101);
			v241 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v238, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v253, v254) = (v101, splat(1u32 as u32));
			'l32: loop {
				'b37: {
					v255 = any(&v253);
					if v255 {
						v264 = clt_r(v254, v241);
						v265 = and_r(v253, v264);
						v266 = any(&v265);
						if v266 {
							v270 = bsl_r(v265, mul_r(v254, splat(2u32 as u32)), v254);
							(v253, v254) = (v265, v270);
							continue 'l32;
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				v259 = clt_r(v82, mul_r(v234, v254));
				v260 = and_r(v101, v259);
				v261 = any(&v260);
				if v261 {
					'b42: {
						v273 = fla(cx.fp as u64 + 73216, 472);
						v274 = (l64(v113)[first(&v260)] as u64);
						v276 = eq64(v113, splat64(v274 as u64));
						v277 = bic_r(v260, v276);
						v279 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v280 = bic_r(v260, v279);
						v281 = orr_r(v277, v280);
						v282 = any(&v281);
						if v282 {
							i4ce3f84f7271cf49(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v113, splat64(v142 as u64));
							v286 = fla(cx.fp as u64 + 125952, 472);
							cpy(at((cx.fp as u64 + 73216), iota(0), 472), at((cx.fp as u64 + 125952), iota(0), 472), &v260, 472);
							break 'b42;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v274, v142);
							v290 = (cx.fp as u64 + 125952);
							cpy(at((cx.fp as u64 + 73216), iota(0), 472), [(v290 as u64); 16], &v260, 472);
							break 'b42;
						}
					}
					id74848c6f3d0447d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v113, splat64(v142 as u64), v273, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c772b820aef71eb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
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
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v196: R<1>;
	let mut v173: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 1])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = ibc41a218e87e00be(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 1])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = idd5925ca2f986b69(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words1(v191)[first(&v124)] as u32);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i0882ddb25dd3be2c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_join_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca83bbbd7a02689(cx: Cx) {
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
	i8eea4e365a7eedc0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ce31b55ca458b98(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v64 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cfaa6a0aaaf62a2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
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
			v18 = i22c1c3052a9a329b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `order_rank`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d2166aa44ae68bc(cx: Cx) {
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
	id5b3771ac2f72854(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

