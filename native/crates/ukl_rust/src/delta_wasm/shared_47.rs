//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `phase_pscan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9a75f89774ec2c07(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v25: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v58: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v107: R<4>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v96: u32;
	v3 = k;
	v16 = lda_u64(a0, v3);
	v18 = lda_u32(add64(v16, splat64(0u64 as u64)), v3);
	(v20, v21, v22) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v20);
			if v23 {
				v33 = clt_r(splat(v21 as u32), v18);
				v34 = and_r(v20, v33);
				v35 = any(&v34);
				if v35 {
					'b13: {
						v38 = add_r(splat(v21 as u32), a2);
						v40 = clt_r(v38, v18);
						v41 = and_r(v34, v40);
						v42 = bic_r(v34, v40);
						v43 = lda_u64(a0, v41);
						v45 = lda_u32(add64(a0, splat64(52u64 as u64)), v41);
						v46 = mul_r(splat(4u32 as u32), v38);
						v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 2]))), v41);
						v51 = bsl_r(v42, splat(0u32 as u32), v50);
						v52 = fla((cx.fp as u64).wrapping_add(4608), 8);
						v53 = fla((cx.fp as u64).wrapping_add(4864), 8);
						i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v34, v51, a2, a3, a4);
						v55 = fla((cx.fp as u64).wrapping_add(8704), 8);
						cpyb((cx.fp as u64).wrapping_add(4864), (cx.fp as u64).wrapping_add(8704), &v34, 8);
						cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(4864), &v34, 8);
						v58 = any(&v41);
						if v58 {
							'b14: {
								v62 = cne_r(v51, splat(0u32 as u32));
								v63 = and_r(v41, v62);
								v64 = any(&v63);
								if v64 {
									v72 = lda_u64(a0, v63);
									v74 = lda_u32(add64(a0, splat64(56u64 as u64)), v63);
									v75 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v72, cat_w(add_r(v74, mul_r(splat(4u32 as u32), add_r(v22, v75))), R([vdupq_n_u32(0); 2]))), v63, v38);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v84 = lda_u64(a0, v41);
							v86 = lda_u32(add64(a0, splat64(24u64 as u64)), v41);
							v89 = add64(v84, cat_w(add_r(v86, v46), R([vdupq_n_u32(0); 2])));
							v90 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v89, v41, sub_r(add_r(add_r(v22, v90), v51), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v67 = fla((cx.fp as u64).wrapping_add(4612), 8);
					v68 = ld_u32(((cx.fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v70 = bsl_r(v34, add_r(v22, v68), v22);
					if v35 {
						v96 = v21.wrapping_add(a3);
						(v20, v21, v22) = (v34, v96, v70);
						continue 'l1;
					} else {
						v25 = v70;
						break 'b6;
					}
				} else {
					v25 = v22;
					break 'b6;
				}
			} else {
				v25 = v22;
				break 'b6;
			}
		}
		v27 = cne_r(a2, splat(0u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v99 = lda_u64(a0, v29);
			v101 = lda_u32(add64(a0, splat64(56u64 as u64)), v29);
			sta_u32(add64(v99, cat_w(add_r(v101, mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 2]))), v29, v18);
			v107 = lda_u64(a0, v29);
			sta_u32(add64(v107, splat64(20u64 as u64)), v29, v25);
			v111 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v112 = (v111 as u32);
			v113 = (words2(v25)[first(&v29) & 7] as u32);
			v114 = i810b7efbb00caf59(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a1, a5, 1u32, v112, v113);
			return ;
		} else {
			return ;
		}
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9aba7fcfc56ff24c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32) -> R<2> {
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
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v108: u32;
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
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v141: u32;
	let mut v167: R<2>;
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
					(v91, v92, v93, v94) = (v79, 0u32, v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(splat(v92 as u32), v34);
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v108 = v92.wrapping_mul(776u32);
										v109 = add_r(v45, splat(v108 as u32));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = i1b4716cfa58cd525(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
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
										v141 = v92.wrapping_add(1u32);
										(v91, v92, v93, v94) = (v125, v141, v123, v124);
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
								v144 = add_r(v52, splat(1u32 as u32));
								{ let i = words2(v46); stj_u32(v99, v144, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v146 = add_r(v26, splat(4u32 as u32));
								v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
								v149 = R(core::array::from_fn(|r| vshlq_u32(v144.0[r], vdupq_n_s32(-2))));
								v153 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v149, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v66), splat(63)));
								v155 = cat_w(and_r(v144, splat(3)), R([vdupq_n_u32(0); 2]));
								{ let i = words2(v146); stj_u32(v99, (lo::<2, 4>(add64(v153, mul64(v155, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v149), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v167 = add_r(v52, splat(1u32 as u32));
							(v51, v52, v53, v54) = (v99, v167, v98, v97);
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
				v170 = add_r(v26, splat(0u32 as u32));
				v172 = add64(splat64(a0 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
				v173 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v170), 1);
				{ let i = words2(v170); stj_u32(v59, add_r(v173, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v176 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v179 = v176;
				break 'b12;
			} else {
				v179 = v58;
				break 'b12;
			}
		}
		return v179;
	}
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9abd2073dfd216bb(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i2f98181bb61ee726(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ad58d294e6f5bba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9af5894c37aeed78(cx: Cx, k: R<2>, a0: u64) {
	let mut v5: R<2>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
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
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `killed_above`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b390a912189ba31(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: i32;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v45: u64;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	'b4: {
		v2 = k;
		v10 = 0i32;
		v14 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v15 = i064df1aabec4223f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v14, a3);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 2]));
		v18 = and_r(v2, v17);
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(if true { u32::MAX } else { 0 }), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(splat(v27 as u32), a1);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							'b12: {
								v45 = a0.wrapping_add((((v27 as u64)).wrapping_mul(80u64)));
								v46 = fla((cx.fp as u64).wrapping_add(2048), 80);
								cpy(at((cx.fp as u64).wrapping_add(2048), iota(0), 80), [(v45 as u64); 8], &v39, 80);
								v48 = fla((cx.fp as u64).wrapping_add(4608), 80);
								cpy(at((cx.fp as u64).wrapping_add(4608), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), a1, 80), &v39, 80);
								v50 = fla((cx.fp as u64).wrapping_add(2112), 80);
								v51 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v52 = v51;
								v53 = and_r(v39, v52);
								v54 = bic_r(v39, v52);
								v55 = any(&v53);
								if v55 {
									v58 = i5031cc834addbcae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, v46, v48, a3);
									v60 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v58.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v63 = v60;
									break 'b12;
								} else {
									v63 = splat(v10 as u32);
									break 'b12;
								}
							}
							'b15: {
								v64 = any(&v54);
								if v64 {
									v66 = icdc636a0fa74017b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v54, v46, a2, a3);
									v68 = bsl_r(v54, and_r(v66, splat(1)), v63);
									v71 = v68;
									break 'b15;
								} else {
									v71 = v63;
									break 'b15;
								}
							}
							v73 = cne_r(v71, R([vdupq_n_u32(0); 2]));
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v28);
							v76 = orr_r(v29, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v77, v80, v75, v76);
								continue 'l3;
							} else {
								(v32, v33) = (v76, v75);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(if false { u32::MAX } else { 0 }), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v24;
}

