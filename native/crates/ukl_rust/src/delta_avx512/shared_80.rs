//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2f3a359383e5aba(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v142: R<1>;
	let mut v169: R<1>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v25 = false;
	v26 = add_r(a3, splat(40u32 as u32));
	v27 = add_r(v26, splat(8u32 as u32));
	v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v27), 1);
	v31 = add_r(v26, splat(20u32 as u32));
	v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v31), 1);
	v35 = add_r(v26, splat(24u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v41 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
	v45 = lo::<1, 2>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = add_r(v26, splat(12u32 as u32));
	v48 = add64(splat64(a0 as u64), cat_w(v46, R([vdupq_n_u32(0); 1])));
	v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v46), 1);
	(v51, v52, v53, v54) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))));
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v62, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v66 = cat_w(v30, R([vdupq_n_u32(0); 1]));
				v67 = shlv64(v65, and_r(lo::<1, 2>(v66), splat(63)));
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 1]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<1, 2>(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
					(v91, v92, v93, v94) = (v79, splat(0u32 as u32), v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(v92, v34);
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v109 = add_r(v45, mul_r(v92, splat(776u32 as u32)));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = i1b1e67ab937eac44(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 1])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v142 = bsl_r(v125, add_r(v92, splat(1u32 as u32)), v92);
										(v91, v92, v93, v94) = (v125, v142, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v145 = add_r(v52, splat(1u32 as u32));
								{ let i = words1(v46); stj_u32(v99, v145, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v147 = add_r(v26, splat(4u32 as u32));
								v149 = add64(splat64(a0 as u64), cat_w(v147, R([vdupq_n_u32(0); 1])));
								v150 = R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-2))));
								v154 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v150, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<1, 2>(v66), splat(63)));
								v156 = cat_w(and_r(v145, splat(3)), R([vdupq_n_u32(0); 1]));
								{ let i = words1(v147); stj_u32(v99, (lo::<1, 2>(add64(v154, mul64(v156, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, v150), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v169 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
							(v51, v52, v53, v54) = (v99, v169, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v172 = add_r(v26, splat(0u32 as u32));
				v174 = add64(splat64(a0 as u64), cat_w(v172, R([vdupq_n_u32(0); 1])));
				v175 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v172), 1);
				{ let i = words1(v172); stj_u32(v59, add_r(v175, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v178 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v181 = v178;
				break 'b12;
			} else {
				v181 = v58;
				break 'b12;
			}
		}
		return v181;
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id323151a1ca060b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = ib07f444418e51258(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id32499678c9ce6bc(cx: Cx) {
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
	i731cf6af9b566d67(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id383cb0ac55bd819(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v80: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v144: u32;
	let mut v147: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7680);
	v48 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 37376);
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v47 as u64); 16], &v56, 176);
				v64 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v56, v62);
				v66 = ne64(v64, splat64(0u64 as u64));
				v67 = and_r(v56, v66);
				v68 = any(&v67);
				if v68 {
					sta_u32(add64(v64, splat64(0u64 as u64)), v67, splat(0u32 as u32));
					sta_u32(add64(v64, splat64(4u64 as u64)), v67, splat(0u32 as u32));
					sta_u32(add64(v64, splat64(8u64 as u64)), v67, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v94 = (v93 != 0u32);
							if v94 {
								'b19: {
									v104 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v105 = (v104 != 0u32);
									if v105 {
										v119 = splat(if v105 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v56, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v56, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v56, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v56, v109);
							if v111 {
								v136 = a2.wrapping_add(((v80.wrapping_mul(v46) as u64)));
								v137 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v47 as u64); 16], &v110, 176);
								v139 = i4107239a00436da5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v137, splat64(v136 as u64));
								v142 = v139;
								break 'b25;
							} else {
								v142 = splat(v41 as u32);
								break 'b25;
							}
						}
						v144 = (words1(bsl_r(v132, splat(0u32 as u32), v142))[first(&v56)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, v87, a3, v144);
						if v57 {
							v147 = v80.wrapping_add(1u32);
							if v57 {
								if ((v147 < v44)) {
									v80 = v147;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id389860f9df53e82(cx: Cx) {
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
	i2ce1bb0bad653f0b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id397dd8b37ce2fb2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3b143fef9760894(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v19: R<1>;
	let mut v26: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: u64;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u32;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v133: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v134: R<1>;
	let mut v186: bool;
	let mut v151: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v188: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v236: R<1>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v26 = 0u32;
		v37 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v38 = ceq_r(v37, splat(6u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(8u32 as u32)));
		v42 = and_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			if ((a11 != 0u64)) {
				if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v48, v49) = (v42, 1u32);
				break 'b5;
			} else {
				(v48, v49) = (v42, 1u32);
				break 'b5;
			}
		} else {
			(v48, v49) = (v19, v26);
			break 'b5;
		}
	}
	'b10: {
		v50 = bic_r(v5, v48);
		v51 = any(&v50);
		if v51 {
			'b11: {
				v56 = a7.wrapping_add(324u64);
				v57 = (((v56 as u64)) as *const u32).read_unaligned();
				v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a8), splat(0u32 as u32))));
				v64 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v50, v61), 1);
				v65 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a1, v64);
				v67 = cne_r(v65, splat(0u32 as u32));
				v68 = and_r(v50, v67);
				v69 = any(&v68);
				if v69 {
					v74 = fla(cx.fp as u64 + 9984, 280);
					i81f4a9d36bcc26ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, a0, a1, a4, a7, a8, a6);
					v76 = fla(cx.fp as u64 + 49664, 280);
					cpy(at((cx.fp as u64 + 9984), iota(0), 280), at((cx.fp as u64 + 49664), iota(0), 280), &v68, 280);
					v78 = i8ee0b99ea0caa892(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, v74, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v79 = bsl_r(v68, v78, splat(v49 as u32));
					v80 = orr_r(v48, v68);
					(v83, v84) = (v80, v79);
					break 'b11;
				} else {
					(v83, v84) = (v48, splat(v49 as u32));
					break 'b11;
				}
			}
			v85 = bic_r(v50, v83);
			v86 = any(&v85);
			if v86 {
				'b16: {
					v88 = (((v56 as u64)) as *const u32).read_unaligned();
					v92 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v88 as u32), a8), splat(1u32 as u32))));
					v95 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v85, v92), 1);
					v96 = fla(cx.fp as u64 + 19200, 168);
					v97 = fla(cx.fp as u64 + 24576, 168);
					i46a4ad194d617ecb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, a0, a2, v95, a3);
					v99 = fla(cx.fp as u64 + 44032, 168);
					cpy(at((cx.fp as u64 + 24576), iota(0), 168), at((cx.fp as u64 + 44032), iota(0), 168), &v85, 168);
					cpy(at((cx.fp as u64 + 19200), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v85, 168);
					v105 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(0u32 as u32))));
					v108 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v85, v105), 1);
					v109 = v108;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v86 {
								'b30: {
									if ((a10 == 3u32)) {
										v169 = i6c780865d17456ef(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
										v170 = lo::<1, 2>(v169);
										v172 = lo::<1, 2>(shr64(v169, (32u64 as u32) % 64));
										v173 = i4fd7397d4231b104(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, v96, v172, v170);
										(v182, v183, v184, v185) = (v85, v173, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v186 = any(&v182);
												if v186 {
													v191 = cne_r(v183, splat(4294967295u32 as u32));
													v192 = and_r(v182, v191);
													v193 = any(&v192);
													if v193 {
														v196 = i87b0bda667d341ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v192, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9, v183);
														v197 = v196;
														v198 = and_r(v192, v197);
														v199 = bsl_r(v198, splat(if true { u32::MAX } else { 0 }), v184);
														v200 = orr_r(v185, v198);
														v201 = bic_r(v192, v200);
														v202 = bic_r(v201, v83);
														v203 = any(&v202);
														if v203 {
															v206 = i94b8a9c38b85270b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v202, v96, v172, v170, v183);
															v207 = bsl_r(v202, v206, v183);
															(v182, v183, v184, v185) = (v202, v207, v199, v200);
															continue 'l29;
														} else {
															v188 = v199;
															break 'b42;
														}
													} else {
														v188 = v184;
														break 'b42;
													}
												} else {
													v188 = v184;
													break 'b42;
												}
											}
											if v86 {
												v210 = and_r(v188, splat(1));
												v211 = add_r(a9, splat(12u32 as u32));
												v214 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v85, v211), 1);
												v220 = cne_r(v210, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v214.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v221 = bic_r(v85, v220);
												v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
												v180 = v222;
												break 'b30;
											} else {
												v180 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v175 = if4f5b72361f83c92(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
										v176 = v175;
										v177 = bic_r(v85, v176);
										v178 = bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32));
										v180 = v178;
										break 'b30;
									}
								}
								if v86 {
									'b52: {
										v225 = ceq_r(v180, splat(1u32 as u32));
										v228 = and_r(v225, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v229 = and_r(v85, v228);
										v230 = any(&v229);
										if v230 {
											if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v229, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v236 = bsl_r(v85, v180, v84);
									v72 = v236;
									break 'b10;
								} else {
									v72 = v84;
									break 'b10;
								}
							} else {
								v72 = v84;
								break 'b10;
							}
						}
					}
				}
				v113 = add_r(a9, splat(24u32 as u32));
				v116 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v85, v113), 1);
				v117 = i6c780865d17456ef(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
				v118 = lo::<1, 2>(v117);
				v120 = lo::<1, 2>(shr64(v117, (32u64 as u32) % 64));
				v121 = i4fd7397d4231b104(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, v96, v120, v118);
				(v128, v129, v130) = (v85, v121, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v131 = any(&v128);
						if v131 {
							v137 = cne_r(v129, splat(4294967295u32 as u32));
							v138 = and_r(v128, v137);
							v139 = any(&v138);
							if v139 {
								'b39: {
									v142 = i87b0bda667d341ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v138, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9, v129);
									v143 = v142;
									v144 = and_r(v138, v143);
									v145 = any(&v144);
									if v145 {
										'b45: {
											if ((a11 != 0u64)) {
												ife74c4ef975b5ccb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v144, splat64(a7 as u64), a8, splat64(a11 as u64), add_r(a12, v130), splat((1i64 as i32) as u32), v116, v129);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v160 = bsl_r(v144, add_r(v130, splat(1u32 as u32)), v130);
										v151 = v160;
										break 'b39;
									} else {
										v151 = v130;
										break 'b39;
									}
								}
								v152 = bic_r(v138, v83);
								v153 = any(&v152);
								if v153 {
									v162 = i94b8a9c38b85270b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v152, v96, v120, v118, v129);
									v163 = bsl_r(v152, v162, v129);
									(v128, v129, v130) = (v152, v163, v151);
									continue 'l19;
								} else {
									v133 = v151;
									break 'b28;
								}
							} else {
								v133 = v130;
								break 'b28;
							}
						} else {
							v133 = v130;
							break 'b28;
						}
					}
					v134 = bsl_r(v85, v133, v84);
					v72 = v134;
					break 'b10;
				}
			} else {
				v72 = v84;
				break 'b10;
			}
		} else {
			v72 = splat(v49 as u32);
			break 'b10;
		}
	}
	return v72;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id434e2b30fdda12d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v73: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v131: bool;
	let mut v137: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v146: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: u64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v210: R<1>;
	let mut v206: bool;
	let mut v171: R<1>;
	let mut v218: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v246: bool;
	let mut v309: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v228: u64;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v220: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v321: bool;
	let mut v315: bool;
	let mut v238: R<1>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v279: R<2>;
	let mut v282: u64;
	let mut v285: R<2>;
	let mut v286: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v353: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v412: u64;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v293: R<2>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v415: u32;
	let mut v438: bool;
	let mut v375: bool;
	let mut v417: u64;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v425: u32;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: i64;
	let mut v387: u64;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v467: u64;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v394: R<2>;
	let mut v478: R<2>;
	'b5: {
		v11 = k;
		v37 = fla(cx.fp as u64 + 1280, 24);
		zro(at((cx.fp as u64 + 1280), iota(0), 24), &v11, 24);
		{ let i = words1(iota(0)); stj_u64(v11, splat64(a1 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words1(iota(0)); stj_u32(v11, splat(a2 as u32), |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v42 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words1(iota(0)); stj_u32(v11, splat(a3 as u32), |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v44 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words1(iota(0)); stj_u8(v11, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v46 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v37);
		v49 = cne_r(v46, splat(1u32 as u32));
		v50 = and_r(v11, v49);
		v51 = bic_r(v11, v50);
		v52 = any(&v51);
		if v52 {
			'b7: {
				v54 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
				v55 = v54;
				ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, a0);
				v57 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v57)[last(&v51)] as u64));
				if v52 {
					v63 = 0u32;
					'l6: loop {
						v64 = a0.wrapping_add(80u64);
						v66 = v64.wrapping_add(((v63 as u64)));
						v67 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
						(((v66 as u64)) as *mut u8).write_unaligned((words1(v67)[last(&v51)] as u8));
						if v52 {
							v73 = v63.wrapping_add(1u32);
							if v52 {
								if ((v73 < 256u32)) {
									v63 = v73;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v52 {
					v81 = 0u32;
					'l14: loop {
						v82 = a0.wrapping_add(336u64);
						v85 = v82.wrapping_add((((v81 as u64)).wrapping_mul(4u64)));
						v86 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
						v88 = shr64(v86, (1u64 as u32) % 64);
						(((v85 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(eor_r(v88, sub64(R([vdupq_n_u32(0); 2]), and_r(v86, splat64(1u64 as u64)))))))[last(&v51)] as i32));
						if v52 {
							v107 = v81.wrapping_add(1u32);
							if v52 {
								if ((v107 < 256u32)) {
									v81 = v107;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v96 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v51, v37);
			v97 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v99 = ceq_r(v97, R([vdupq_n_u32(0); 1]));
			v100 = and_r(v51, v99);
			v101 = orr_r(v50, v100);
			v102 = bic_r(v51, v101);
			v103 = any(&v102);
			if v103 {
				'b30: {
					v116 = ceq_r(v55, splat(0u32 as u32));
					v117 = and_r(v102, v116);
					v118 = bic_r(v102, v116);
					v119 = any(&v117);
					if v119 {
						v123 = lt64(splat64(64u64 as u64), v96);
						v124 = and_r(v117, v123);
						v125 = orr_r(v101, v124);
						v126 = bic_r(v117, v125);
						v127 = any(&v126);
						if v127 {
							(v135, v136) = (v126, splat(0u32 as u32));
							'l31: loop {
								v137 = any(&v135);
								if v137 {
									v141 = lt64(cat_w(v136, R([vdupq_n_u32(0); 1])), v96);
									v142 = and_r(v135, v141);
									v143 = any(&v142);
									if v143 {
										v146 = a0.wrapping_add(1360u64);
										v149 = add64(splat64(v146 as u64), mul64(cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
										v150 = add64(v149, splat64(0u64 as u64));
										v151 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v142, v37);
										v153 = shr64(v151, (1u64 as u32) % 64);
										{ let i = words1(v136); stj_u64(v142, eor_r(v153, sub64(R([vdupq_n_u32(0); 2]), and_r(v151, splat64(1u64 as u64)))), |j| ((0u64.wrapping_add((v146 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v159 = add64(v149, splat64(8u64 as u64));
										v160 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v142, v37);
										{ let i = words1(v136); stj_u64(v142, v160, |j| ((0u64.wrapping_add((v146 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v163 = a0.wrapping_add(16u64);
										v164 = add_r(v136, splat(1u32 as u32));
										(((v163 as u64)) as *mut u64).write_unaligned((l64(cat_w(v164, R([vdupq_n_u32(0); 1])))[last(&v142)] as u64));
										v167 = bic_r(v142, v125);
										v168 = any(&v167);
										if v168 {
											v171 = bsl_r(v167, v164, v136);
											(v135, v136) = (v167, v171);
											continue 'l31;
										} else {
											v130 = v125;
											break 'b30;
										}
									} else {
										v130 = v125;
										break 'b30;
									}
								} else {
									v130 = v125;
									break 'b30;
								}
							}
						} else {
							v130 = v125;
							break 'b30;
						}
					} else {
						v130 = v101;
						break 'b30;
					}
				}
				'b38: {
					v131 = any(&v118);
					if v131 {
						'b43: {
							v175 = ceq_r(v55, splat(1u32 as u32));
							v176 = and_r(v118, v175);
							v177 = bic_r(v118, v175);
							v178 = any(&v176);
							if v178 {
								'b47: {
									v192 = a0.wrapping_add(24u64);
									v193 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v176, v37);
									v195 = shr64(v193, (1u64 as u32) % 64);
									(((v192 as u64)) as *mut i64).write_unaligned((l64(eor_r(v195, sub64(R([vdupq_n_u32(0); 2]), and_r(v193, splat64(1u64 as u64)))))[last(&v176)] as i64));
									if ((!a4)) {
										(v216, v217) = (v176, splat(0u32 as u32));
										'l46: loop {
											'b57: {
												v218 = any(&v216);
												if v218 {
													v223 = clt_r(v217, splat(4096u32 as u32));
													v224 = and_r(v216, v223);
													v225 = any(&v224);
													if v225 {
														v228 = a0.wrapping_add(2384u64);
														{ let i = words1(v217); stj_u32(v224, splat(0u32 as u32), |j| ((0u64.wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v233 = bic_r(v224, v130);
														v234 = any(&v233);
														if v234 {
															v238 = bsl_r(v233, add_r(v217, splat(1u32 as u32)), v217);
															(v216, v217) = (v233, v238);
															continue 'l46;
														} else {
															break 'b57;
														}
													} else {
														break 'b57;
													}
												} else {
													break 'b57;
												}
											}
											v220 = bic_r(v176, v130);
											v210 = v220;
											break 'b47;
										}
									} else {
										v210 = v176;
										break 'b47;
									}
								}
								v211 = a0.wrapping_add(32u64);
								v212 = a0.wrapping_add(40u64);
								if any(&v210) { (((v212 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v210) { (((v211 as u64)) as *mut u64).write_unaligned(0u64); }
								(v241, v242, v243, v244, v245) = (v210, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v130);
								'l52: loop {
									'b66: {
										v246 = any(&v241);
										if v246 {
											v254 = lt64(v242, v96);
											v255 = and_r(v241, v254);
											v256 = any(&v255);
											if v256 {
												'b80: {
													v259 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v255, v37);
													v261 = bsl_w(v255, add64(v243, v259), v243);
													v262 = lt64(splat64(0u64 as u64), v242);
													v264 = and_r(v262, eq64(v259, splat64(0u64 as u64)));
													v267 = orr_r(v264, ge64(v261, splat64(4096u64 as u64)));
													v268 = and_r(v255, v267);
													v269 = bsl_r(v268, splat(if false { u32::MAX } else { 0 }), v244);
													v270 = orr_r(v245, v268);
													v271 = bic_r(v255, v270);
													v272 = any(&v271);
													if v272 {
														v275 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v271, v37);
														v276 = a0.wrapping_add(2384u64);
														v279 = add64(splat64(v276 as u64), mul64(v261, splat64(4u64 as u64)));
														sta_u32(v279, v271, (lo::<1, 2>(v275)));
														v282 = (((v211 as u64)) as *const u64).read_unaligned();
														(((v211 as u64)) as *mut u64).write_unaligned(v282.wrapping_add(1u64));
														v285 = mul64(v275, v275);
														v286 = (((v212 as u64)) as *const u64).read_unaligned();
														(((v212 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v286 as u64), v285))[last(&v271)] as u64));
														break 'b80;
													} else {
														break 'b80;
													}
												}
												if v272 {
													v293 = bsl_w(v271, add64(v242, splat64(1u64 as u64)), v242);
													(v241, v242, v243, v244, v245) = (v271, v293, v261, v269, v270);
													continue 'l52;
												} else {
													(v248, v249) = (v270, v269);
													break 'b66;
												}
											} else {
												(v248, v249) = (v245, v244);
												break 'b66;
											}
										} else {
											(v248, v249) = (v245, v244);
											break 'b66;
										}
									}
									v250 = bic_r(v210, v248);
									v251 = any(&v250);
									if v251 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v204, v205) = (v249, v248);
										break 'b43;
									} else {
										(v204, v205) = (v249, v248);
										break 'b43;
									}
								}
							} else {
								(v204, v205) = (splat(if false { u32::MAX } else { 0 }), v130);
								break 'b43;
							}
						}
						v206 = any(&v177);
						if v206 {
							'b61: {
								v303 = ceq_r(v55, splat(2u32 as u32));
								v304 = and_r(v177, v303);
								v305 = bic_r(v177, v303);
								v306 = any(&v304);
								if v306 {
									v309 = fla(cx.fp as u64 + 2560, 24);
									cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1280), iota(0), 24), &v304, 24);
									(v317, v318, v319, v320) = (v304, splat64(0u64 as u64), v204, v205);
									'l60: loop {
										'b77: {
											v321 = any(&v317);
											if v321 {
												v329 = lt64(v318, v96);
												v330 = and_r(v317, v329);
												v331 = any(&v330);
												if v331 {
													v334 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v330, v37);
													v335 = v334;
													v336 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v330, v37);
													v338 = v335;
													v339 = ge64s(v338, splat64((0i64 as i64) as u64));
													v344 = ceq_r(and_r(v339, lt64(v338, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
													v345 = and_r(v330, v344);
													v346 = bsl_r(v345, splat(if false { u32::MAX } else { 0 }), v319);
													v347 = orr_r(v320, v345);
													v348 = bic_r(v330, v347);
													v349 = any(&v348);
													if v349 {
														v353 = bsl_w(v348, add64(v318, splat64(1u64 as u64)), v318);
														(v317, v318, v319, v320) = (v348, v353, v346, v347);
														continue 'l60;
													} else {
														(v323, v324) = (v347, v346);
														break 'b77;
													}
												} else {
													(v323, v324) = (v320, v319);
													break 'b77;
												}
											} else {
												(v323, v324) = (v320, v319);
												break 'b77;
											}
										}
										v325 = bic_r(v304, v323);
										v326 = any(&v325);
										if v326 {
											v356 = lt64(splat64(1024u64 as u64), v96);
											v357 = v356;
											v358 = bic_r(v325, v357);
											v359 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v362 = orr_r(v356, ceq_r(v359, R([vdupq_n_u32(0); 1])));
											v363 = and_r(v325, v362);
											v364 = bsl_r(v363, splat(if false { u32::MAX } else { 0 }), v324);
											v365 = orr_r(v323, v363);
											v366 = bic_r(v325, v365);
											v367 = any(&v366);
											if v367 {
												ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0);
												(v373, v374) = (v366, splat64(0u64 as u64));
												'l95: loop {
													v375 = any(&v373);
													if v375 {
														v378 = lt64(v374, v96);
														v379 = and_r(v373, v378);
														v380 = any(&v379);
														if v380 {
															v383 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, v309);
															v384 = v383;
															v385 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, v309);
															v386 = (l64(v384)[first(&v379)] as i64);
															v387 = (l64(v385)[first(&v379)] as u64);
															ief0da7a727b40765(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v379, a0, v386, v387);
															v389 = bic_r(v379, v365);
															v390 = any(&v389);
															if v390 {
																v394 = bsl_w(v389, add64(v374, splat64(1u64 as u64)), v374);
																(v373, v374) = (v389, v394);
																continue 'l95;
															} else {
																(v313, v314) = (v364, v365);
																break 'b61;
															}
														} else {
															(v313, v314) = (v364, v365);
															break 'b61;
														}
													} else {
														(v313, v314) = (v364, v365);
														break 'b61;
													}
												}
											} else {
												(v313, v314) = (v364, v365);
												break 'b61;
											}
										} else {
											(v313, v314) = (v324, v323);
											break 'b61;
										}
									}
								} else {
									(v313, v314) = (v204, v205);
									break 'b61;
								}
							}
							v315 = any(&v305);
							if v315 {
								'b87: {
									v398 = ceq_r(v55, splat(3u32 as u32));
									v399 = and_r(v305, v398);
									v400 = bic_r(v305, v398);
									v401 = any(&v399);
									if v401 {
										'b94: {
											if ((!a4)) {
												v412 = (a0 as u64);
												if v401 {
													v415 = 0u32;
													'l96: loop {
														v417 = ((v412 as u64)).wrapping_add(51536u64);
														(((v417.wrapping_add((((v415 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v401 {
															v425 = v415.wrapping_add(1u32);
															if v401 {
																if ((v425 < 8192u32)) {
																	v415 = v425;
																	continue 'l96;
																} else {
																	(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
																	break 'b94;
																}
															} else {
																(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
																break 'b94;
															}
														} else {
															(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
															break 'b94;
														}
													}
												} else {
													(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
													break 'b94;
												}
											} else {
												(v433, v434, v435, v436, v437) = (v399, splat64(0u64 as u64), splat64(0u64 as u64), v313, v314);
												break 'b94;
											}
										}
										'l94: loop {
											'b105: {
												v438 = any(&v433);
												if v438 {
													v446 = lt64(v434, v96);
													v447 = and_r(v433, v446);
													v448 = any(&v447);
													if v448 {
														'b118: {
															v451 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v447, v37);
															v453 = bsl_w(v447, add64(v435, v451), v435);
															v454 = lt64(splat64(0u64 as u64), v434);
															v456 = and_r(v454, eq64(v451, splat64(0u64 as u64)));
															v459 = orr_r(v456, ge64(v453, splat64(8192u64 as u64)));
															v460 = and_r(v447, v459);
															v461 = bsl_r(v460, splat(if false { u32::MAX } else { 0 }), v436);
															v462 = orr_r(v437, v460);
															v463 = bic_r(v447, v462);
															v464 = any(&v463);
															if v464 {
																v467 = a0.wrapping_add(51536u64);
																v470 = add64(splat64(v467 as u64), mul64(v453, splat64(4u64 as u64)));
																v471 = i75118e1656d7b57d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v463, v37);
																sta_u32(v470, v463, (lo::<1, 2>(v471)));
																break 'b118;
															} else {
																break 'b118;
															}
														}
														if v464 {
															v478 = bsl_w(v463, add64(v434, splat64(1u64 as u64)), v434);
															(v433, v434, v435, v436, v437) = (v463, v478, v453, v461, v462);
															continue 'l94;
														} else {
															(v440, v441) = (v462, v461);
															break 'b105;
														}
													} else {
														(v440, v441) = (v437, v436);
														break 'b105;
													}
												} else {
													(v440, v441) = (v437, v436);
													break 'b105;
												}
											}
											v442 = bic_r(v399, v440);
											v443 = any(&v442);
											if v443 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v407, v408) = (v441, v440);
												break 'b87;
											} else {
												(v407, v408) = (v441, v440);
												break 'b87;
											}
										}
									} else {
										(v407, v408) = (v313, v314);
										break 'b87;
									}
								}
								v409 = bsl_r(v400, splat(if false { u32::MAX } else { 0 }), v407);
								v410 = orr_r(v408, v400);
								(v181, v182) = (v410, v409);
								break 'b38;
							} else {
								(v181, v182) = (v314, v313);
								break 'b38;
							}
						} else {
							(v181, v182) = (v205, v204);
							break 'b38;
						}
					} else {
						(v181, v182) = (v130, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v183 = bic_r(v102, v181);
				v184 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v185 = v184;
				v186 = and_r(v183, v185);
				v187 = ld_u32(((cx.fp as u64 + 1288)) as *const u8, iota(0), 24);
				v190 = bsl_r(v183, and_r(v184, ceq_r(v187, splat(a3 as u32))), v182);
				v61 = v190;
				break 'b5;
			} else {
				v61 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v61 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v61;
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4509e6adb82c5c8(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v23: R<1>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = ic1d2aee8a5db0905(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		}
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i886369fa5442218f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id49f3a9acd2acbb2(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v23: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = if308e6282d16aead(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, splat(0u32 as u32), v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(v19, a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 2u32);
					v34 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 3u32);
					v35 = i2da819d222785389(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v40 = bsl_r(v29, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20) = (v29, v40, v36);
						continue 'l1;
					} else {
						v23 = v36;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `own_alive`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id51bdd7ac8ed395a(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v21: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v21 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = sub_r(a1, splat(v10 as u32));
			v16 = i188aea2998c11a4b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
			v17 = v16;
			v18 = and_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				v23 = i779acf4345e9dbbd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v11, v15);
				v25 = bsl_r(v18, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v23.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v16);
				v21 = v25;
				break 'b3;
			} else {
				v21 = v16;
				break 'b3;
			}
		}
	}
	return v21;
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id526922b86d7a0bd(cx: Cx) {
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
	ia44881d15ddd0864(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id56432194f1dfa11(cx: Cx) {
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
	i7c3ecb278bef4743(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5b5becfbcf64927(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64 + 3584);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v18 as u64) as *mut u8, 480); }
		v20 = (cx.fp as u64 + 3804);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(splat(v21 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v24 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a3));
		v26 = add64(splat64(v15 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = cge_r(v22, splat(v27 as u32));
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 20224, 480);
			cpy(at((cx.fp as u64 + 20224), iota(0), 480), [(v18 as u64); 16], &v30, 480);
			v35 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, splat64(a0 as u64), v33, v22);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = v18.wrapping_add(232u64);
			v50 = (((v20 as u64)) as *const u32).read_unaligned();
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(splat(v50 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = v18.wrapping_add(56u64);
			v53 = cat_w(v22, R([vdupq_n_u32(0); 1]));
			v55 = add64(splat64(v52 as u64), mul64(v53, splat64(32u64 as u64)));
			v56 = v18.wrapping_add(16u64);
			v59 = ld_u32((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v46, v22), 4);
			v60 = i5508556756f4c683(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, splat64(v49 as u64), v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	{ let i = words1(v24); stj_u64(v1, v64, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `clif_f16_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5e4423cb0ac3a96(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
			v24 = i52d7b1e90ab7c7da(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i5e37041e2e436006(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5f25d3a6993eda4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla(cx.fp as u64 + 6400, 80);
								v34 = fla(cx.fp as u64 + 8960, 80);
								v35 = (l64(a0)[first(&v29)] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v19);
									v43 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v29, 80);
									break 'b12;
								} else {
									ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v19);
									v47 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v29, 80);
									break 'b12;
								}
							}
							cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v29, 80);
							v51 = fla(cx.fp as u64 + 6444, 80);
							v52 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
							v54 = cge_r(a2, v52);
							v55 = and_r(v29, v54);
							v56 = fla(cx.fp as u64 + 6448, 80);
							v57 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
							v59 = clt_r(a2, v57);
							v60 = bic_r(v55, v59);
							v62 = bsl_r(v55, bsl_r(v60, splat(4294967295u32 as u32), v19), v20);
							v63 = orr_r(v21, v55);
							v64 = bic_r(v29, v63);
							v65 = fla(cx.fp as u64 + 6452, 80);
							v66 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
							v67 = bsl_r(v64, v66, v19);
							(v18, v19, v20, v21) = (v64, v67, v62, v63);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = ica378a7e573db063(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id61df0e7045206cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25600, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28928, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
	v69 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
	v73 = cne_r(v71, splat(0u32 as u32));
	v74 = bic_r(v3, v73);
	v75 = fla(cx.fp as u64 + 25676, 104);
	v76 = ld_u32(((cx.fp as u64 + 25676)) as *const u8, iota(0), 104);
	v77 = mul_r(splat(2u32 as u32), v76);
	v78 = fla(cx.fp as u64 + 25692, 104);
	v79 = ld_u32(((cx.fp as u64 + 25692)) as *const u8, iota(0), 104);
	return bsl_r(v74, mul_r(v77, v79), splat(0u32 as u32));
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id620c40a995838e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v58, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v58, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v58, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v58, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v140 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v112, 176);
								v143 = (((v139.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v144 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v112, v140, splat(v143 as u32));
								v146 = lda_u32(add64(v144, splat64(452u64 as u64)), v112);
								v149 = v146;
								break 'b25;
							} else {
								v149 = splat(v43 as u32);
								break 'b25;
							}
						}
						v151 = (words1(bsl_r(v134, splat(0u32 as u32), v149))[first(&v58)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v89, a3, v151);
						if v59 {
							v154 = v82.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									v82 = v154;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6357293508f3879(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v74: R<1>;
	let mut v149: R<1>;
	let mut v191: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v151: u32;
	let mut v156: u64;
	let mut v157: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v94: R<1>;
	let mut v152: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v100: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v170: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v106: bool;
	let mut v102: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v220: R<2>;
	let mut v224: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v226: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v234: bool;
	let mut v301: bool;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: u64;
	let mut v112: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v228: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v134: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v251: R<1>;
	let mut v318: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v257: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v368: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v324: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v263: bool;
	let mut v259: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v370: u32;
	let mut v375: R<1>;
	let mut v377: u64;
	let mut v378: R<1>;
	let mut v330: bool;
	let mut v326: R<1>;
	let mut v362: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: u64;
	let mut v269: R<1>;
	let mut v391: u32;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: u64;
	let mut v336: R<1>;
	let mut v291: R<1>;
	let mut v358: R<1>;
	'b5: {
		v2 = k;
		v18 = a2.wrapping_add(600u64);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v20 = mul_r(splat(4u32 as u32), a3);
		v21 = cat_w(v20, R([vdupq_n_u32(0); 1]));
		v25 = ld_u32((0u64.wrapping_add((v19 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v20), 1);
		v27 = ceq_r(v25, splat((0i64 as i32) as u32));
		v28 = and_r(v2, v27);
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = (((v18 as u64)) as *const u64).read_unaligned();
				v36 = ld_u32((0u64.wrapping_add((v32 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v29, v20), 1);
				v38 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v40 {
									v60 = fla(cx.fp as u64 + 7680, 368);
									v61 = fla(cx.fp as u64 + 19456, 368);
									i98b8fe07e5dc420b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, a0, a1, a2, a3, a5);
									v63 = fla(cx.fp as u64 + 62976, 368);
									cpy(at((cx.fp as u64 + 19456), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v39, 368);
									cpy(at((cx.fp as u64 + 7680), iota(0), 368), at((cx.fp as u64 + 19456), iota(0), 368), &v39, 368);
									v66 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, v60);
									(v69, v70, v71) = (v39, v66, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v72 = any(&v69);
											if v72 {
												v80 = cne_r(v70, splat(4294967295u32 as u32));
												v81 = and_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b45: {
														v85 = i49ec15b3449018a5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v81, splat64(a0 as u64), a1, v70, splat64(a2 as u64), a3, a5);
														v86 = v85;
														v87 = and_r(v81, v86);
														v88 = any(&v87);
														if v88 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v104, v105) = (v87, splat(0u32 as u32));
																	'l52: loop {
																		'b68: {
																			v106 = any(&v104);
																			if v106 {
																				v121 = clt_r(v105, splat(a4 as u32));
																				v122 = and_r(v104, v121);
																				v123 = any(&v122);
																				if v123 {
																					v126 = add_r(a7, v71);
																					v127 = iea8bbded8b11894f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v122, a0, a1, v70, v105);
																					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v122, splat64(a6 as u64), v126, v105, v127);
																					v129 = bic_r(v122, v28);
																					v130 = any(&v129);
																					if v130 {
																						v134 = bsl_r(v129, add_r(v105, splat(1u32 as u32)), v105);
																						(v104, v105) = (v129, v134);
																						continue 'l52;
																					} else {
																						break 'b68;
																					}
																				} else {
																					break 'b68;
																				}
																			} else {
																				break 'b68;
																			}
																		}
																		v108 = bic_r(v87, v28);
																		v109 = add_r(a7, v71);
																		v111 = (((base_on(&v108, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v112 = mul_r(splat(4u32 as u32), v109);
																		{ let i = words1(v112); stj_u32(v108, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v111 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v108, splat64(a6 as u64), v109, splat((-1i64 as i32) as u32));
																		v100 = v108;
																		break 'b53;
																	}
																} else {
																	v100 = v87;
																	break 'b53;
																}
															}
															v102 = bsl_r(v100, add_r(v71, splat(1u32 as u32)), v71);
															v94 = v102;
															break 'b45;
														} else {
															v94 = v71;
															break 'b45;
														}
													}
													v95 = bic_r(v81, v28);
													v96 = any(&v95);
													if v96 {
														v137 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v95, v60);
														v138 = bsl_r(v95, v137, v70);
														(v69, v70, v71) = (v95, v138, v94);
														continue 'l18;
													} else {
														v74 = v94;
														break 'b31;
													}
												} else {
													v74 = v71;
													break 'b31;
												}
											} else {
												v74 = v71;
												break 'b31;
											}
										}
										v75 = bic_r(v39, v28);
										v76 = bsl_r(v75, v74, splat(0u32 as u32));
										v77 = orr_r(v28, v75);
										(v48, v49) = (v77, v76);
										break 'b8;
									}
								} else {
									(v48, v49) = (v28, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v53 = orr_r(v28, v39);
					(v48, v49) = (v53, splat(0u32 as u32));
					break 'b8;
				} else {
					(v48, v49) = (v28, splat(0u32 as u32));
					break 'b8;
				}
			}
			v50 = bic_r(v29, v48);
			v51 = any(&v50);
			if v51 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v51 {
									if ((0u32 < a4)) {
										v151 = 0u32;
										'l39: loop {
											v152 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, splat64(a2 as u64), a3, splat(v151 as u32));
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, splat64(a6 as u64), a7, splat(v151 as u32), v152);
											if v51 {
												v170 = v151.wrapping_add(1u32);
												if v51 {
													if ((v170 < a4)) {
														v151 = v170;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v156 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v157 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v157); stj_u32(v50, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v156 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i4cc0a6e3b15330f4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v50, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v149 = bsl_r(v50, splat(1u32 as u32), v49);
					v43 = v149;
					break 'b5;
				} else {
					if v51 {
						v178 = fla(cx.fp as u64 + 7424, 368);
						v179 = fla(cx.fp as u64 + 19200, 368);
						i98b8fe07e5dc420b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a0, a1, a2, a3, a5);
						v181 = fla(cx.fp as u64 + 62976, 368);
						cpy(at((cx.fp as u64 + 19200), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v50, 368);
						cpy(at((cx.fp as u64 + 7424), iota(0), 368), at((cx.fp as u64 + 19200), iota(0), 368), &v50, 368);
						v184 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, v178);
						(v187, v188, v189, v190) = (v50, v184, v49, v48);
						'l28: loop {
							'b42: {
								v191 = any(&v187);
								if v191 {
									v199 = cne_r(v188, splat(4294967295u32 as u32));
									v200 = and_r(v187, v199);
									v201 = any(&v200);
									if v201 {
										v204 = i49ec15b3449018a5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, splat64(a0 as u64), a1, v188, splat64(a2 as u64), a3, a4);
										v205 = v204;
										v206 = and_r(v200, v205);
										v207 = bsl_r(v206, splat(0u32 as u32), v189);
										v208 = orr_r(v190, v206);
										v209 = bic_r(v200, v208);
										v210 = any(&v209);
										if v210 {
											v213 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v209, v178);
											v214 = bsl_r(v209, v213, v188);
											(v187, v188, v189, v190) = (v209, v214, v207, v208);
											continue 'l28;
										} else {
											(v193, v194) = (v208, v207);
											break 'b42;
										}
									} else {
										(v193, v194) = (v190, v189);
										break 'b42;
									}
								} else {
									(v193, v194) = (v190, v189);
									break 'b42;
								}
							}
							v195 = bic_r(v50, v193);
							v196 = any(&v195);
							if v196 {
								'b77: {
									if ((a5 > 0u32)) {
										v220 = fla(cx.fp as u64 + 31232, 368);
										i98b8fe07e5dc420b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, a0, a1, a2, a3, a5);
										cpy(at((cx.fp as u64 + 31232), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v195, 368);
										cpy(at((cx.fp as u64 + 7424), iota(0), 368), at((cx.fp as u64 + 31232), iota(0), 368), &v195, 368);
										v224 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, v178);
										(v231, v232, v233) = (v195, v224, splat(0u32 as u32));
										'l64: loop {
											v234 = any(&v231);
											if v234 {
												v237 = cne_r(v232, splat(4294967295u32 as u32));
												v238 = and_r(v231, v237);
												v239 = any(&v238);
												if v239 {
													'b88: {
														v242 = i49ec15b3449018a5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v238, splat64(a0 as u64), a1, v232, splat64(a2 as u64), a3, a5);
														v243 = v242;
														v244 = and_r(v238, v243);
														v245 = any(&v244);
														if v245 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v261, v262) = (v244, splat(0u32 as u32));
																	'l95: loop {
																		'b113: {
																			v263 = any(&v261);
																			if v263 {
																				v278 = clt_r(v262, splat(a4 as u32));
																				v279 = and_r(v261, v278);
																				v280 = any(&v279);
																				if v280 {
																					v283 = add_r(a7, v233);
																					v284 = iea8bbded8b11894f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v279, a0, a1, v232, v262);
																					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v279, splat64(a6 as u64), v283, v262, v284);
																					v286 = bic_r(v279, v193);
																					v287 = any(&v286);
																					if v287 {
																						v291 = bsl_r(v286, add_r(v262, splat(1u32 as u32)), v262);
																						(v261, v262) = (v286, v291);
																						continue 'l95;
																					} else {
																						break 'b113;
																					}
																				} else {
																					break 'b113;
																				}
																			} else {
																				break 'b113;
																			}
																		}
																		v265 = bic_r(v244, v193);
																		v266 = add_r(a7, v233);
																		v268 = (((base_on(&v265, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v269 = mul_r(splat(4u32 as u32), v266);
																		{ let i = words1(v269); stj_u32(v265, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v268 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v265, splat64(a6 as u64), v266, splat((-1i64 as i32) as u32));
																		v257 = v265;
																		break 'b96;
																	}
																} else {
																	v257 = v244;
																	break 'b96;
																}
															}
															v259 = bsl_r(v257, add_r(v233, splat(1u32 as u32)), v233);
															v251 = v259;
															break 'b88;
														} else {
															v251 = v233;
															break 'b88;
														}
													}
													v252 = bic_r(v238, v193);
													v253 = any(&v252);
													if v253 {
														v294 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v252, v178);
														v295 = bsl_r(v252, v294, v232);
														(v231, v232, v233) = (v252, v295, v251);
														continue 'l64;
													} else {
														v228 = v251;
														break 'b77;
													}
												} else {
													v228 = v233;
													break 'b77;
												}
											} else {
												v228 = v233;
												break 'b77;
											}
										}
									} else {
										v226 = if0ebe25f14681361(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, a0, a1);
										(v298, v299, v300) = (v195, splat(0u32 as u32), splat(0u32 as u32));
										'l65: loop {
											v301 = any(&v298);
											if v301 {
												v304 = clt_r(v299, v226);
												v305 = and_r(v298, v304);
												v306 = any(&v305);
												if v306 {
													'b94: {
														v309 = ib5b33d5351b3ce2b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v305, a0, a1, v299);
														v310 = v309;
														v311 = and_r(v305, v310);
														v312 = any(&v311);
														if v312 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v328, v329) = (v311, splat(0u32 as u32));
																	'l102: loop {
																		'b118: {
																			v330 = any(&v328);
																			if v330 {
																				v345 = clt_r(v329, splat(a4 as u32));
																				v346 = and_r(v328, v345);
																				v347 = any(&v346);
																				if v347 {
																					v350 = add_r(a7, v300);
																					v351 = iea8bbded8b11894f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v346, a0, a1, v299, v329);
																					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v346, splat64(a6 as u64), v350, v329, v351);
																					v353 = bic_r(v346, v193);
																					v354 = any(&v353);
																					if v354 {
																						v358 = bsl_r(v353, add_r(v329, splat(1u32 as u32)), v329);
																						(v328, v329) = (v353, v358);
																						continue 'l102;
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			} else {
																				break 'b118;
																			}
																		}
																		v332 = bic_r(v311, v193);
																		v333 = add_r(a7, v300);
																		v335 = (((base_on(&v332, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v336 = mul_r(splat(4u32 as u32), v333);
																		{ let i = words1(v336); stj_u32(v332, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v335 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v332, splat64(a6 as u64), v333, splat((-1i64 as i32) as u32));
																		v324 = v332;
																		break 'b103;
																	}
																} else {
																	v324 = v311;
																	break 'b103;
																}
															}
															v326 = bsl_r(v324, add_r(v300, splat(1u32 as u32)), v300);
															v318 = v326;
															break 'b94;
														} else {
															v318 = v300;
															break 'b94;
														}
													}
													v319 = bic_r(v305, v193);
													v320 = any(&v319);
													if v320 {
														v362 = bsl_r(v319, add_r(v299, splat(1u32 as u32)), v299);
														(v298, v299, v300) = (v319, v362, v318);
														continue 'l65;
													} else {
														v228 = v318;
														break 'b77;
													}
												} else {
													v228 = v300;
													break 'b77;
												}
											} else {
												v228 = v300;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v196 {
												if ((0u32 < a4)) {
													v370 = 0u32;
													'l108: loop {
														v371 = add_r(a7, v228);
														v372 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, splat64(a2 as u64), a3, splat(v370 as u32));
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, splat64(a6 as u64), v371, splat(v370 as u32), v372);
														if v196 {
															v391 = v370.wrapping_add(1u32);
															if v196 {
																if ((v391 < a4)) {
																	v370 = v391;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v375 = add_r(a7, v228);
										v377 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v378 = mul_r(splat(4u32 as u32), v375);
										{ let i = words1(v378); stj_u32(v195, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v377 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i4cc0a6e3b15330f4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v195, a6, v375, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v368 = bsl_r(v195, add_r(v228, splat(1u32 as u32)), v194);
								v43 = v368;
								break 'b5;
							} else {
								v43 = v194;
								break 'b5;
							}
						}
					} else {
						v43 = v49;
						break 'b5;
					}
				}
			} else {
				v43 = v49;
				break 'b5;
			}
		} else {
			v43 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v43;
}

