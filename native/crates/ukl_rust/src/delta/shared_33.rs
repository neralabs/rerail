//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `rel_claim_rows`, called.
pub(super) unsafe fn i6428164e393e5891(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v25: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v142: R<2>;
	let mut v169: R<2>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v25 = false;
	v26 = add_r(a3, splat(40u32 as u32));
	v27 = add_r(v26, splat(8u32 as u32));
	v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v27), 1);
	v31 = add_r(v26, splat(20u32 as u32));
	v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v31), 1);
	v35 = add_r(v26, splat(24u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v41 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
	v45 = lo::<2, 4>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = add_r(v26, splat(12u32 as u32));
	v48 = add64(splat64(a0 as u64), cat_w(v46, R([vdupq_n_u32(0); 2])));
	v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v46), 1);
	(v51, v52, v53, v54) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))));
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v62, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v66 = cat_w(v30, R([vdupq_n_u32(0); 2]));
				v67 = shlv64(v65, and_r(lo::<2, 4>(v66), splat(63)));
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 2]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<2, 4>(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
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
										v119 = i6f6e77cf99b2c312(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 2])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words2(v46); stj_u32(v99, v145, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v147 = add_r(v26, splat(4u32 as u32));
								v149 = add64(splat64(a0 as u64), cat_w(v147, R([vdupq_n_u32(0); 2])));
								v150 = R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-2))));
								v154 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v150, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v66), splat(63)));
								v156 = cat_w(and_r(v145, splat(3)), R([vdupq_n_u32(0); 2]));
								{ let i = words2(v147); stj_u32(v99, (lo::<2, 4>(add64(v154, mul64(v156, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v150), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				v174 = add64(splat64(a0 as u64), cat_w(v172, R([vdupq_n_u32(0); 2])));
				v175 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v172), 1);
				{ let i = words2(v172); stj_u32(v59, add_r(v175, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `merge_digests_items`'s chunk of every lane.
pub(super) unsafe fn i64eba24beebecd98(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i4451b93e5b63608d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_get`, called.
pub(super) unsafe fn i65098c2bc2c09166(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v25: R<4>;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: i64;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v43: R<4>;
	'b3: {
		v5 = k;
		v10 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i747b321af022542f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i747b321af022542f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `wv_value`, called.
pub(super) unsafe fn i6516585efe337980(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v65: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	'b5: {
		v1 = k;
		v17 = (l64(a0)[first(&v1) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = (l64(a1)[first(&v1) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a3)[first(&v1) & 7] as u64);
		v28 = eq64(a3, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = and_r(a5, splat(255u32 as u32));
			v35 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v37 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v39 = ceq_r(v35, splat(255u32 as u32));
			v40 = and_r(v1, v39);
			v41 = bic_r(v1, v40);
			v42 = any(&v41);
			if v42 {
				'b8: {
					v49 = ceq_r(v35, splat(253u32 as u32));
					v50 = and_r(v41, v49);
					v51 = any(&v50);
					if v51 {
						v55 = lda_u64(add64(a1, splat64(32u64 as u64)), v50);
						v56 = add_r(splat(4u32 as u32), v33);
						v58 = lda_u32(add64(a3, splat64(324u64 as u64)), v50);
						v65 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a4), v56))), R([vdupq_n_u32(0); 2]))), v50);
						v70 = lda_u64(add64(v55, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v65)), R([vdupq_n_u32(0); 2]))), v50);
						v72 = bsl_w(v50, v70, a2);
						v73 = orr_r(v40, v50);
						(v76, v77) = (v73, v72);
						break 'b8;
					} else {
						(v76, v77) = (v40, a2);
						break 'b8;
					}
				}
				v78 = bic_r(v41, v76);
				v79 = any(&v78);
				if v79 {
					'b13: {
						v81 = ceq_r(v35, splat(6u32 as u32));
						v84 = orr_r(v81, ceq_r(v33, splat(255u32 as u32)));
						v85 = bic_r(v78, v84);
						v86 = any(&v85);
						if v86 {
							v89 = add_r(splat(4u32 as u32), v33);
							v91 = lda_u32(add64(a3, splat64(324u64 as u64)), v85);
							v98 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v91, a4), v89))), R([vdupq_n_u32(0); 2]))), v85);
							v99 = bsl_r(v85, v98, splat(0u32 as u32));
							v102 = v99;
							break 'b13;
						} else {
							v102 = splat(0u32 as u32);
							break 'b13;
						}
					}
					v103 = i6b976c3d2817095a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v78, a0, a1, a2, v35, v102, v37);
					v104 = bsl_w(v78, v103, v77);
					v46 = v104;
					break 'b5;
				} else {
					v46 = v77;
					break 'b5;
				}
			} else {
				v46 = a2;
				break 'b5;
			}
		} else {
			v44 = i829e7c410f66dfb2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v17, v21, a2, v26, a4, a5);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `delta_start`, called.
pub(super) unsafe fn i6520cbf02770c0e5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = ifbd28d874d0349d0(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
pub(super) unsafe fn i6522191e3680babb(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ic4f0efb4b4fc2b15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_rowsout_items_n`, called.
pub(super) unsafe fn i6541b2481b612c8b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v79: R<2>;
	let mut v83: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v99: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b4: {
		v2 = k;
		v14 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v15 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v17 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v20 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v22);
		v24 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v25 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v26 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v23, v25);
		v28 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v31);
		v33 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v35 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v37 = lda_u32(add64(v35, splat64(8u64 as u64)), v2);
		v39 = cne_r(v37, splat(0u32 as u32));
		v40 = bic_r(v2, v39);
		v41 = any(&v40);
		if v41 {
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v44 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v46 = lda_u32(add64(v44, splat64(0u64 as u64)), v40);
			v47 = fla((cx.fp as u64).wrapping_add(25600), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v14);
			v49 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v40, 216);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v52 = fla((cx.fp as u64).wrapping_add(32512), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v14);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v40, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v57 = add_r(v51, v56);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v59 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v61 = lda_u32(add64(v59, splat64(4u64 as u64)), v40);
			v62 = mul_r(v57, v61);
			v64 = cgt_r(v46, v62);
			v65 = bic_r(v40, v64);
			v66 = bsl_r(v65, v62, v46);
			v67 = fla((cx.fp as u64).wrapping_add(7608), 216);
			v68 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 216);
			v69 = iaeb14eca4664f5aa(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v40, v68);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v40, 64);
			v71 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v40);
			v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v73, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v81, v82) = (v40, splat(1u32 as u32));
			'l3: loop {
				'b9: {
					v83 = any(&v81);
					if v83 {
						v93 = clt_r(v82, v76);
						v94 = and_r(v81, v93);
						v95 = any(&v94);
						if v95 {
							v99 = bsl_r(v94, mul_r(v82, splat(2u32 as u32)), v82);
							(v81, v82) = (v94, v99);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v85 = mul_r(v69, v82);
				v87 = cgt_r(v66, v85);
				v88 = bic_r(v40, v87);
				v90 = bsl_r(v40, bsl_r(v88, v85, v66), splat(0u32 as u32));
				v79 = v90;
				break 'b4;
			}
		} else {
			v79 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v79;
}

/// `wv_val`, called.
pub(super) unsafe fn i655cb78470945415(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a5), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a5, splat(4u32 as u32));
			v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = i829e7c410f66dfb2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a5, splat(8u32 as u32));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 2]));
			v37 = add_r(a5, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `house_clear_inner`, called.
pub(super) unsafe fn i656d007e82081f0e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_enc`'s chunk of every lane.
pub(super) unsafe fn i65a608944844a8b3(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i4c00cc01e4591204(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_map_scan_items`'s chunk of every lane.
pub(super) unsafe fn i65f6107c23905184(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i6a85dbf1d3e178cc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_of`, called.
pub(super) unsafe fn i660da39cf2224023(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v75: u64;
	let mut v77: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v133: u64;
	let mut v134: bool;
	let mut v137: bool;
	let mut v91: u32;
	let mut v94: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v111: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v162: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v175: u64;
	v21 = k;
	v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = (cx.fp as u64).wrapping_add(6216);
	v31 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	(((v30 as u64)) as *mut u64).write_unaligned(v31);
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b7: {
			v37 = (cx.fp as u64).wrapping_add(6208);
			(((v37 as u64)) as *mut u8).write_unaligned((true as u8));
			v39 = (cx.fp as u64).wrapping_add(6144);
			(((v39 as u64)) as *mut u64).write_unaligned(v29);
			v41 = (cx.fp as u64).wrapping_add(6152);
			(((v41 as u64)) as *mut u64).write_unaligned(v29);
			v43 = (cx.fp as u64).wrapping_add(6160);
			(((v43 as u64)) as *mut u64).write_unaligned(v29);
			v45 = (cx.fp as u64).wrapping_add(6196);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v84 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 > 0u32);
				v88 = v85;
				break 'b7;
			} else {
				v88 = v48;
				break 'b7;
			}
		}
		'b13: {
			if v88 {
				v91 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v94 = v91;
				break 'b13;
			} else {
				v94 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			(((v45 as u64)) as *mut u32).write_unaligned(v94);
			v96 = (cx.fp as u64).wrapping_add(6188);
			v97 = (((v45 as u64)) as *const u32).read_unaligned();
			v98 = id346ce58fba75d72(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v97);
			v99 = (words2(v98)[first(&v21) & 7] as u32);
			(((v96 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (cx.fp as u64).wrapping_add(6192);
			v102 = (((v96 as u64)) as *const u32).read_unaligned();
			v104 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v104 < v106)) {
				v111 = v104;
				break 'b19;
			} else {
				v111 = v106;
				break 'b19;
			}
		}
		(((v101 as u64)) as *mut u32).write_unaligned(v102.wrapping_add(v111));
		v114 = (cx.fp as u64).wrapping_add(6200);
		v115 = v29.wrapping_add(344u64);
		v116 = (((v115 as u64)) as *const u32).read_unaligned();
		(((v114 as u64)) as *mut u32).write_unaligned(v116);
		v118 = (cx.fp as u64).wrapping_add(6204);
		v120 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		(((v118 as u64)) as *mut u32).write_unaligned(v120);
		v122 = (cx.fp as u64).wrapping_add(6168);
		(((v122 as u64)) as *mut u64).write_unaligned(v115.wrapping_add(48u64));
		v125 = (cx.fp as u64).wrapping_add(6176);
		(((v125 as u64)) as *mut u64).write_unaligned(0u64);
		v127 = (cx.fp as u64).wrapping_add(6184);
		(((v127 as u64)) as *mut u32).write_unaligned(0u32);
		v129 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v39 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
		return ;
	} else {
		'b8: {
			v50 = (cx.fp as u64).wrapping_add(6208);
			(((v50 as u64)) as *mut u8).write_unaligned((false as u8));
			v52 = (cx.fp as u64).wrapping_add(6144);
			v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			(((v52 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v54 as u64))));
			v58 = (cx.fp as u64).wrapping_add(6152);
			v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			(((v58 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v60 as u64))));
			v64 = (cx.fp as u64).wrapping_add(6160);
			v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			(((v64 as u64)) as *mut u64).write_unaligned(v29.wrapping_add(((v66 as u64))));
			v70 = (cx.fp as u64).wrapping_add(6188);
			v71 = (((v52 as u64)) as *const u64).read_unaligned();
			v73 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			(((v70 as u64)) as *mut u32).write_unaligned(v73);
			v75 = (cx.fp as u64).wrapping_add(6184);
			v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			(((v75 as u64)) as *mut u32).write_unaligned(v77);
			v79 = (cx.fp as u64).wrapping_add(6176);
			v80 = (((v75 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v133 = (((v29.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 != 0u64);
				v137 = v134;
				break 'b8;
			} else {
				v137 = v81;
				break 'b8;
			}
		}
		'b14: {
			if v137 {
				v140 = (((v29.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v142 = v29.wrapping_add(((v140 as u64)));
				v145 = v142;
				break 'b14;
			} else {
				v145 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			(((v79 as u64)) as *mut u64).write_unaligned(v145);
			v147 = (cx.fp as u64).wrapping_add(6192);
			v148 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, v29);
			(((v147 as u64)) as *mut u32).write_unaligned(v148);
			v150 = (cx.fp as u64).wrapping_add(6196);
			v151 = (((v52 as u64)) as *const u64).read_unaligned();
			v153 = (((v151.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v153 & 64u32)) != 0u32)) {
				v157 = (((v52 as u64)) as *const u64).read_unaligned();
				v159 = (((v157.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v162 = v159;
				break 'b20;
			} else {
				v162 = 4294967295u32;
				break 'b20;
			}
		}
		(((v150 as u64)) as *mut u32).write_unaligned(v162);
		v164 = (cx.fp as u64).wrapping_add(6200);
		v165 = v29.wrapping_add(432u64);
		v166 = (((v165 as u64)) as *const u32).read_unaligned();
		(((v164 as u64)) as *mut u32).write_unaligned(v166);
		v168 = (cx.fp as u64).wrapping_add(6204);
		v170 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		(((v168 as u64)) as *mut u32).write_unaligned(v170);
		v172 = (cx.fp as u64).wrapping_add(6168);
		(((v172 as u64)) as *mut u64).write_unaligned(v165.wrapping_add(48u64));
		v175 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v52 as u64) as *const u8, (v175 as u64) as *mut u8, 80);
		return ;
	}
}

/// `wave_gate_pick_inner`, called.
pub(super) unsafe fn i6624f854cba3f6c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v112: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v139: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			v112 = (cx.fp as u64).wrapping_add(19968);
			v114 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v100, v53, v114);
			v117 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v118 = (((v70 as u64)) as *const u32).read_unaligned();
			v119 = (cx.fp as u64).wrapping_add(21760);
			i14c1448e0c9a08b0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v100, v67, v115, 0u64, 2u32, v117, v118, 0u64);
			v121 = (cx.fp as u64).wrapping_add(28160);
			core::ptr::copy((v121 as u64) as *const u8, (v119 as u64) as *mut u8, 56);
			core::ptr::copy((v119 as u64) as *const u8, (v112 as u64) as *mut u8, 56);
			v124 = i128aced640a536d5(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v100, v112, v81);
			v126 = ceq_r(v124, R([vdupq_n_u32(0); 2]));
			v127 = and_r(v100, v126);
			v128 = orr_r(v99, v127);
			v129 = bic_r(v100, v128);
			v130 = any(&v129);
			if v130 {
				v134 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v53, v134);
				v137 = { let b = bits(&v129); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v135.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v137));
				{ let i = words2(v139); stj_u32(v129, v81, |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_seed_seed_items_inner`, called.
pub(super) unsafe fn i662642198431b34c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v149: u32;
	let mut v150: R<4>;
	let mut v152: u32;
	let mut v153: R<4>;
	let mut v155: u32;
	let mut v156: R<4>;
	let mut v158: u32;
	let mut v159: R<4>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v61, v114);
							if v116 {
								v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
								v149 = (((v142.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v150 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v149 as u32));
								v152 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v153 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v152 as u32));
								v155 = (((v142.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v156 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v155 as u32));
								v158 = (((v142.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v159 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v158 as u32));
								v161 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v162 = (l64(v150)[first(&v115) & 7] as u64);
								v163 = (l64(v153)[first(&v115) & 7] as u64);
								v164 = (l64(v156)[first(&v115) & 7] as u64);
								v165 = (l64(v159)[first(&v115) & 7] as u64);
								v166 = i818a5fe43ef51384(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v162, v163, v164, v165, v161);
								v169 = v166;
								break 'b25;
							} else {
								v169 = v44;
								break 'b25;
							}
						}
						v171 = (words2(bsl_r(v137, splat(0u32 as u32), splat(v169 as u32)))[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v171);
						if v62 {
							v174 = v85.wrapping_add(1u32);
							if v62 {
								if ((v174 < v47)) {
									v85 = v174;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i662c011f0d0ef078(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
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
					v41 = i867415c078e8ee2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i73e9e718e551d574(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i089cb100b364259b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `runs_set`, called.
pub(super) unsafe fn i6631ff387c6dd902(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<4>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 7] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
			sta_u32(v48, v29, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `sk_end_few`, called.
pub(super) unsafe fn i6642b47018ab5461(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v8: R<2>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<2>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<2>;
	let mut v212: i64;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v215: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v217: u64;
	let mut v167: u32;
	let mut v226: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u64;
	let mut v240: i64;
	let mut v242: i64;
	let mut v260: u32;
	let mut v252: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u8;
	let mut v268: u64;
	let mut v276: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<2, 4>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words2(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i9a29af91e538d2d5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i309b47aa37c9c40e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = ic2a7e8c5c2733d47(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				v212 = (a0 as i64);
				if v184 {
					v215 = 0u32;
					'l56: loop {
						v217 = ((v212 as u64)).wrapping_add(51536u64);
						(((v217.wrapping_add((((v215 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v226 = v215.wrapping_add(1u32);
							if v184 {
								if ((v226 < 8192u32)) {
									v215 = v226;
									continue 'l56;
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
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v234 = 0u32;
						'l79: loop {
							v235 = a0.wrapping_add(1360u64);
							v238 = v235.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
							v240 = (((v238.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v242 = (((v238.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							ifc8785e48fa36c0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v177, a0, v240, ((v242 as u64)));
							if v184 {
								v252 = v234.wrapping_add(1u32);
								if v184 {
									if ((v252 < v32)) {
										v234 = v252;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v177, a0, a1, a2);
				if v184 {
					v260 = 0u32;
					'l84: loop {
						v261 = (v212 as u64);
						v262 = v261.wrapping_add(80u64);
						v264 = v262.wrapping_add(((v260 as u64)));
						v265 = i041c17b529e77a40(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v177, v261, v260);
						(((v264 as u64)) as *mut u8).write_unaligned(v265);
						if v184 {
							v276 = v260.wrapping_add(1u32);
							if v184 {
								if ((v276 < 256u32)) {
									v260 = v276;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v268 = (v212 as u64);
			(((v268.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v268.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_compare`, called.
pub(super) unsafe fn i666126ce3a9f4857(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `probe_open`, called.
pub(super) unsafe fn i66680b6951670dfb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v13: R<2>;
	let mut v33: u64;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v143: R<4>;
	let mut v146: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<4>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v282: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v284: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v322: R<4>;
	let mut v324: R<4>;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v335: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v342: u64;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v350: R<4>;
	let mut v354: R<4>;
	let mut v375: R<4>;
	let mut v377: R<4>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<4>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v387: R<2>;
	let mut v560: bool;
	let mut v359: R<4>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v368: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v394: bool;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v542: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v402: u32;
	let mut v403: R<4>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v435: R<2>;
	let mut v452: R<4>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v459: R<4>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v479: R<2>;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v538: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<4>;
	let mut v498: bool;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v500: R<4>;
	let mut v523: R<4>;
	let mut v524: u32;
	let mut v525: R<4>;
	let mut v527: R<4>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v501: R<4>;
	let mut v502: u32;
	let mut v503: R<4>;
	let mut v510: R<2>;
	let mut v514: R<2>;
	let mut v534: R<2>;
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
				i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v56 = fla((cx.fp as u64).wrapping_add(17408), 80);
				cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
				break 'b5;
			} else {
				ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v44, a1);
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
				v103 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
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
							v128 = clt_r(and_r((lo::<2, 4>(shr64(v123, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
							v129 = and_r(v114, v128);
							v130 = bic_r(v114, v128);
							v131 = any(&v129);
							if v131 {
								v134 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
								v135 = lda_u64(v122, v129);
								v143 = lda_u64(add64(v134, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v135, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v129);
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
							sta_u64(v159, v152, mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v157, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
							v170 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v171 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v152, a0, 0u32);
							v184 = lda_u32(add64(v170, add64(v147, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v171, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v157)), R([vdupq_n_u32(0); 2])))), v152);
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
						v197 = ie81a9d7bcc06d7b7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v193, a0, a1);
						v199 = bsl_r(v193, ceq_r(v197, R([vdupq_n_u32(0); 2])), v191);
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
					v216 = ic8e0b9254de75a89(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v213, a0, v50);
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
												v256 = lda_u8(add64(v253, cat_w(v236, R([vdupq_n_u32(0); 2]))), v248);
												v257 = v256;
												v259 = lda_u64(add64(a0, splat64(280u64 as u64)), v248);
												v266 = bsl_r(v248, ceq_r(v257, and_r((lo::<2, 4>(shrv64(v259, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v236), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v246);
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
														v328 = ibe85655c711fee99(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v318, v322, and_r((lo::<2, 4>(shr64(v324, (0u64 as u32) % 64))), splat(15u32 as u32)));
														v330 = ne64(v328, splat64(0u64 as u64));
														v331 = and_r(v318, v330);
														v332 = any(&v331);
														if v332 {
															'b60: {
																v339 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v340 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, a0, 0u32);
																v341 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v342 = (l64(v328)[first(&v331) & 7] as u64);
																v344 = eq64(v328, splat64(v342 as u64));
																v345 = bic_r(v331, v344);
																v346 = any(&v345);
																if v346 {
																	i9068ca621a4b61de(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, v328, v340);
																	v350 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v331, 8);
																	break 'b60;
																} else {
																	iea66201b4a70aec3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, v342, v340);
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
															sta_u32(v359, v331, (lo::<2, 4>(({ let w0 = l64(v364); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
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
														v378 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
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
																	v402 = (words2(v392)[first(&v398) & 7] as u32);
																	v403 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v398, v50, v402);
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
																	v427 = cne_r(bsl_r(v411, and_r(and_r(v419, ceq_r(v405, v422)), splat(1)), v418), R([vdupq_n_u32(0); 2]));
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
																					v456 = lda_u16(add64(v452, cat_w(mul_r(splat(2u32 as u32), v431), R([vdupq_n_u32(0); 2]))), v448);
																					v457 = v456;
																					v459 = lda_u64(add64(a0, splat64(280u64 as u64)), v448);
																					v466 = bsl_r(v448, ceq_r(v457, and_r((lo::<2, 4>(shrv64(v459, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v431), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v432);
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
																			v438 = ceq_r(v435, R([vdupq_n_u32(0); 2]));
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
																						i5e65e7ad03410ddc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v475, a0, v403);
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
																									v524 = (words2(v496)[first(&v519) & 7] as u32);
																									v525 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v519, a0, v524);
																									v527 = i50267f9a89df11ee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v519, v523, 0u32, v497, v525);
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
																						v502 = (words2(v392)[first(&v490) & 7] as u32);
																						v503 = idb00dafe7dd0e91e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v490, v501, 0u32, v502, v500);
																						sta_u32(v80, v490, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v490, v392);
																						sta_u32(v72, v490, (lo::<2, 4>(shr64(v503, (32u64 as u32) % 64))));
																						v510 = lda_u32(v72, v490);
																						sta_u32(v76, v490, add_r(v510, (lo::<2, 4>(v503))));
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
															v575 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v569, a0, v50, v574, v236);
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
		i43f237734ba94b33(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, v44, a1);
		return ;
	}
}

/// `wv_map_holds`, called.
pub(super) unsafe fn i669be9c574fd49c2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v21: bool;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v91: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v138: bool;
	let mut v120: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v166: R<2>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a5)[first(&v2) & 7] as u64);
		v40 = eq64(a5, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b7: {
				v46 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
				v49 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v50 = and_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a2, splat64(8u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = mul_r(splat(8u32 as u32), v46);
					v65 = lda_u32(add64(v58, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v72 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v65), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v73 = lda_u64(v57, v50);
					v79 = lda_u32(add64(v73, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					(v87, v88, v89, v90) = (v50, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v10);
					'l6: loop {
						'b14: {
							v91 = any(&v87);
							if v91 {
								v100 = clt_r(v88, a6);
								v101 = and_r(v87, v100);
								v102 = any(&v101);
								if v102 {
									v105 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v101, a0, a1, v65, v72, v79, v88);
									v109 = lda_u64(add64(a5, mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v101);
									v111 = ne64(v105, v109);
									v112 = and_r(v101, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v89);
									v114 = orr_r(v90, v112);
									v115 = bic_r(v101, v114);
									v116 = any(&v115);
									if v116 {
										v120 = bsl_r(v115, add_r(v88, splat(1u32 as u32)), v88);
										(v87, v88, v89, v90) = (v115, v120, v113, v114);
										continue 'l6;
									} else {
										(v93, v94) = (v114, v113);
										break 'b14;
									}
								} else {
									(v93, v94) = (v90, v89);
									break 'b14;
								}
							} else {
								(v93, v94) = (v90, v89);
								break 'b14;
							}
						}
						v95 = bic_r(v50, v93);
						v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v94);
						v97 = orr_r(v93, v95);
						(v82, v83) = (v97, v96);
						break 'b7;
					}
				} else {
					(v82, v83) = (v10, splat(if v21 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v84 = bic_r(v2, v82);
			v85 = any(&v84);
			if v85 {
				v123 = lda_u64(a2, v84);
				v125 = lda_u32(add64(a2, splat64(32u64 as u64)), v84);
				v130 = lda_u32(add64(v123, mul64(cat_w(add_r(v125, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
				v131 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v84, a0, v130);
				(v134, v135, v136, v137) = (v84, splat(0u32 as u32), v83, v82);
				'l15: loop {
					'b22: {
						v138 = any(&v134);
						if v138 {
							v146 = clt_r(v135, a6);
							v147 = and_r(v134, v146);
							v148 = any(&v147);
							if v148 {
								v151 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v147, v131, v46, v135);
								v155 = lda_u64(add64(a5, mul64(cat_w(v135, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v147);
								v157 = ne64(v151, v155);
								v158 = and_r(v147, v157);
								v159 = bsl_r(v158, splat(if false { u32::MAX } else { 0 }), v136);
								v160 = orr_r(v137, v158);
								v161 = bic_r(v147, v160);
								v162 = any(&v161);
								if v162 {
									v166 = bsl_r(v161, add_r(v135, splat(1u32 as u32)), v135);
									(v134, v135, v136, v137) = (v161, v166, v159, v160);
									continue 'l15;
								} else {
									(v140, v141) = (v160, v159);
									break 'b22;
								}
							} else {
								(v140, v141) = (v137, v136);
								break 'b22;
							}
						} else {
							(v140, v141) = (v137, v136);
							break 'b22;
						}
					}
					v142 = bic_r(v84, v140);
					v143 = bsl_r(v142, splat(if true { u32::MAX } else { 0 }), v141);
					v55 = v143;
					break 'b5;
				}
			} else {
				v55 = v83;
				break 'b5;
			}
		} else {
			v53 = if370205b0c891815(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v24, v28, v33, a3, a4, v38, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `consolidate_encwords`'s chunk of every lane.
pub(super) unsafe fn i66c1fffae3f7915a(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i2b4b5a5ac24b68fb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