/// `ungiven_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b4dbdd6280705aa(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u32;
	let mut v46: R<2>;
	let mut v50: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v57: u64;
	let mut v63: i32;
	let mut v64: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v101: R<2>;
	let mut v88: u32;
	let mut v103: u32;
	let mut v112: u32;
	let mut v114: u64;
	let mut v119: u64;
	let mut v120: i32;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v129: u32;
	'b3: {
		v4 = k;
		v18 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v4, a0, a1, a2);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			v24 = fla((cx.fp as u64).wrapping_add(14592), 80);
			i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v21, a0, v18);
			v26 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v21, 80);
			v28 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v21, splat64(a0 as u64), splat(a1 as u32), v18, v24, a2);
			v29 = bsl_r(v21, v28, v19);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v19;
			break 'b3;
		}
	}
	'b8: {
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 2]));
		v35 = and_r(v4, v34);
		v36 = bic_r(v4, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v42 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v40 < v42)) {
					v50 = v40;
					break 'b9;
				} else {
					v50 = v42;
					break 'b9;
				}
			}
			'b14: {
				if v37 {
					if ((0u32 < v50)) {
						(v52, v53, v54, v55) = (v36, 0u32, splat(0u32 as u32), v35);
						'l15: loop {
							'b22: {
								v57 = (((base_on(&v52, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v63 = (((base_on(&v52, (a3.wrapping_add(((v57.wrapping_add(((4u32.wrapping_mul(v53) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v64 = (v63 > (0i64 as i32));
								if v64 {
									v76 = i59216f1c4df4246a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v52, a0, a1, a2, a3, v53, a4);
									v77 = bsl_r(v52, v76, splat(if v64 { u32::MAX } else { 0 }));
									v80 = v77;
									break 'b22;
								} else {
									v80 = splat(if v64 { u32::MAX } else { 0 });
									break 'b22;
								}
							}
							v81 = v80;
							v82 = and_r(v52, v81);
							v83 = bsl_r(v82, splat(0u32 as u32), v54);
							v84 = orr_r(v55, v82);
							v85 = bic_r(v52, v84);
							v86 = any(&v85);
							if v86 {
								v88 = v53.wrapping_add(1u32);
								if v86 {
									if ((v88 < v50)) {
										(v52, v53, v54, v55) = (v85, v88, v83, v84);
										continue 'l15;
									} else {
										(v66, v67) = (v84, v83);
										break 'b14;
									}
								} else {
									(v66, v67) = (v84, v83);
									break 'b14;
								}
							} else {
								(v66, v67) = (v84, v83);
								break 'b14;
							}
						}
					} else {
						(v66, v67) = (v35, splat(0u32 as u32));
						break 'b14;
					}
				} else {
					(v66, v67) = (v35, splat(0u32 as u32));
					break 'b14;
				}
			}
			v68 = bic_r(v36, v66);
			v69 = any(&v68);
			if v69 {
				'b25: {
					if ((a5 != 0u64)) {
						'b30: {
							if v69 {
								if ((0u32 < a4)) {
									v103 = 0u32;
									'l33: loop {
										v104 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v68, a0, a1, a2);
										v105 = fla((cx.fp as u64).wrapping_add(14592), 80);
										i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v68, a0, v104);
										v107 = fla((cx.fp as u64).wrapping_add(26624), 80);
										cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v68, 80);
										v109 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v68, v105, a2, splat(v103 as u32));
										id950f2a8e2b9ac4b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v68, a5, a6, v103, v109);
										if v69 {
											v129 = v103.wrapping_add(1u32);
											if v69 {
												if ((v129 < a4)) {
													v103 = v129;
													continue 'l33;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							} else {
								break 'b30;
							}
						}
						v112 = ((-1i64 as i32) as u32);
						v114 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v119 = a5.wrapping_add(((v114.wrapping_add(((4u32.wrapping_mul(a6) as u64))) as u64)));
						v120 = (v112 as i32);
						(((v119 as u64)) as *mut i32).write_unaligned(v120);
						i462fcfa9fe0766d7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v68, a5, a6, v120);
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v101 = bsl_r(v68, splat(1u32 as u32), v67);
				v46 = v101;
				break 'b8;
			} else {
				v46 = v67;
				break 'b8;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v46;
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b74fea03cdfe432(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `keys_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b99187d01bd97ca(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v4: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v34: R<2>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v71: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v76: bool;
	let mut v129: bool;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v166: R<2>;
	let mut v167: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v78: R<2>;
	let mut v118: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v168: bool;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v156: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v115: u32;
	let mut v163: u32;
	let mut v179: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v170: R<4>;
	let mut v221: R<2>;
	let mut v222: u32;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v223: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v218: u32;
	let mut v245: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v236: R<4>;
	let mut v254: R<4>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v272: u32;
	v4 = k;
	v19 = fla((cx.fp as u64).wrapping_add(6912), 216);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v21 = add64(a0, splat64(184u64 as u64));
	v22 = lda_u64(v21, v4);
	v24 = lda_u32(add64(v22, splat64(0u64 as u64)), v4);
	v25 = lda_u64(v21, v4);
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v4);
	(v29, v30, v31) = (v4, 0u32, splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v43 = clt_r(splat(v30 as u32), v27);
				v44 = and_r(v29, v43);
				v45 = any(&v44);
				if v45 {
					'b12: {
						v48 = lda_u64(v21, v44);
						v53 = lda_u32(add64(v48, splat64(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64)) as u64)), v44);
						v55 = cne_r(v53, splat(8u32 as u32));
						v56 = and_r(v44, v55);
						v57 = bic_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							v61 = lda_u64(v21, v57);
							v62 = add64(v19, splat64(56u64 as u64));
							v63 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
							v67 = id3c0418521d0b2f7(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v57, v61, v30, add64(v62, mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
							v68 = ceq_r(v67, v24);
							(v73, v74, v75) = (v57, 0u32, v68);
							'l11: loop {
								'b24: {
									v76 = any(&v73);
									if v76 {
										v98 = and_r(clt_r(splat(v74 as u32), v67), v75);
										v99 = and_r(v73, v98);
										v100 = any(&v99);
										if v100 {
											v103 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
											v106 = add64(v62, mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
											v110 = lda_u32(add64(v106, splat64((((v74 as u64)).wrapping_mul(4u64)) as u64)), v99);
											v112 = bsl_r(v99, ceq_r(v110, splat(v74 as u32)), v75);
											if v100 {
												v115 = v74.wrapping_add(1u32);
												(v73, v74, v75) = (v99, v115, v112);
												continue 'l11;
											} else {
												v78 = v112;
												break 'b24;
											}
										} else {
											v78 = v75;
											break 'b24;
										}
									} else {
										v78 = v75;
										break 'b24;
									}
								}
								v80 = bsl_r(v57, orr_r(v31, v78), v31);
								v81 = add64(v19, splat64(36u64 as u64));
								v82 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v81, mul64(cat_w(v82, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v57, splat(8u32 as u32));
								v87 = add64(v19, splat64(16u64 as u64));
								v88 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v57, add_r(v88, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v87, mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v57, v67);
								v71 = v80;
								break 'b12;
							}
						} else {
							v71 = v31;
							break 'b12;
						}
					}
					if v45 {
						v118 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v44, v118, v71);
						continue 'l1;
					} else {
						v34 = v71;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		'b14: {
			v35 = cle_r(v24, splat(8u32 as u32));
			v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 2])));
			v39 = and_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v127, v128) = (v39, 0u32);
				'l13: loop {
					'b27: {
						v129 = any(&v127);
						if v129 {
							v147 = clt_r(splat(v128 as u32), v24);
							v148 = and_r(v127, v147);
							v149 = any(&v148);
							if v149 {
								v152 = add64(v19, splat64(56u64 as u64));
								v153 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v156 = add64(v152, mul64(cat_w(v153, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								sta_u32(add64(v156, splat64((((v128 as u64)).wrapping_mul(4u64)) as u64)), v148, splat(v128 as u32));
								if v149 {
									v163 = v128.wrapping_add(1u32);
									(v127, v128) = (v148, v163);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v131 = add64(v19, splat64(36u64 as u64));
					v132 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					sta_u32(add64(v131, mul64(cat_w(v132, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v39, splat(8u32 as u32));
					v137 = add64(v19, splat64(16u64 as u64));
					v138 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					{ let i = words2(iota(0)); stj_u32(v39, add_r(v138, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v137, mul64(cat_w(v138, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v39, v24);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v123 = fla((cx.fp as u64).wrapping_add(6916), 216);
		v124 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u32(v4, v124, |j| (((cx.fp as u64).wrapping_add(6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v166, v167) = (v4, 0u32);
		'l21: loop {
			'b36: {
				v168 = any(&v166);
				if v168 {
					v174 = clt_r(splat(v167 as u32), v27);
					v175 = and_r(v166, v174);
					v176 = any(&v175);
					if v176 {
						'b40: {
							v179 = lda_u64(v21, v175);
							v184 = lda_u32(add64(v179, splat64(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64)) as u64)), v175);
							v187 = ceq_r(and_r(v184, splat(1u32 as u32)), splat(0u32 as u32));
							v188 = and_r(v175, v187);
							v189 = bic_r(v175, v188);
							v190 = any(&v189);
							if v190 {
								v193 = add64(v19, splat64(36u64 as u64));
								v194 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v193, mul64(cat_w(v194, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v189, v184);
								v199 = add64(v19, splat64(16u64 as u64));
								v200 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v203 = add64(v199, mul64(cat_w(v200, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								v204 = lda_u64(v21, v189);
								v205 = add64(v19, splat64(56u64 as u64));
								v206 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v210 = id3c0418521d0b2f7(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v189, v204, v167, add64(v205, mul64(cat_w(v206, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
								sta_u32(v203, v189, v210);
								v212 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v189, add_r(v212, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v176 {
							v218 = v167.wrapping_add(1u32);
							(v166, v167) = (v175, v218);
							continue 'l21;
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
			v170 = fla((cx.fp as u64).wrapping_add(6924), 216);
			{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v221, v222) = (v4, 0u32);
			'l39: loop {
				'b47: {
					v223 = any(&v221);
					if v223 {
						v240 = clt_r(splat(v222 as u32), v27);
						v241 = and_r(v221, v240);
						v242 = any(&v241);
						if v242 {
							'b50: {
								v245 = lda_u64(v21, v241);
								v247 = lda_u32(add64(v245, splat64(12u64 as u64)), v241);
								v248 = cne_r(v247, splat(0u32 as u32));
								v249 = v248;
								v250 = and_r(v241, v249);
								v251 = any(&v250);
								if v251 {
									v254 = lda_u64(v21, v250);
									v259 = lda_u32(add64(v254, splat64(((64u32.wrapping_add(v222.wrapping_mul(16u32)) as u64)) as u64)), v250);
									v261 = bsl_r(v250, ceq_r(v259, splat(32u32 as u32)), v248);
									v264 = v261;
									break 'b50;
								} else {
									v264 = v248;
									break 'b50;
								}
							}
							v265 = v264;
							v266 = bic_r(v241, v265);
							v267 = bsl_r(v266, splat(0u32 as u32), splat(1u32 as u32));
							v268 = ld_u32(((cx.fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
							{ let i = words2(iota(0)); stj_u32(v241, add_r(v268, v267), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v242 {
								v272 = v222.wrapping_add(1u32);
								(v221, v222) = (v241, v272);
								continue 'l39;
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
				v225 = fla((cx.fp as u64).wrapping_add(6920), 216);
				v226 = ld_u32(((cx.fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
				v227 = lda_u64(v21, v4);
				v229 = lda_u32(add64(v227, splat64(12u64 as u64)), v4);
				v231 = ceq_r(v229, splat(3u32 as u32));
				v232 = bic_r(v4, v231);
				{ let i = words2(iota(0)); stj_u32(v4, add_r(v226, bsl_r(v232, splat(0u32 as u32), v24)), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v236 = fla((cx.fp as u64).wrapping_add(15872), 216);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(6912), &v4, 216);
				return ;
			}
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9bc5a0657eb9ce5e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `own_alive`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9c11e782a6706d9a(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v18: bool;
	let mut v15: u32;
	let mut v16: bool;
	let mut v20: i32;
	let mut v21: bool;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v18 = true;
			break 'b3;
		} else {
			v15 = a1.wrapping_sub(v10);
			v16 = i06b26da25cdccebc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
			if v16 {
				v20 = i54c176e40c9c6673(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
				v21 = (v20 > (0i64 as i32));
				v18 = v21;
				break 'b3;
			} else {
				v18 = v16;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ce71603fb7c3757(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<2>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v44: u64;
	let mut v48: u64;
	let mut v55: u64;
	let mut v75: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v101: u64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v124: i32;
	let mut v125: u64;
	let mut v157: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v155: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v170: u64;
	let mut v160: u64;
	let mut v181: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v284: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v297: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v195: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v304: u64;
	let mut v366: u64;
	let mut v199: u64;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: u32;
	let mut v311: u32;
	let mut v314: u64;
	let mut v318: u64;
	let mut v321: u64;
	let mut v322: u64;
	let mut v328: u64;
	let mut v329: u32;
	let mut v332: u32;
	let mut v334: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: u32;
	let mut v344: u32;
	let mut v347: u64;
	let mut v351: u64;
	let mut v354: u64;
	let mut v355: u64;
	let mut v362: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v380: u32;
	let mut v385: u64;
	let mut v386: u64;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v393: u32;
	let mut v396: u64;
	let mut v400: u64;
	let mut v403: u64;
	let mut v404: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v416: u32;
	let mut v418: u32;
	let mut v421: u64;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v445: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u32;
	let mut v215: u32;
	let mut v218: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v235: bool;
	let mut v204: u64;
	let mut v452: u64;
	let mut v240: u64;
	let mut v205: bool;
	let mut v454: u32;
	let mut v456: u32;
	let mut v458: u32;
	let mut v461: u64;
	let mut v465: u64;
	let mut v468: u64;
	let mut v469: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v249: u64;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v258: u64;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v273: u64;
	let mut v244: u64;
	let mut v245: bool;
	'b3: {
		v8 = k;
		v32 = (a2 as u64);
		v35 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v39 as u64);
		v44 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v48 = 1u64.wrapping_shl(((((v39 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v40 >= 64u64)) as i32)) != (0i64 as i32))) {
			v55 = 18446744073709551615u64;
			break 'b3;
		} else {
			v55 = v48;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v35 == 0u32)) as i32)) != (0i64 as i32))) {
			v75 = v44;
			break 'b6;
		} else {
			v61 = a1.wrapping_add(48u32);
			v64 = (((a0.wrapping_add(((v61 as u64))) as u64)) as *const u32).read_unaligned();
			v66 = (((v64 as i32)) as u32);
			v67 = (18446744073709551608u64 as u32);
			v68 = (v61 & v67);
			v70 = v68.wrapping_add(v66.wrapping_mul(8u32));
			if ((((((v35 == 1u32)) as i32)) != (0i64 as i32))) {
				v77 = v32.wrapping_mul(v40);
				v79 = (v77.wrapping_shr(6u64 as u32) as u32);
				v81 = (((v77 as u32)) & 63u32);
				v83 = v70.wrapping_add(v79.wrapping_shl(3u32 as u32));
				v86 = (((a0.wrapping_add(((v83 as u64))) as u64)) as *const u64).read_unaligned();
				v90 = (((a0.wrapping_add(((v83.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v93 = v86.wrapping_shr(((((v81 & 63u32)) as u64)) as u32);
				v94 = v90.wrapping_shl(1u64 as u32);
				v101 = v44.wrapping_add(((((v93 | v94.wrapping_shl(((((63u32.wrapping_sub(v81) & 63u32)) as u64)) as u32))) & v55)));
				v75 = v101;
				break 'b6;
			} else {
				if ((((((v35 == 3u32)) as i32)) != (0i64 as i32))) {
					'b15: {
						v110 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
						v114 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
						v117 = ((((v110 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
						v118 = (v110 & 65535u64);
						v119 = v32.wrapping_mul(v117);
						v122 = v119.wrapping_add(v32.wrapping_mul(v118).wrapping_shr(16u64 as u32));
						v124 = (((v40 == 0u64)) as i32);
						v125 = v32.wrapping_mul(v40);
						if ((v124 != (0i64 as i32))) {
							v157 = 0u64;
							break 'b15;
						} else {
							v134 = (v125.wrapping_shr(6u64 as u32) as u32);
							v136 = (((v125 as u32)) & 63u32);
							v138 = v70.wrapping_add(v134.wrapping_shl(3u32 as u32));
							v141 = (((a0.wrapping_add(((v138 as u64))) as u64)) as *const u64).read_unaligned();
							v145 = (((a0.wrapping_add(((v138.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v148 = v141.wrapping_shr(((((v136 & 63u32)) as u64)) as u32);
							v149 = v145.wrapping_shl(1u64 as u32);
							v155 = (((v148 | v149.wrapping_shl(((((63u32.wrapping_sub(v136) & 63u32)) as u64)) as u32))) & v55);
							v157 = v155;
							break 'b15;
						}
					}
					v160 = v44.wrapping_add(v122).wrapping_add(v114).wrapping_add(v157);
					v75 = v160;
					break 'b6;
				} else {
					if ((((((v35 == 2u32)) as i32)) != (0i64 as i32))) {
						'b20: {
							v165 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as u64);
							v170 = 1u64.wrapping_shl(((((v165 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
							if ((((((v166 >= 64u64)) as i32)) != (0i64 as i32))) {
								v181 = 18446744073709551615u64;
								break 'b20;
							} else {
								v181 = v170;
								break 'b20;
							}
						}
						v185 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
						v186 = (v185 as u64);
						v187 = a1.wrapping_add(56u32);
						v190 = (((a0.wrapping_add(((v187 as u64))) as u64)) as *const u32).read_unaligned();
						v192 = (((v190 as i32)) as u32);
						v193 = (v187 & v67);
						v195 = v193.wrapping_add(v192.wrapping_mul(8u32));
						(v197, v198) = (v186, 0u64);
						'l25: loop {
							'b34: {
								v199 = v197.wrapping_sub(v198);
								if ((((((v199 > 1u64)) as i32)) != (0i64 as i32))) {
									'b36: {
										v208 = v198.wrapping_add(v199.wrapping_shr(1u64 as u32));
										v209 = v208.wrapping_mul(v166);
										v211 = (v209.wrapping_shr(6u64 as u32) as u32);
										v213 = (((v209 as u32)) & 63u32);
										v215 = v195.wrapping_add(v211.wrapping_shl(3u32 as u32));
										v218 = (((a0.wrapping_add(((v215 as u64))) as u64)) as *const u64).read_unaligned();
										v222 = (((a0.wrapping_add(((v215.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v225 = v218.wrapping_shr(((((v213 & 63u32)) as u64)) as u32);
										v226 = v222.wrapping_shl(1u64 as u32);
										v235 = (((((((((v225 | v226.wrapping_shl(((((63u32.wrapping_sub(v213) & 63u32)) as u64)) as u32))) & v181)) <= v32)) as i32)) != (0i64 as i32));
										if v235 {
											v240 = v208;
											break 'b36;
										} else {
											v240 = v198;
											break 'b36;
										}
									}
									'b41: {
										if v235 {
											v244 = v197;
											break 'b41;
										} else {
											v244 = v208;
											break 'b41;
										}
									}
									v245 = any(&v8);
									if v245 {
										(v197, v198) = (v244, v240);
										continue 'l25;
									} else {
										v204 = 0u64;
										break 'b34;
									}
								} else {
									v204 = v198;
									break 'b34;
								}
							}
							v205 = any(&v8);
							if v205 {
								v249 = v204.wrapping_mul(v40);
								v251 = (v249.wrapping_shr(6u64 as u32) as u32);
								v253 = (((v249 as u32)) & 63u32);
								v255 = v70.wrapping_add(v251.wrapping_shl(3u32 as u32));
								v258 = (((a0.wrapping_add(((v255 as u64))) as u64)) as *const u64).read_unaligned();
								v262 = (((a0.wrapping_add(((v255.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v265 = v258.wrapping_shr(((((v253 & 63u32)) as u64)) as u32);
								v266 = v262.wrapping_shl(1u64 as u32);
								v273 = v44.wrapping_add(((((v265 | v266.wrapping_shl(((((63u32.wrapping_sub(v253) & 63u32)) as u64)) as u32))) & v55)));
								v75 = v273;
								break 'b6;
							} else {
								v75 = 0u64;
								break 'b6;
							}
						}
					} else {
						if ((((((v35 == 5u32)) as i32)) != (0i64 as i32))) {
							'b26: {
								v279 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v280 = (v279 as u64);
								v284 = 1u64.wrapping_shl(((((v279 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v280 >= 64u64)) as i32)) != (0i64 as i32))) {
									v304 = 18446744073709551615u64;
									break 'b26;
								} else {
									v304 = v284;
									break 'b26;
								}
							}
							v305 = v32.wrapping_mul(v280);
							v307 = (v305.wrapping_shr(6u64 as u32) as u32);
							v309 = (((v305 as u32)) & 63u32);
							v311 = v70.wrapping_add(v307.wrapping_shl(3u32 as u32));
							v314 = (((a0.wrapping_add(((v311 as u64))) as u64)) as *const u64).read_unaligned();
							v318 = (((a0.wrapping_add(((v311.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v321 = v314.wrapping_shr(((((v309 & 63u32)) as u64)) as u32);
							v322 = v318.wrapping_shl(1u64 as u32);
							v328 = (((v321 | v322.wrapping_shl(((((63u32.wrapping_sub(v309) & 63u32)) as u64)) as u32))) & v304);
							v329 = a1.wrapping_add(56u32);
							v332 = (((a0.wrapping_add(((v329 as u64))) as u64)) as *const u32).read_unaligned();
							v334 = (((v332 as i32)) as u32);
							v335 = (v329 & v67);
							v337 = v335.wrapping_add(v334.wrapping_mul(8u32));
							v338 = v328.wrapping_mul(v40);
							v340 = (v338.wrapping_shr(6u64 as u32) as u32);
							v342 = (((v338 as u32)) & 63u32);
							v344 = v337.wrapping_add(v340.wrapping_shl(3u32 as u32));
							v347 = (((a0.wrapping_add(((v344 as u64))) as u64)) as *const u64).read_unaligned();
							v351 = (((a0.wrapping_add(((v344.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v354 = v347.wrapping_shr(((((v342 & 63u32)) as u64)) as u32);
							v355 = v351.wrapping_shl(1u64 as u32);
							v362 = v44.wrapping_add(((((v354 | v355.wrapping_shl(((((63u32.wrapping_sub(v342) & 63u32)) as u64)) as u32))) & v55)));
							v75 = v362;
							break 'b6;
						} else {
							'b27: {
								v292 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v293 = (v292 as u64);
								v297 = 1u64.wrapping_shl(((((v292 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v293 >= 64u64)) as i32)) != (0i64 as i32))) {
									v366 = 18446744073709551615u64;
									break 'b27;
								} else {
									v366 = v297;
									break 'b27;
								}
							}
							'b35: {
								v370 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								v371 = (v370 as u64);
								v372 = a1.wrapping_add(56u32);
								v375 = (((a0.wrapping_add(((v372 as u64))) as u64)) as *const u32).read_unaligned();
								v377 = (((v375 as i32)) as u32);
								v378 = (v372 & v67);
								v380 = v378.wrapping_add(v377.wrapping_mul(8u32));
								v385 = v371.wrapping_mul(v40).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
								v386 = v32.wrapping_shr(7u64 as u32);
								v387 = v386.wrapping_mul(v40);
								v389 = (v387.wrapping_shr(6u64 as u32) as u32);
								v391 = (((v387 as u32)) & 63u32);
								v393 = v380.wrapping_add(v389.wrapping_shl(3u32 as u32));
								v396 = (((a0.wrapping_add(((v393 as u64))) as u64)) as *const u64).read_unaligned();
								v400 = (((a0.wrapping_add(((v393.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v403 = v396.wrapping_shr(((((v391 & 63u32)) as u64)) as u32);
								v404 = v400.wrapping_shl(1u64 as u32);
								v410 = (((v403 | v404.wrapping_shl(((((63u32.wrapping_sub(v391) & 63u32)) as u64)) as u32))) & v55);
								v412 = v385.wrapping_add(v386.wrapping_mul(v293));
								v414 = (v412.wrapping_shr(6u64 as u32) as u32);
								v416 = (((v412 as u32)) & 63u32);
								v418 = v380.wrapping_add(v414.wrapping_shl(3u32 as u32));
								v421 = (((a0.wrapping_add(((v418 as u64))) as u64)) as *const u64).read_unaligned();
								v425 = (((a0.wrapping_add(((v418.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v428 = v421.wrapping_shr(((((v416 & 63u32)) as u64)) as u32);
								v429 = v425.wrapping_shl(1u64 as u32);
								v435 = (((v428 | v429.wrapping_shl(((((63u32.wrapping_sub(v416) & 63u32)) as u64)) as u32))) & v366);
								v436 = (v435 & 127u64);
								v437 = v435.wrapping_shr(7u64 as u32);
								v440 = v437.wrapping_add((((v32 & 127u64)).wrapping_mul(v436)));
								v445 = 1u64.wrapping_shl(((((((v436 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v436 >= 64u64)) as i32)) != (0i64 as i32))) {
									v452 = 18446744073709551615u64;
									break 'b35;
								} else {
									v452 = v445;
									break 'b35;
								}
							}
							v454 = (v440.wrapping_shr(6u64 as u32) as u32);
							v456 = (((v440 as u32)) & 63u32);
							v458 = v70.wrapping_add(v454.wrapping_shl(3u32 as u32));
							v461 = (((a0.wrapping_add(((v458 as u64))) as u64)) as *const u64).read_unaligned();
							v465 = (((a0.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v468 = v461.wrapping_shr(((((v456 & 63u32)) as u64)) as u32);
							v469 = v465.wrapping_shl(1u64 as u32);
							v475 = (((v468 | v469.wrapping_shl(((((63u32.wrapping_sub(v456) & 63u32)) as u64)) as u32))) & v452);
							v477 = v44.wrapping_add(v410).wrapping_add(v475);
							v75 = v477;
							break 'b6;
						}
					}
				}
			}
		}
	}
	return v75;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ce9ec612899be45(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v238: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v116 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i81444db4c39c0ee1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v70, v73, false);
				v118 = fla((cx.fp as u64).wrapping_add(147968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(147968), &v103, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v103, 216);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35840), 64);
				ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(131072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(131072), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v103, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v136 = (((v126 as u64)) as *const u32).read_unaligned();
				v137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v136);
				v138 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v140 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v140);
				v142 = fla((cx.fp as u64).wrapping_add(128000), 64);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v103);
				v147 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i84b44fb37cc81e53(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, splat64(v141 as u64), v115, v146);
				v149 = fla((cx.fp as u64).wrapping_add(154112), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(154112), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v103, 104);
				v153 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v155 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v157 = lda_u32(add64(v135, splat64(36u64 as u64)), v103);
				v159 = cne_r(v157, splat(0u32 as u32));
				v160 = bic_r(v103, v159);
				v161 = bsl_r(v160, v153, v155);
				v162 = ia360491dff90ebd2(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v122);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v164 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v103);
				v169 = clt_r(v84, mul_r(v162, v166));
				v170 = and_r(v103, v169);
				v171 = any(&v170);
				if v171 {
					v174 = fla((cx.fp as u64).wrapping_add(45056), 480);
					ia02bf9809737fde7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64));
					v176 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(165376), &v170, 480);
					i0470a7421a79eba7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64), v174, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v182 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v184 = lda_u32(add64(v182, splat64(0u64 as u64)), v103);
				v186 = clt_r(v84, v184);
				v187 = and_r(v103, v186);
				v188 = any(&v187);
				if v188 {
					i3c5ea1f730ca82fb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v187, v115, v125, splat64(v137 as u64), v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v193 = fla((cx.fp as u64).wrapping_add(60416), 216);
				i9b99187d01bd97ca(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				v195 = fla((cx.fp as u64).wrapping_add(143872), 216);
				cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
				v198 = fla((cx.fp as u64).wrapping_add(67328), 216);
				i9b99187d01bd97ca(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(67328), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v202 = ld_u32(((cx.fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v197, v202);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v84, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((cx.fp as u64).wrapping_add(74240), 480);
					ia02bf9809737fde7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, v115, splat64(v137 as u64));
					v216 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(74240), (cx.fp as u64).wrapping_add(165376), &v211, 480);
					i04d47601058aee5e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, splat64(v137 as u64), v138, v214, v161, v84);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v221 = fla((cx.fp as u64).wrapping_add(89600), 216);
			i9b99187d01bd97ca(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
			cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(143872), &v103, 216);
			v224 = ld_u32(((cx.fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
			v225 = fla((cx.fp as u64).wrapping_add(96512), 480);
			ia02bf9809737fde7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115, splat64(v137 as u64));
			v227 = fla((cx.fp as u64).wrapping_add(165376), 480);
			cpyb((cx.fp as u64).wrapping_add(96512), (cx.fp as u64).wrapping_add(165376), &v103, 480);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v234 = clt_r(v84, mul_r(v224, add_r(v230, splat(1u32 as u32))));
			v235 = and_r(v103, v234);
			v236 = any(&v235);
			if v236 {
				v238 = fla((cx.fp as u64).wrapping_add(111872), 480);
				ia02bf9809737fde7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, v115, splat64(v137 as u64));
				cpyb((cx.fp as u64).wrapping_add(111872), (cx.fp as u64).wrapping_add(165376), &v235, 480);
				i728ec1474e471f30(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, splat64(v137 as u64), v138, v238, v161, v84);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `cache_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9d11533e3b419eeb(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = iff17553a6dcc2a7f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i5b661b52209bd761(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `enc_join`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9d5a455a78d95438(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: i64;
	let mut v47: u64;
	let mut v48: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v77: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v84: bool;
	let mut v90: u32;
	let mut v205: i64;
	let mut v203: i64;
	let mut v93: i64;
	let mut v97: i64;
	let mut v98: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: i64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: i64;
	let mut v125: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: i64;
	let mut v207: u64;
	let mut v142: i64;
	let mut v140: i64;
	let mut v215: i64;
	let mut v210: i64;
	let mut v212: i64;
	let mut v213: i64;
	let mut v144: i64;
	let mut v218: u64;
	let mut v219: i64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: i64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: i64;
	let mut v252: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v258: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v267: u64;
	let mut v268: i64;
	let mut v272: u64;
	let mut v273: i64;
	let mut v277: u64;
	let mut v278: i64;
	let mut v282: u64;
	let mut v150: i64;
	let mut v148: i64;
	let mut v286: u32;
	let mut v152: i64;
	let mut v158: i64;
	let mut v156: i64;
	let mut v160: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v190: bool;
	let mut v188: bool;
	let mut v191: bool;
	let mut v193: u32;
	'b4: {
		v4 = k;
		v35 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v42 = (cx.fp as u64).wrapping_add(13056);
		(((v42 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v44 = (cx.fp as u64).wrapping_add(13064);
		v45 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v44 as u64)) as *mut i64).write_unaligned(v45);
		v47 = (cx.fp as u64).wrapping_add(13072);
		v48 = (((v44 as u64)) as *const i64).read_unaligned();
		(((v47 as u64)) as *mut i64).write_unaligned(v48);
		v50 = v42.wrapping_add(40u64);
		v51 = (!0u64);
		v52 = (cx.fp as u64).wrapping_add(22016);
		v53 = v52.wrapping_add(0u64);
		(((v53 as u64)) as *mut u64).write_unaligned(v51);
		v55 = v52.wrapping_add(8u64);
		(((v55 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v57 = (cx.fp as u64).wrapping_add(15872);
		core::ptr::copy((v52 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
		core::ptr::copy((v57 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
		v60 = v42.wrapping_add(56u64);
		(((v53 as u64)) as *mut u64).write_unaligned(0u64);
		(((v55 as u64)) as *mut i64).write_unaligned(v45);
		v63 = (cx.fp as u64).wrapping_add(16384);
		core::ptr::copy((v52 as u64) as *const u8, (v63 as u64) as *mut u8, 16);
		core::ptr::copy((v63 as u64) as *const u8, (v60 as u64) as *mut u8, 16);
		v66 = (cx.fp as u64).wrapping_add(13128);
		(((v66 as u64)) as *mut u64).write_unaligned(0u64);
		v68 = (cx.fp as u64).wrapping_add(13136);
		(((v68 as u64)) as *mut u32).write_unaligned(0u32);
		v70 = (cx.fp as u64).wrapping_add(13140);
		(((v70 as u64)) as *mut u32).write_unaligned(v37);
		if ((0u32 < v37)) {
			(v74, v75) = (0u32, false);
			'l3: loop {
				'b9: {
					v77 = v39.wrapping_add(v74.wrapping_mul(v41));
					v79 = v37.wrapping_sub(v74.wrapping_mul(128u32));
					if ((128u32 < v79)) {
						v90 = 128u32;
						break 'b9;
					} else {
						v90 = v79;
						break 'b9;
					}
				}
				'b15: {
					v93 = (((v35.wrapping_add(((v77 as u64))) as u64)) as *const i64).read_unaligned();
					v97 = (((v35.wrapping_add(((v77.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v98 = (cx.fp as u64).wrapping_add(18432);
					v102 = (((v35.wrapping_add(((v77.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v98 as u64)) as *mut u64).write_unaligned(v102);
					v104 = (cx.fp as u64).wrapping_add(18440);
					v108 = (((v35.wrapping_add(((v77.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v104 as u64)) as *mut i64).write_unaligned(v108);
					v110 = (cx.fp as u64).wrapping_add(18944);
					v114 = (((v35.wrapping_add(((v77.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v110 as u64)) as *mut u64).write_unaligned(v114);
					v116 = (cx.fp as u64).wrapping_add(18952);
					v120 = (((v35.wrapping_add(((v77.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v116 as u64)) as *mut i64).write_unaligned(v120);
					v125 = (((v35.wrapping_add(((v77.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v128 = v35.wrapping_add(((v77.wrapping_add(48u32) as u64)));
					v129 = (((v66 as u64)) as *const u64).read_unaligned();
					(((v128 as u64)) as *mut u64).write_unaligned(v129);
					v133 = v35.wrapping_add(((v77.wrapping_add(60u32) as u64)));
					v134 = (((v68 as u64)) as *const u32).read_unaligned();
					(((v133 as u64)) as *mut u32).write_unaligned(v134);
					v136 = (((v42 as u64)) as *const i64).read_unaligned();
					if ((v93 < v136)) {
						v142 = v93;
						break 'b15;
					} else {
						v140 = (((v42 as u64)) as *const i64).read_unaligned();
						v142 = v140;
						break 'b15;
					}
				}
				'b21: {
					(((v42 as u64)) as *mut i64).write_unaligned(v142);
					v144 = (((v44 as u64)) as *const i64).read_unaligned();
					if ((v97 > v144)) {
						v150 = v97;
						break 'b21;
					} else {
						v148 = (((v44 as u64)) as *const i64).read_unaligned();
						v150 = v148;
						break 'b21;
					}
				}
				'b25: {
					(((v44 as u64)) as *mut i64).write_unaligned(v150);
					v152 = (((v47 as u64)) as *const i64).read_unaligned();
					if ((v93 > v152)) {
						v158 = v93;
						break 'b25;
					} else {
						v156 = (((v47 as u64)) as *const i64).read_unaligned();
						v158 = v156;
						break 'b25;
					}
				}
				'b28: {
					(((v47 as u64)) as *mut i64).write_unaligned(v158);
					v160 = (cx.fp as u64).wrapping_add(19712);
					if87dea05cb4c7871(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v50, v98);
					v162 = (cx.fp as u64).wrapping_add(23040);
					core::ptr::copy((v162 as u64) as *const u8, (v160 as u64) as *mut u8, 16);
					core::ptr::copy((v160 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
					v165 = (cx.fp as u64).wrapping_add(20224);
					ibc8a3816f29825cb(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v60, v110);
					core::ptr::copy((v162 as u64) as *const u8, (v165 as u64) as *mut u8, 16);
					core::ptr::copy((v165 as u64) as *const u8, (v60 as u64) as *mut u8, 16);
					v169 = (v125 & 65535u32);
					v170 = (((v68 as u64)) as *const u32).read_unaligned();
					(((v68 as u64)) as *mut u32).write_unaligned(v170.wrapping_add(v169));
					v173 = (v90 as u64);
					v174 = (v97 as u64);
					v177 = (v174.wrapping_sub(((v93 as u64))).leading_zeros() as u64);
					v181 = v173.wrapping_mul(((64u32.wrapping_sub(((v177 as u32))) as u64)));
					v182 = (((v66 as u64)) as *const u64).read_unaligned();
					(((v66 as u64)) as *mut u64).write_unaligned(v182.wrapping_add(v181));
					if v75 {
						v190 = v75;
						break 'b28;
					} else {
						v188 = (v125.wrapping_shr(16u32 as u32) != 0u32);
						v190 = v188;
						break 'b28;
					}
				}
				v191 = any(&v4);
				if v191 {
					v193 = v74.wrapping_add(1u32);
					if v191 {
						if ((v193.wrapping_mul(128u32) < v37)) {
							(v74, v75) = (v193, v190);
							continue 'l3;
						} else {
							v82 = v190;
							break 'b4;
						}
					} else {
						v82 = v190;
						break 'b4;
					}
				} else {
					v82 = v190;
					break 'b4;
				}
			}
		} else {
			v82 = false;
			break 'b4;
		}
	}
	'b10: {
		v83 = (cx.fp as u64).wrapping_add(13080);
		v84 = (v37 == 0u32);
		if v84 {
			v205 = (0i64 as i64);
			break 'b10;
		} else {
			v203 = ie5d096a0f01e91d2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, 0u32);
			v205 = v203;
			break 'b10;
		}
	}
	'b16: {
		(((v83 as u64)) as *mut i64).write_unaligned(v205);
		v207 = (cx.fp as u64).wrapping_add(13088);
		if v84 {
			v215 = (0i64 as i64);
			break 'b16;
		} else {
			v210 = (((v83 as u64)) as *const i64).read_unaligned();
			v212 = ie5d096a0f01e91d2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, v37.wrapping_sub(1u32));
			v213 = ib1a32af6d14e0f40(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v210, v212, v37);
			v215 = v213;
			break 'b16;
		}
	}
	'b22: {
		(((v207 as u64)) as *mut i64).write_unaligned(v215);
		v218 = v35.wrapping_add(((a2 as u64)));
		v219 = (((v42 as u64)) as *const i64).read_unaligned();
		(((v218 as u64)) as *mut i64).write_unaligned(v219);
		v223 = v35.wrapping_add(((a2.wrapping_add(8u32) as u64)));
		v224 = (((v44 as u64)) as *const i64).read_unaligned();
		(((v223 as u64)) as *mut i64).write_unaligned(v224);
		v228 = v35.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v229 = (cx.fp as u64).wrapping_add(13096);
		v230 = (((v229 as u64)) as *const u64).read_unaligned();
		(((v228 as u64)) as *mut u64).write_unaligned(v230);
		v234 = v35.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v235 = (cx.fp as u64).wrapping_add(13104);
		v236 = (((v235 as u64)) as *const i64).read_unaligned();
		(((v234 as u64)) as *mut i64).write_unaligned(v236);
		v240 = v35.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v241 = (cx.fp as u64).wrapping_add(13112);
		v242 = (((v241 as u64)) as *const u64).read_unaligned();
		(((v240 as u64)) as *mut u64).write_unaligned(v242);
		v246 = v35.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v247 = (cx.fp as u64).wrapping_add(13120);
		v248 = (((v247 as u64)) as *const i64).read_unaligned();
		(((v246 as u64)) as *mut i64).write_unaligned(v248);
		v252 = v35.wrapping_add(((a2.wrapping_add(48u32) as u64)));
		v253 = (((v66 as u64)) as *const u64).read_unaligned();
		(((v252 as u64)) as *mut u64).write_unaligned(v253);
		v257 = v35.wrapping_add(((a2.wrapping_add(56u32) as u64)));
		v258 = (((v68 as u64)) as *const u32).read_unaligned();
		(((v257 as u64)) as *mut u32).write_unaligned(v258);
		v262 = v35.wrapping_add(((a2.wrapping_add(60u32) as u64)));
		v263 = (((v70 as u64)) as *const u32).read_unaligned();
		(((v262 as u64)) as *mut u32).write_unaligned(v263);
		v267 = v35.wrapping_add(((a2.wrapping_add(64u32) as u64)));
		v268 = (((v47 as u64)) as *const i64).read_unaligned();
		(((v267 as u64)) as *mut i64).write_unaligned(v268);
		v272 = v35.wrapping_add(((a2.wrapping_add(72u32) as u64)));
		v273 = (((v83 as u64)) as *const i64).read_unaligned();
		(((v272 as u64)) as *mut i64).write_unaligned(v273);
		v277 = v35.wrapping_add(((a2.wrapping_add(80u32) as u64)));
		v278 = (((v207 as u64)) as *const i64).read_unaligned();
		(((v277 as u64)) as *mut i64).write_unaligned(v278);
		v282 = v35.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v82 {
			v286 = 1u32;
			break 'b22;
		} else {
			v286 = 0u32;
			break 'b22;
		}
	}
	(((v282 as u64)) as *mut u32).write_unaligned(v286);
	return ;
}

/// `ch_first2`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9d979d2708d0d599(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla((cx.fp as u64).wrapping_add(6400), 368);
					v22 = fla((cx.fp as u64).wrapping_add(37632), 368);
					v23 = fla((cx.fp as u64).wrapping_add(49408), 368);
					if v12 {
						i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1, a0, splat(a1 as u32));
						v26 = fla((cx.fp as u64).wrapping_add(91136), 368);
						cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v1, 368);
						break 'b8;
					} else {
						i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1, v8, splat(a1 as u32));
						v30 = fla((cx.fp as u64).wrapping_add(91136), 368);
						cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v1, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49408), &v1, 368);
				v34 = fla((cx.fp as u64).wrapping_add(37936), 368);
				{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(37936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v36 = fla((cx.fp as u64).wrapping_add(37912), 368);
				{ let i = words2(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(37912)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v38 = fla((cx.fp as u64).wrapping_add(37896), 368);
				{ let i = words2(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(37896)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v40 = fla((cx.fp as u64).wrapping_add(37904), 368);
				{ let i = words2(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(37904)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(61440), 368);
				cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(37632), &v1, 368);
				v44 = fla((cx.fp as u64).wrapping_add(18176), 368);
				cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v1, 368);
				cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v1, 368);
				v47 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, v21);
				v18 = v47;
				break 'b5;
			}
		} else {
			v16 = i38ec9101451d5a77(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `blob_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e66c8deb148c326(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v52: u32;
	let mut v47: R<2>;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: i64;
	let mut v62: i64;
	let mut v63: bool;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v72: bool;
	let mut v75: bool;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u32;
	let mut v92: i64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v99: i64;
	let mut v102: u64;
	let mut v103: u32;
	let mut v106: i64;
	let mut v109: bool;
	let mut v110: R<2>;
	let mut v113: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (cx.fp as u64).wrapping_add(6400);
		v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(37632);
		v22 = (cx.fp as u64).wrapping_add(49408);
		if4feecd3ad48b354(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v4, a0, a1);
		v24 = (cx.fp as u64).wrapping_add(91136);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 368);
		core::ptr::copy((v22 as u64) as *const u8, (v21 as u64) as *mut u8, 368);
		v27 = (cx.fp as u64).wrapping_add(37936);
		(((v27 as u64)) as *mut u32).write_unaligned(1u32);
		v29 = (cx.fp as u64).wrapping_add(37912);
		(((v29 as u64)) as *mut u64).write_unaligned(0u64);
		v31 = (cx.fp as u64).wrapping_add(37896);
		(((v31 as u64)) as *mut i64).write_unaligned(v20);
		v33 = (cx.fp as u64).wrapping_add(61440);
		core::ptr::copy((v21 as u64) as *const u8, (v33 as u64) as *mut u8, 368);
		v35 = (cx.fp as u64).wrapping_add(18176);
		core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 368);
		core::ptr::copy((v35 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
		v38 = i6196d941ec123dcb(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v4, v18);
		if ((v38 != 4294967295u32)) {
			(v41, v42, v43) = (v38, v10, v17);
			'l3: loop {
				v52 = 1u32;
				'l5: loop {
					'b10: {
						v53 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v4, a0, a1, v41);
						v54 = (cx.fp as u64).wrapping_add(37632);
						i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v4, a0, v53);
						v56 = (cx.fp as u64).wrapping_add(49664);
						core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 80);
						v58 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v4, v54, v41, v52);
						v62 = (((a2.wrapping_add((((v52 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
						v63 = (v58 == v62);
						v64 = bic_r(v4, v42);
						v65 = any(&v64);
						if v65 {
							v69 = v52.wrapping_add(1u32);
							if v65 {
								'b15: {
									v72 = (v69 < 4u32);
									if v72 {
										v75 = if any(&v64) { v63 } else { v72 };
										v78 = v75;
										break 'b15;
									} else {
										v78 = v72;
										break 'b15;
									}
								}
								if v78 {
									v52 = v69;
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
					'b16: {
						if ((!v63)) {
							(v84, v85) = (v42, v43);
							break 'b16;
						} else {
							if v65 {
								v89 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v41);
								i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v89);
								core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 80);
								v92 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v54, v41, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned(((v92 as u32)));
								v95 = a3.wrapping_add(4u64);
								v96 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v41);
								i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v96);
								core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 80);
								v99 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v54, v41, 5u32);
								(((v95 as u64)) as *mut u32).write_unaligned(((v99 as u32)));
								v102 = a3.wrapping_add(8u64);
								v103 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v41);
								i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v103);
								core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 80);
								v106 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v54, v41, 6u32);
								(((v102 as u64)) as *mut u32).write_unaligned(((v106 as u32)));
								v109 = if any(&v64) { true } else { v43 };
								v110 = orr_r(v42, v64);
								(v84, v85) = (v110, v109);
								break 'b16;
							} else {
								(v84, v85) = (v42, v43);
								break 'b16;
							}
						}
					}
					v86 = bic_r(v4, v84);
					v87 = any(&v86);
					if v87 {
						v113 = i6196d941ec123dcb(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v86, v18);
						if v87 {
							if ((v113 != 4294967295u32)) {
								(v41, v42, v43) = (v113, v84, v85);
								continue 'l3;
							} else {
								(v45, v46) = (v84, v85);
								break 'b4;
							}
						} else {
							(v45, v46) = (v84, v85);
							break 'b4;
						}
					} else {
						(v45, v46) = (v84, v85);
						break 'b4;
					}
				}
			}
		} else {
			(v45, v46) = (v10, v17);
			break 'b4;
		}
	}
	v47 = bic_r(v4, v45);
	return (if any(&v47) { false } else { v46 });
}

/// `merge_rowsout`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e6ab85916020391(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i7a94d3bce236eec2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e88467719bc5898(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e8ad89e0b990fc5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v29: u32;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27, v28) = (v1, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				v29 = ida31f755c971c697(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, a1, v26);
				v33 = (((base_on(&v25, (a0.wrapping_add(((v29.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v35 = ceq_r(splat(v33 as u32), a2);
				v36 = and_r(v25, v35);
				v37 = bsl_r(v36, splat(v29 as u32), v27);
				v38 = orr_r(v28, v36);
				v39 = bic_r(v25, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v26.wrapping_add(1u32);
					if v40 {
						if ((v49 <= v22)) {
							(v25, v26, v27, v28) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v5, splat(v9 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat(4294967295u32 as u32), v43);
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ee60e692c446701(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (cx.fp as u64).wrapping_add(25600);
			i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			v55 = (cx.fp as u64).wrapping_add(55808);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (cx.fp as u64).wrapping_add(32512);
			i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9efa1a20f18951c1(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ice10eec9882af248(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

